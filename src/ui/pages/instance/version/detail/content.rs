use super::*;

const WORLD_ICON_SIZE: f32 = 36.0;

impl Shell {
    pub(super) fn version_detail_content(
        &self,
        version: &crate::app::model::versions::VersionEntry,
        tab: LaunchTab,
        cx_ref: &Context<Self>,
    ) -> AnyElement {
        if tab == LaunchTab::Saves {
            let worlds: Vec<AnyElement> = self
                .instance
                .world_entries
                .iter()
                .map(|world| {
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
                            .border_0()
                            .child(
                                Icon::new(IconName::Map)
                                    .size(px(size::ICON_MD))
                                    .text_color(rgba(Tone::Brand.color(cx_ref))),
                            )
                            .into_any_element(),
                    };
                    let row_id = SharedString::from(format!("detail-world-{}", world.name));
                    let (hovered, _) = hover::status(row_id.clone(), cx_ref);
                    let preview_root = self
                        .game_dir
                        .join("versions")
                        .join(&version.id)
                        .join("saves")
                        .join(&world.name);
                    let preview = icon_action(
                        self,
                        SharedString::from(format!("detail-world-preview-{}", world.name)),
                        IconName::MapPin,
                        IconActionTone::Brand,
                        size::ICON_BOX_MD,
                        cx_ref,
                    )
                    .tip(t!("worldPreview.open"))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx_ref.listener(move |this, _, _, cx| {
                        this.worldmap_open_root(preview_root.clone(), cx);
                    }));
                    resource_row(
                        self,
                        ResourceRow::new(row_id, leading, world.name.clone())
                            .subtitle(
                                t!(
                                    "launch.version.lastPlayed",
                                    date = fmt_unix(world.last_modified)
                                )
                                .to_string(),
                            )
                            .actions(if hovered {
                                div()
                                    .flex()
                                    .items_center()
                                    .child(preview)
                                    .into_any_element()
                            } else {
                                div().into_any_element()
                            })
                            .tail_width(40.),
                        None,
                        cx_ref,
                    )
                })
                .collect();
            if worlds.is_empty() {
                empty_state(
                    self,
                    EmptyState::page(t!("launch.version.emptyWorlds").to_string())
                        .icon(LaunchTab::Saves.icon())
                        .icon_size(size::ICON_2XL)
                        .grow(),
                )
            } else {
                div()
                    .id("detail-world-list")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .p(px(spacing::N6))
                    .gap(px(spacing::N2))
                    .overflow_y_scrollbar()
                    .children(worlds)
                    .into_any_element()
            }
        } else {
            let kind = tab.dir_name().to_string();
            let details_key = format!("{}/{}", version.id, kind);
            let details_fresh =
                self.instance.file_details_for.as_deref() == Some(details_key.as_str());
            let translated = self.settings.download.translate_mode == "zh";
            let items: Vec<AnyElement> = self
                .instance
                .detail_items
                .iter()
                .map(|item| {
                    let name = item.name.clone();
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
                    let mut meta = vec![fmt_size(item.size)];
                    if !item.enabled {
                        meta.push(t!("settings.version.setup.mods.disabledBadge").to_string());
                    }
                    let pending =
                        details_fresh && self.instance.file_identify_pending.contains(&name);
                    let failed =
                        details_fresh && self.instance.file_identify_failed.contains(&name);
                    community_file_row(
                        self,
                        CommunityFileRowSpec {
                            id: SharedString::from(format!("launch-{kind}-{name}")),
                            title,
                            local_name: name,
                            description,
                            meta: meta.join(" · "),
                            icon_url: detail.and_then(|detail| detail.icon_url.clone()),
                            fallback_icon: if item.is_dir {
                                IconName::Folder
                            } else {
                                tab.icon()
                            },
                            selected: false,
                            disabled: !item.enabled,
                            pending,
                            failed,
                        },
                        |_, _, _| {},
                        cx_ref,
                    )
                })
                .collect();
            if self.instance.detail_items.is_empty() {
                if details_fresh && self.instance.file_details_loading {
                    loading_line(
                        self,
                        t!(if tab == LaunchTab::Mods {
                            "launch.version.loadingMods"
                        } else {
                            "launch.version.loading"
                        })
                        .to_string(),
                    )
                } else {
                    let empty_text = if tab == LaunchTab::Mods && version.is_mod_loader() {
                        t!("launch.version.emptyModsLoader").to_string()
                    } else {
                        tab.empty()
                    };
                    empty_state(
                        self,
                        EmptyState::page(empty_text)
                            .icon(tab.icon())
                            .icon_size(size::ICON_2XL)
                            .grow(),
                    )
                }
            } else {
                let mut children: Vec<AnyElement> = Vec::new();
                if details_fresh && self.instance.file_details_network_error {
                    children.push(
                        Text::new(
                            t!(if tab == LaunchTab::Mods {
                                "launch.version.modInfoPartial"
                            } else {
                                "launch.version.resourceInfoPartial"
                            })
                            .to_string(),
                        )
                        .tone(TextTone::Danger)
                        .size(TextSize::Xs)
                        .px(px(spacing::N8))
                        .pb(px(spacing::N6))
                        .into_any_element(),
                    );
                }
                children.extend(items);
                div()
                    .id("detail-resource-list")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .p(px(spacing::N6))
                    .gap(px(spacing::N2))
                    .overflow_y_scrollbar()
                    .children(children)
                    .into_any_element()
            }
        }
    }
}
