use super::*;

impl Shell {
    pub(crate) fn settings_resource_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (icon, title_key, kind) = match self.instance.detail_tab {
            DetailTab::Resourcepacks => (
                IconName::Palette,
                "settings.version.setup.resource.kindResourcepacks",
                "resourcepacks",
            ),
            DetailTab::Shaderpacks => (
                IconName::Sun,
                "settings.version.setup.resource.kindShaderpacks",
                "shaderpacks",
            ),
            _ => (
                IconName::Database,
                "settings.version.setup.resource.kindDatapacks",
                "datapacks",
            ),
        };
        let kind_label = t!(title_key).to_string();
        let kind_owned = kind.to_string();
        let version_id = version.id.clone();
        let details_key = format!("{}/{}", version.id, kind);
        let details_fresh = self.instance.file_details_for.as_deref() == Some(details_key.as_str());
        let translated = self.settings.download.translate_mode == "zh";
        let open = setup_action(
            self,
            "resource-open-folder",
            IconName::FolderOpen,
            t!("settings.version.setup.common.openFolder").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_instance_folder(&version_id, &kind_owned, cx);
        }));
        let names: Vec<String> = self
            .instance
            .detail_items
            .iter()
            .map(|item| item.name.clone())
            .collect();
        let all_selected = !names.is_empty()
            && names
                .iter()
                .all(|name| self.instance.selected_versions.contains(name));
        let rows: Vec<AnyElement> = self
            .instance
            .detail_items
            .iter()
            .map(|item| {
                let name = item.name.clone();
                let selected = self.instance.selected_versions.contains(&name);
                let detail = details_fresh
                    .then(|| self.instance.file_details.get(&name))
                    .flatten();
                let title = detail
                    .and_then(|detail| {
                        if translated {
                            detail.title_zh.clone().or_else(|| detail.title.clone())
                        } else {
                            detail.title.clone()
                        }
                    })
                    .unwrap_or_else(|| name.clone());
                let description = detail.and_then(|detail| {
                    if translated {
                        detail
                            .description_zh
                            .clone()
                            .or_else(|| detail.description.clone())
                    } else {
                        detail.description.clone()
                    }
                });
                let mut meta: Vec<String> = vec![fmt_size(item.size)];
                if !item.enabled {
                    meta.push(t!("settings.version.setup.mods.disabledBadge").to_string());
                }
                let pending = details_fresh && self.instance.file_identify_pending.contains(&name);
                let failed = details_fresh && self.instance.file_identify_failed.contains(&name);
                let click_name = name.clone();
                community_file_row(
                    self,
                    CommunityFileRowSpec {
                        id: SharedString::from(format!("settings-res-{kind}-{name}")),
                        title,
                        local_name: name,
                        description,
                        meta: meta.join(" · "),
                        icon_url: detail.and_then(|detail| detail.icon_url.clone()),
                        fallback_icon: if item.is_dir { IconName::Folder } else { icon },
                        selected,
                        disabled: !item.enabled,
                        pending,
                        failed,
                    },
                    cx.listener(move |this, _, _, cx| {
                        this.toggle_instance_selection(&click_name);
                        cx.notify();
                    }),
                    cx,
                )
            })
            .collect();
        let body = if rows.is_empty() {
            empty_state(
                self,
                EmptyState::page(
                    t!(
                        "settings.version.setup.resource.empty",
                        kind = kind_label.clone()
                    )
                    .to_string(),
                )
                .icon(icon)
                .icon_size(size::ICON_2XL)
                .grow(),
            )
        } else {
            let mut list_children: Vec<AnyElement> = Vec::new();
            if details_fresh && self.instance.file_details_network_error {
                list_children.push(
                    Text::new(t!("settings.version.setup.resource.networkWarn"))
                        .tone(TextTone::Danger)
                        .size(TextSize::Xs)
                        .pb(px(spacing::N6))
                        .into_any_element(),
                );
            }
            list_children.extend(rows);
            list_scroll("settings-resource-list", list_children)
        };
        let footer = if self.instance.selected_versions.is_empty() {
            None
        } else {
            let selected: Vec<String> = self.instance.selected_versions.iter().cloned().collect();
            let delete_kind = kind.to_string();
            Some(batch_action_bar(
                self,
                BatchActionBarSpec {
                    all_selected,
                    count: selected.len(),
                    actions: vec![
                        interactive_card("resource-batch-delete", cx)
                            .px(px(spacing::N14))
                            .py(px(spacing::N6))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.request_instance_delete(&delete_kind, selected.clone(), cx);
                            }))
                            .child(
                                Text::new(t!(
                                    "settings.version.setup.common.deleteCount",
                                    count = self.instance.selected_versions.len()
                                ))
                                .tone(TextTone::Danger)
                                .size(TextSize::Sm),
                            )
                            .into_any_element(),
                    ],
                    boxed: false,
                },
                cx.listener(move |this, _, _, cx| {
                    if all_selected {
                        for name in &names {
                            this.instance.selected_versions.remove(name);
                        }
                    } else {
                        for name in &names {
                            this.instance.selected_versions.insert(name.clone());
                        }
                    }
                    cx.notify();
                }),
                cx.listener(|this, _, _, cx| {
                    this.instance.selected_versions.clear();
                    cx.notify();
                }),
                cx,
            ))
        };
        page_container()
            .child(head_card(
                icon,
                t!("settings.version.setup.resource.title", kind = kind_label).to_string(),
                Some(open.into_any_element()),
                cx,
            ))
            .child(
                Surface::card()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .w_full()
                    .min_w(px(0.))
                    .min_h_0()
                    .overflow_hidden()
                    .child(body)
                    .children(footer),
            )
            .into_any_element()
    }
}
