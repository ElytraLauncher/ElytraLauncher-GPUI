use crate::ui::pages::instance::{online, version_subtitle};

use super::*;

impl Shell {
    pub(crate) fn version_detail_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(version) = self
            .selected
            .and_then(|index| self.versions.get(index))
            .cloned()
        else {
            return div()
                .flex()
                .flex_1()
                .h_full()
                .items_center()
                .justify_center()
                .child(empty_state(
                    self,
                    EmptyState::page(t!("launch.noSelection").to_string())
                        .icon(IconName::FileText)
                        .icon_size(size::ICON_2XL),
                ))
                .into_any_element();
        };

        let tab = self.launch_tab;
        let version_dir = self.game_dir.join("versions").join(&version.id);
        let icon_source = version_icon_source(&version_dir, &version.loader);
        let subtitle = version_subtitle(&version);
        let available = LaunchTab::available(&version);
        let cx_ref = &*cx;

        let setup_id = version.id.clone();
        let icon_id = version.id.clone();
        let rename_id = version.id.clone();
        let actions = div()
            .flex()
            .items_center()
            .gap(px(spacing::N2))
            .child(
                self.detail_icon_button("detail-setup", IconName::Settings2, cx_ref)
                    .tip(t!("launch.action.setup"))
                    .on_click(cx_ref.listener(move |this, _, _, cx| {
                        this.open_instance_settings(&setup_id, cx);
                    })),
            )
            .child(
                self.detail_icon_button("detail-icon", IconName::ImagePlus, cx_ref)
                    .tip(t!("launch.action.addIcon"))
                    .on_click(cx_ref.listener(move |this, _, window, cx| {
                        let version_dir = this.game_dir.join("versions").join(&icon_id);
                        let rx = cx.prompt_for_paths(PathPromptOptions {
                            files: true,
                            directories: false,
                            multiple: false,
                            prompt: None,
                        });
                        cx.spawn_in(window, async move |this, cx| {
                            let result = rx.await;
                            this.update_in(cx, |this, _window, cx| {
                                let Ok(Ok(Some(paths))) = result else {
                                    return;
                                };
                                let Some(path) = paths.into_iter().next() else {
                                    return;
                                };
                                match std::fs::read(&path) {
                                    Ok(bytes)
                                        if bytes.len() <= 1024 * 1024
                                            && elytra_domain::util::is_supported_image(&bytes) =>
                                    {
                                        let target = version_dir.join(
                                            elytra_domain::game::version::icon::CUSTOM_ICON_NAME,
                                        );
                                        match std::fs::write(target, bytes) {
                                            Ok(()) => {
                                                this.push_sys_log(
                                                    t!("launch.version.iconUpdated").to_string(),
                                                );
                                                this.show_toast(
                                                    t!("launch.version.iconUpdated").to_string(),
                                                    cx,
                                                );
                                            }
                                            Err(error) => {
                                                let message = t!(
                                                    "errors.version.iconWrite",
                                                    error = error.to_string()
                                                )
                                                .to_string();
                                                this.push_sys_log(message.clone());
                                                this.show_toast(message, cx);
                                            }
                                        }
                                    }
                                    Ok(_) => {
                                        let message = t!("errors.version.iconFormat").to_string();
                                        this.push_sys_log(message.clone());
                                        this.show_toast(message, cx);
                                    }
                                    Err(error) => {
                                        let message = t!(
                                            "errors.version.iconRead",
                                            error = error.to_string()
                                        )
                                        .to_string();
                                        this.push_sys_log(message.clone());
                                        this.show_toast(message, cx);
                                    }
                                }
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                    })),
            )
            .child(
                self.detail_icon_button("detail-rename", IconName::Pencil, cx_ref)
                    .tip(t!("launch.action.rename"))
                    .on_click(cx_ref.listener(move |this, _, window, cx| {
                        this.instance.version_rename_target = Some(rename_id.clone());
                        this.instance.version_rename_error = None;
                        this.close_all_transient_popups(cx);
                        this.instance.version_rename_open = true;
                        this.instance.version_rename_state.update(cx, |state, cx| {
                            state.set_value(rename_id.clone(), window, cx);
                        });
                        cx.notify();
                    })),
            )
            .into_any_element();

        let header = div()
            .flex_none()
            .child(resource_row(
                self,
                ResourceRow::new(
                    SharedString::from(format!("detail-head-{}", version.id)),
                    img(icon_source)
                        .size(px(size::ICON_LG))
                        .rounded(px(radius::XXS))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element(),
                    version.id.clone(),
                )
                .subtitle(subtitle)
                .tail_width(96.)
                .trailing(div().into_any_element())
                .actions(actions),
                {
                    let row_version_id = version.id.clone();
                    Some(Box::new(cx_ref.listener(move |this, _, _, cx| {
                        this.open_instance_settings(&row_version_id, cx);
                    })))
                },
                cx_ref,
            ))
            .child(Divider::horizontal());

        let open_dir = version_dir.clone();
        let open_kind = tab.dir_name().to_string();
        let rail_w = (self.viewport_width * size::DETAIL_RAIL_RATIO)
            .clamp(size::DETAIL_RAIL_MIN_W, size::DETAIL_RAIL_MAX_W);
        let rail = Surface::card()
            .w(px(rail_w))
            .flex_none()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .py(px(spacing::N8))
            .gap(px(spacing::N6))
            .rounded(px(0.))
            .border_0()
            .children(available.iter().copied().map(|item| {
                let active = item == tab;
                let id = SharedString::from(format!("detail-tab-{}", item as u8));
                IconButton::new(id, item.icon())
                    .size(size::ICON_BOX_XL)
                    .tone(IconButtonTone::Brand)
                    .active(active)
                    .on_click(cx_ref.listener(move |this, _, _, cx| {
                        this.launch_tab = item;
                        this.refresh_launch_items_with_details(cx);
                        cx.notify();
                    }))
            }))
            .child(div().flex_1())
            .child(
                IconButton::new("detail-open-folder", IconName::FolderOpen)
                    .size(size::ICON_BOX_XL)
                    .tone(IconButtonTone::Neutral)
                    .on_click(cx_ref.listener(move |_this, _, _, cx| {
                        let target = if open_kind.is_empty() {
                            open_dir.clone()
                        } else {
                            open_dir.join(&open_kind)
                        };
                        let _ = std::fs::create_dir_all(&target);
                        cx.open_with_system(&target);
                        cx.notify();
                    })),
            );

        let content = if tab == LaunchTab::Saves {
            let worlds: Vec<AnyElement> = self
                .instance
                .world_entries
                .iter()
                .map(|world| {
                    let leading: AnyElement = match &world.icon {
                        Some(icon) => img(icon.clone())
                            .size(px(36.))
                            .rounded(px(radius::MD))
                            .object_fit(ObjectFit::Cover)
                            .into_any_element(),
                        None => Surface::brand()
                            .size(px(36.))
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
        };

        let folder_dir = version_dir.clone();
        let repair_id = version.id.clone();
        let repair_title = t!(
            "launch.version.repairTaskName",
            version = version.id.clone()
        )
        .to_string();
        let repairing = self.install.tasks.iter().any(|task| {
            task.title == repair_title && !task.done.load(std::sync::atomic::Ordering::Relaxed)
        });
        let footer = Surface::card()
            .flex()
            .flex_none()
            .gap(px(spacing::N8))
            .p(px(spacing::N12))
            .rounded_b(px(radius::XL))
            .border_0()
            .child(
                action_button(
                    "detail-folder",
                    Some(IconName::FolderOpen),
                    t!("launch.action.gameFolder").to_string(),
                    ButtonTone::Secondary,
                    ButtonSize::Md,
                    false,
                    cx_ref,
                )
                .flex_1()
                .rounded(px(radius::MD))
                .on_click(cx_ref.listener(move |_this, _, _, cx| {
                    let _ = std::fs::create_dir_all(&folder_dir);
                    cx.open_with_system(&folder_dir);
                    cx.notify();
                })),
            )
            .child(
                action_button(
                    "detail-repair",
                    Some(if repairing {
                        IconName::RefreshCw
                    } else {
                        IconName::CloudDownload
                    }),
                    if repairing {
                        t!("launch.action.checking").to_string()
                    } else {
                        t!("launch.action.repair").to_string()
                    },
                    ButtonTone::Secondary,
                    ButtonSize::Md,
                    repairing || self.launch.is_running(),
                    cx_ref,
                )
                .flex_1()
                .rounded(px(radius::MD))
                .on_click(cx_ref.listener(move |this, _, _, cx| {
                    this.repair_version(&repair_id, cx);
                    cx.notify();
                })),
            );

        Surface::card()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .rounded(px(radius::XL))
            .shadow_md()
            .overflow_hidden()
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(rail)
                    .child(Divider::vertical())
                    .child(transition::switch_in(
                        SharedString::from(format!("detail-{}", tab as u8)),
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .min_h_0()
                            .child(content),
                    )),
            )
            .child(online::online_panel(self, cx))
            .child(Divider::horizontal())
            .child(footer)
            .into_any_element()
    }

    fn detail_icon_button(
        &self,
        id: &'static str,
        icon: IconName,
        cx: &Context<Self>,
    ) -> HoverRoot {
        icon_action(self, id, icon, IconActionTone::Brand, size::ICON_BOX_MD, cx)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
}
