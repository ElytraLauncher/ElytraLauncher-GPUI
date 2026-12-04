use super::*;

const WORLD_ICON_SIZE: f32 = 36.0;

impl Shell {
    pub(crate) fn settings_saves_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let version_id = version.id.clone();
        let open = setup_action(
            self,
            "saves-open-folder",
            IconName::FolderOpen,
            t!("settings.version.setup.saves.openFolder").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_instance_folder(&version_id, "saves", cx);
        }));
        let names: Vec<String> = self
            .instance
            .world_entries
            .iter()
            .map(|world| world.name.clone())
            .collect();
        let all_selected = !names.is_empty()
            && names
                .iter()
                .all(|name| self.instance.selected_versions.contains(name));
        let rows: Vec<AnyElement> = self
            .instance
            .world_entries
            .iter()
            .map(|world| {
                let name = world.name.clone();
                let selected = self.instance.selected_versions.contains(&name);
                let leading: AnyElement = match &world.icon {
                    Some(icon) => img(icon.clone())
                        .size(px(WORLD_ICON_SIZE))
                        .rounded(px(radius::MD))
                        .object_fit(ObjectFit::Cover)
                        .into_any_element(),
                    None => Surface::brand()
                        .size(px(WORLD_ICON_SIZE))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::MD))
                        .child(
                            Icon::new(IconName::Map)
                                .size(px(size::ICON_MD))
                                .text_color(rgba(Tone::Brand.color(cx))),
                        )
                        .into_any_element(),
                };
                let click_name = name.clone();
                let preview_name = name.clone();
                let preview_root = self
                    .game_dir
                    .join("versions")
                    .join(&version.id)
                    .join("saves")
                    .join(&preview_name);
                let preview = icon_action(
                    self,
                    SharedString::from(format!("settings-save-preview-{name}")),
                    IconName::MapPin,
                    IconActionTone::Brand,
                    size::ICON_BOX_MD,
                    cx,
                )
                .tip(t!("worldPreview.open"))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.worldmap_open_root(preview_root.clone(), cx);
                }));
                resource_row(
                    self,
                    ResourceRow::new(
                        SharedString::from(format!("settings-save-{name}")),
                        leading,
                        name,
                    )
                    .subtitle(
                        t!(
                            "settings.version.setup.saves.lastPlayed",
                            date = fmt_unix(world.last_modified)
                        )
                        .to_string(),
                    )
                    .selected(selected)
                    .actions(
                        div()
                            .flex()
                            .items_center()
                            .child(preview)
                            .into_any_element(),
                    )
                    .tail_width(40.),
                    Some(Box::new(cx.listener(move |this, _, _, cx| {
                        this.toggle_instance_selection(&click_name);
                        cx.notify();
                    }))),
                    cx,
                )
            })
            .collect();
        let body = if rows.is_empty() {
            empty_state(
                self,
                EmptyState::page(t!("settings.version.setup.saves.empty").to_string())
                    .icon(IconName::Map)
                    .icon_size(size::ICON_2XL)
                    .grow(),
            )
        } else {
            list_scroll("settings-saves-list", rows)
        };
        let footer = if self.instance.selected_versions.is_empty() {
            None
        } else {
            let selected: Vec<String> = self.instance.selected_versions.iter().cloned().collect();
            Some(batch_action_bar(
                self,
                BatchActionBarSpec {
                    all_selected,
                    count: selected.len(),
                    actions: vec![
                        interactive_card("saves-batch-delete", cx)
                            .px(px(spacing::N14))
                            .py(px(spacing::N6))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.request_instance_delete("saves", selected.clone(), cx);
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
                    boxed: true,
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
                IconName::Map,
                t!("settings.version.setup.saves.title").to_string(),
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
