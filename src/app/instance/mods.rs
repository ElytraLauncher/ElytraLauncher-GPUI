use super::*;

impl Shell {
    pub(crate) fn check_instance_mod_updates(
        &mut self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) {
        if self.instance.updates_checking {
            return;
        }
        self.instance.updates_checking = true;
        cx.notify();
        let mods_dir = self
            .game_dir
            .join("versions")
            .join(&version.id)
            .join("mods");
        let mc = version.mc_version.clone();
        let loader = version.loader.clone();
        let version_id = version.id.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let updates = elytra_domain::util::block_on(async move {
                let files = elytra_domain::game::updates::scan_mod_files(&mods_dir);
                if files.is_empty() {
                    return Vec::new();
                }
                elytra_domain::game::updates::check_updates(&mods_dir, &files, &mc, &loader).await
            });
            let _ = tx.send(updates);
        });
        cx.spawn(async move |this, cx| {
            let updates = rx.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                this.instance.updates_checking = false;
                this.instance.updates_checked = true;
                if updates.is_empty() {
                    this.show_toast(t!("settings.version.setup.mods.noUpdate").to_string(), cx);
                } else {
                    this.show_toast(
                        t!(
                            "settings.version.setup.mods.updateFound",
                            count = updates.len().to_string()
                        )
                        .to_string(),
                        cx,
                    );
                }
                this.instance.updates = updates;
                this.instance.updates_for = Some(version_id.clone());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn update_selected_mods(&mut self, cx: &mut Context<Self>) {
        let targets: Vec<elytra_domain::game::updates::ModUpdate> = self
            .instance
            .updates
            .iter()
            .filter(|update| self.instance.selected_versions.contains(&update.file_name))
            .cloned()
            .collect();
        if targets.is_empty() {
            return;
        }
        self.update_mods(targets, cx);
    }

    fn update_mods(
        &mut self,
        targets: Vec<elytra_domain::game::updates::ModUpdate>,
        cx: &mut Context<Self>,
    ) {
        let Some(version_id) = self
            .selected
            .and_then(|index| self.versions.get(index))
            .map(|version| version.id.clone())
        else {
            return;
        };
        let mods_dir = self
            .game_dir
            .join("versions")
            .join(&version_id)
            .join("mods");
        for update in &targets {
            self.instance.updating.insert(update.file_name.clone());
        }
        self.instance.selected_versions.clear();
        cx.notify();
        let names: Vec<String> = targets
            .iter()
            .map(|update| update.file_name.clone())
            .collect();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let mut first_error = None;
            for update in &targets {
                let result =
                    elytra_domain::util::block_on(elytra_domain::game::updates::update_mod_file(
                        &mods_dir,
                        &update.file_name,
                        &update.file_url,
                        &update.file_sha1,
                    ));
                if let Err(error) = result
                    && first_error.is_none()
                {
                    first_error = Some(error.to_string());
                }
            }
            let _ = tx.send(first_error);
        });
        cx.spawn(async move |this, cx| {
            let error = rx.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                for name in &names {
                    this.instance.updating.remove(name);
                }
                this.instance
                    .updates
                    .retain(|update| !names.contains(&update.file_name));
                if let Some(error) = error {
                    let message = format_error_text(&error);
                    this.push_sys_log(message.clone());
                    this.show_toast(message, cx);
                } else {
                    let message = t!("settings.version.setup.mods.updated").to_string();
                    this.push_sys_log(message.clone());
                    this.show_toast(message, cx);
                }
                this.refresh_detail_items();
                if let Some(id) = this.current_version_id() {
                    this.load_instance_file_details(&id, "mods", true, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn toggle_selected_mods(&mut self, cx: &mut Context<Self>) {
        let Some(mods_dir) = self.current_version_dir().map(|dir| dir.join("mods")) else {
            return;
        };
        let targets: Vec<(String, bool)> = self
            .instance
            .detail_items
            .iter()
            .filter(|item| self.instance.selected_versions.contains(&item.name))
            .map(|item| (item.name.clone(), item.enabled))
            .collect();
        if targets.is_empty() {
            return;
        }
        let enabling = targets.iter().all(|(_, enabled)| !enabled);
        let mut changed = 0u32;
        let mut failed = 0u32;
        for (name, enabled) in &targets {
            let normal = mods_dir.join(name);
            let disabled = mods_dir.join(format!("{name}.disabled"));
            let result = if enabling && !enabled {
                std::fs::rename(&disabled, &normal)
            } else if !enabling && *enabled {
                std::fs::rename(&normal, &disabled)
            } else {
                continue;
            };
            match result {
                Ok(()) => changed += 1,
                Err(error) => {
                    failed += 1;
                    self.push_sys_log(
                        t!("logs.toggleResourceFailed", error = error.to_string()).to_string(),
                    );
                }
            }
        }
        if changed > 0 {
            let key = if enabling {
                "settings.version.setup.mods.toggledEnabled"
            } else {
                "settings.version.setup.mods.toggledDisabled"
            };
            self.show_toast(t!(key, count = changed.to_string()).to_string(), cx);
        }
        if failed > 0 {
            self.show_toast(
                t!(
                    "settings.version.setup.mods.toggleFailed",
                    count = failed.to_string()
                )
                .to_string(),
                cx,
            );
        }
        self.instance.selected_versions.clear();
        self.refresh_detail_items();
        if let Some(id) = self.current_version_id() {
            self.load_instance_file_details(&id, "mods", true, cx);
        }
        cx.notify();
    }
}
