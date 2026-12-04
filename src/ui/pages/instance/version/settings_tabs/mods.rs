use super::*;

const TAB_INDICATOR_RADIUS: f32 = 1.0;

impl Shell {
    pub(crate) fn settings_mods_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let query = self
            .instance
            .detail_search
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        let updatable = self.instance.mod_tab == 1;
        let updates_fresh = self.instance.updates_for.as_deref() == Some(version.id.as_str());
        let updates: Vec<&elytra_domain::game::updates::ModUpdate> = if updates_fresh {
            self.instance.updates.iter().collect()
        } else {
            Vec::new()
        };
        let updates_checked = updates_fresh && self.instance.updates_checked;
        let updates_count = updates.len();
        let details_key = format!("{}/mods", version.id);
        let details_fresh = self.instance.file_details_for.as_deref() == Some(details_key.as_str());
        let items: Vec<ResourceItem> = self
            .instance
            .detail_items
            .iter()
            .filter(|item| {
                (query.is_empty() || item.name.to_lowercase().contains(&query))
                    && (!updatable || updates.iter().any(|update| update.file_name == item.name))
            })
            .cloned()
            .collect();
        let all_names: Vec<String> = items.iter().map(|item| item.name.clone()).collect();
        let all_selected = !all_names.is_empty()
            && all_names
                .iter()
                .all(|name| self.instance.selected_versions.contains(name));

        let search_card = Surface::card()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .px(px(spacing::N14))
            .py(px(spacing::N10))
            .child(
                Icon::new(IconName::Search)
                    .size(px(size::ICON_SM))
                    .text_color(rgba(Tone::Neutral.color(cx))),
            )
            .child(
                div()
                    .flex_1()
                    .child(Input::new(&self.instance.detail_search).h(px(size::INPUT_H_SM))),
            );

        let tab = |index: usize, label: String, cx: &mut Context<Self>| {
            let active = self.instance.mod_tab == index;
            div()
                .id(SharedString::from(format!("mods-tab-{index}")))
                .relative()
                .px(px(spacing::N12))
                .py(px(spacing::N10))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.instance.mod_tab = index;
                    this.instance.selected_versions.clear();
                    cx.notify();
                }))
                .child(
                    Text::new(label)
                        .tone(if active {
                            TextTone::Brand
                        } else {
                            TextTone::Secondary
                        })
                        .size(TextSize::Base)
                        .weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        }),
                )
                .children(active.then(|| {
                    div()
                        .absolute()
                        .left(px(spacing::N12))
                        .right(px(spacing::N12))
                        .bottom_0()
                        .h(px(size::FOCUS_LINE_H))
                        .rounded(px(TAB_INDICATOR_RADIUS))
                        .bg(rgba(Tone::Brand.color(cx)))
                }))
        };

        let check_label = if self.instance.updates_checking {
            t!("settings.version.setup.mods.checking").to_string()
        } else {
            t!("settings.version.setup.mods.checkUpdates").to_string()
        };
        let check = setup_action(
            self,
            "mods-check-updates",
            IconName::RefreshCw,
            check_label,
            self.instance.updates_checking || self.instance.detail_items.is_empty(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(version) = this
                .selected
                .and_then(|index| this.versions.get(index))
                .cloned()
            {
                this.check_instance_mod_updates(&version, cx);
            }
        }));
        let open_folder = setup_action(
            self,
            "mods-open-folder",
            IconName::FolderOpen,
            t!("settings.version.setup.common.openFolder").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(id) = this.current_version_id() {
                this.open_instance_folder(&id, "mods", cx);
            }
        }));

        let rows: Vec<AnyElement> = items
            .iter()
            .map(|item| {
                let name = item.name.clone();
                let selected = self.instance.selected_versions.contains(&name);
                let detail = details_fresh
                    .then(|| self.instance.file_details.get(&name))
                    .flatten();
                let update = updates
                    .iter()
                    .find(|update| update.file_name == name)
                    .copied();
                let updating = self.instance.updating.contains(&name);
                let translated = self.settings.download.translate_mode == "zh";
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
                if updating {
                    meta.push(t!("settings.version.setup.mods.updating").to_string());
                } else if let Some(update) = update {
                    meta.push(format!("→ v{}", update.latest_version));
                }
                let pending = details_fresh && self.instance.file_identify_pending.contains(&name);
                let failed = details_fresh && self.instance.file_identify_failed.contains(&name);
                let click_name = name.clone();
                community_file_row(
                    self,
                    CommunityFileRowSpec {
                        id: SharedString::from(format!("settings-mod-{name}")),
                        title,
                        local_name: name,
                        description,
                        meta: meta.join(" · "),
                        icon_url: detail.and_then(|detail| detail.icon_url.clone()),
                        fallback_icon: if item.is_dir {
                            IconName::Folder
                        } else {
                            IconName::Puzzle
                        },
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

        let body = if self.instance.detail_items.is_empty() {
            empty_state(
                self,
                EmptyState::page(t!("settings.version.setup.mods.empty").to_string())
                    .icon(IconName::Puzzle)
                    .icon_size(size::ICON_2XL)
                    .grow(),
            )
        } else if rows.is_empty() {
            empty_state(
                self,
                EmptyState::page(if updatable {
                    if updates_checked {
                        t!("settings.version.setup.mods.noUpdate").to_string()
                    } else {
                        t!("settings.version.setup.mods.clickCheck").to_string()
                    }
                } else {
                    t!("settings.version.setup.mods.noMatch", query = query).to_string()
                })
                .icon(IconName::Puzzle)
                .icon_size(size::ICON_2XL)
                .grow(),
            )
        } else {
            let mut list_children: Vec<AnyElement> = Vec::new();
            if details_fresh && self.instance.file_details_network_error {
                list_children.push(
                    Text::new(t!("settings.version.setup.mods.networkWarn"))
                        .tone(TextTone::Danger)
                        .size(TextSize::Xs)
                        .pb(px(spacing::N6))
                        .into_any_element(),
                );
            }
            list_children.extend(rows);
            list_scroll("settings-mods-list", list_children)
        };
        let body = transition::switch_in(
            SharedString::from(format!("mods-tab-{}", updatable as u8)),
            div().flex().flex_col().flex_1().min_h_0().child(body),
        )
        .into_any_element();

        let footer = if self.instance.selected_versions.is_empty() {
            None
        } else {
            let names: Vec<String> = self.instance.selected_versions.iter().cloned().collect();
            let update_names: Vec<String> = self
                .instance
                .updates
                .iter()
                .filter(|update| self.instance.selected_versions.contains(&update.file_name))
                .map(|update| update.file_name.clone())
                .collect();
            let selected_enabled = self
                .instance
                .detail_items
                .iter()
                .filter(|item| self.instance.selected_versions.contains(&item.name) && item.enabled)
                .count();
            let enable_label = if selected_enabled == 0 {
                t!("settings.version.setup.mods.enable").to_string()
            } else {
                t!("settings.version.setup.mods.disable").to_string()
            };
            let mut actions = vec![
                interactive_card("mods-batch-toggle", cx)
                    .px(px(spacing::N14))
                    .py(px(spacing::N6))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_selected_mods(cx);
                    }))
                    .child(
                        Text::new(enable_label)
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm),
                    )
                    .into_any_element(),
            ];
            if !update_names.is_empty() {
                actions.push(
                    selectable_card("mods-batch-update", true, cx)
                        .px(px(spacing::N14))
                        .py(px(spacing::N6))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.update_selected_mods(cx);
                        }))
                        .child(
                            Text::new(t!(
                                "settings.version.setup.mods.updateCount",
                                count = update_names.len()
                            ))
                            .tone(TextTone::Brand)
                            .size(TextSize::Sm),
                        )
                        .into_any_element(),
                );
            }
            actions.push(
                interactive_card("mods-batch-delete", cx)
                    .px(px(spacing::N14))
                    .py(px(spacing::N6))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.request_instance_delete("mods", names.clone(), cx);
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
            );
            Some(batch_action_bar(
                self,
                BatchActionBarSpec {
                    all_selected,
                    count: self.instance.selected_versions.len(),
                    actions,
                    boxed: false,
                },
                cx.listener(move |this, _, _, cx| {
                    if all_selected {
                        for name in &all_names {
                            this.instance.selected_versions.remove(name);
                        }
                    } else {
                        for name in &all_names {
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
            .child(search_card)
            .child(
                Surface::card()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .w_full()
                    .min_w(px(0.))
                    .min_h_0()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(spacing::N8))
                            .px(px(spacing::N14))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .child(tab(
                                        0,
                                        t!(
                                            "settings.version.setup.mods.tabAll",
                                            count = self.instance.detail_items.len()
                                        )
                                        .to_string(),
                                        cx,
                                    ))
                                    .child(tab(
                                        1,
                                        t!(
                                            "settings.version.setup.mods.tabUpdatable",
                                            count = updates_count
                                        )
                                        .to_string(),
                                        cx,
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N8))
                                    .child(check)
                                    .child(open_folder),
                            ),
                    )
                    .child(Divider::horizontal())
                    .child(list_card(body, footer)),
            )
            .into_any_element()
    }
}
