use super::*;

impl Shell {
    pub(crate) fn load_community_detail_versions(&mut self, refresh: bool, cx: &mut Context<Self>) {
        let Some(detail) = self.community.detail.as_ref() else {
            return;
        };
        let source = detail.source;
        let project_id = detail.project.id.clone();
        let tab = detail.tab;
        let seq = detail.versions_seq.wrapping_add(1);
        let selected = detail.selected_version.clone();
        if let Some(detail) = self.community.detail.as_mut() {
            detail.versions_seq = seq;
            detail.versions_loading = true;
            detail.versions_error = None;
            detail.raw_version_count = 0;
            detail.versions.clear();
        }
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = elytra_domain::util::block_on(async move {
                get_community_versions(source, &project_id, None, None, refresh)
                    .await
                    .map_err(|error| error.to_string())
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.network").to_string()));
            this.update(cx, |this, cx| {
                let Some(detail) = this.community.detail.as_mut() else {
                    return;
                };
                if detail.versions_seq != seq {
                    return;
                }
                detail.versions_loading = false;
                match result {
                    Ok(all) => {
                        detail.raw_version_count = all.len();
                        detail.versions = all
                            .into_iter()
                            .filter(|version| version_matches_tab(tab, &version.loaders))
                            .collect();
                        if let Some(selected) = selected.as_deref()
                            && !detail
                                .versions
                                .iter()
                                .any(|version| version.version_id == selected)
                        {
                            detail.selected_version = None;
                            detail.deps.clear();
                            detail.deps_error = None;
                            detail.conflicts = None;
                            detail.conflict_error = None;
                        }
                    }
                    Err(error) => {
                        detail.versions_error = Some(error);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn load_community_detail_deps(&mut self, force: bool, cx: &mut Context<Self>) {
        let Some(detail) = self.community.detail.as_ref() else {
            return;
        };
        if detail.tab != DownloadTab::Mod {
            return;
        }
        let Some(file) = detail.selected_file().cloned() else {
            if let Some(detail) = self.community.detail.as_mut() {
                detail.deps.clear();
                detail.deps_loading = false;
                detail.deps_error = None;
                detail.deps_seq = detail.deps_seq.wrapping_add(1);
            }
            cx.notify();
            return;
        };
        let ids = required_project_ids(&file);
        let source = detail.source;
        let version_id = file.version_id.clone();
        let seq = detail.deps_seq.wrapping_add(1);
        let translate = self.settings.download.translate_mode == "zh";
        if let Some(detail) = self.community.detail.as_mut() {
            detail.deps_seq = seq;
            if ids.is_empty() {
                detail.deps.clear();
                detail.deps_loading = false;
                detail.deps_error = None;
                cx.notify();
                return;
            }
            detail.deps.clear();
            detail.deps_loading = true;
            detail.deps_error = None;
        }
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = elytra_domain::util::block_on(async move {
                get_community_details(source, &ids, translate, force)
                    .await
                    .map_err(|error| error.to_string())
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.network").to_string()));
            this.update(cx, |this, cx| {
                let Some(detail) = this.community.detail.as_mut() else {
                    return;
                };
                if detail.deps_seq != seq
                    || detail.selected_version.as_deref() != Some(version_id.as_str())
                {
                    return;
                }
                detail.deps_loading = false;
                match result {
                    Ok(items) => {
                        let urls = items
                            .iter()
                            .filter_map(|item| item.icon_url.clone())
                            .collect();
                        detail.deps = items;
                        detail.deps_error = None;
                        this.load_community_icons(urls, cx);
                    }
                    Err(error) => {
                        detail.deps = Vec::new();
                        detail.deps_error = Some(error);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn load_community_detail_conflicts(&mut self, _force: bool, cx: &mut Context<Self>) {
        let Some(detail) = self.community.detail.as_ref() else {
            return;
        };
        if detail.tab != DownloadTab::Mod {
            return;
        }
        let Some(file) = detail.selected_file().cloned() else {
            return;
        };
        let Some((target_version, target_mc, target_loader)) = self.community_target() else {
            if let Some(detail) = self.community.detail.as_mut() {
                detail.conflicts = None;
                detail.conflicts_loading = false;
                detail.conflict_error = None;
                detail.conflict_seq = detail.conflict_seq.wrapping_add(1);
            }
            return;
        };
        if !version_applies_to_target(&file, &target_mc, &target_loader)
            || !has_declared_incompat(&file)
        {
            if let Some(detail) = self.community.detail.as_mut() {
                detail.conflicts = None;
                detail.conflicts_loading = false;
                detail.conflict_error = None;
                detail.conflict_seq = detail.conflict_seq.wrapping_add(1);
            }
            cx.notify();
            return;
        }
        let source = detail.source;
        let project_id = detail.project.id.clone();
        let version_id = file.version_id.clone();
        let seq = detail.conflict_seq.wrapping_add(1);
        let mods_dir = self
            .game_dir
            .join("versions")
            .join(&target_version)
            .join("mods");
        if let Some(detail) = self.community.detail.as_mut() {
            detail.conflict_seq = seq;
            detail.conflicts = None;
            detail.conflict_error = None;
            detail.conflicts_loading = true;
        }
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        let version_id_thread = version_id.clone();
        std::thread::spawn(move || {
            let result = elytra_domain::util::block_on(async move {
                resolve_mod_conflicts(
                    source,
                    &project_id,
                    &version_id_thread,
                    &target_mc,
                    &target_loader,
                    &mods_dir,
                )
                .await
                .map_err(|error| error.to_string())
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.network").to_string()));
            this.update(cx, |this, cx| {
                let Some(detail) = this.community.detail.as_mut() else {
                    return;
                };
                if detail.conflict_seq != seq
                    || detail.selected_version.as_deref() != Some(version_id.as_str())
                {
                    return;
                }
                detail.conflicts_loading = false;
                match result {
                    Ok(report) => {
                        detail.conflicts = Some(report);
                        detail.conflict_error = None;
                    }
                    Err(error) => {
                        detail.conflicts = None;
                        detail.conflict_error = Some(error);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
