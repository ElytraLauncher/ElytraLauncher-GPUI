use std::path::Path;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::core::versions::{VersionEntry, loader_title};
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;
use crate::ui::version::loader_icon_path;

impl Shell {
    fn instance_detail_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let direction = if self.instance_nav_forward {
            24.0
        } else {
            -24.0
        };
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .flex_1()
            .min_h_0()
            .h_full()
            .bg(rgba(self.palette.surface_page))
            .p(px(spacing::XL))
            .child(
                self.hoverable(
                    "instance-detail-back",
                    HoverConfig::new()
                        .bg(0x00000000, self.palette.surface_hover)
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(spacing::SM))
                .py(px(4.))
                .w(px(72.))
                .cursor_pointer()
                .text_size(px(font::SM))
                .text_color(rgba(self.palette.text_secondary))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.instance_detail = false;
                    cx.notify();
                }))
                .child(Icon::new(IconName::ArrowLeft).size(px(16.)))
                .child(t!("settings.version.setup.back").to_string()),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.version_detail_card(cx)),
            )
            .with_animation(
                SharedString::from("instance-detail"),
                Animation::new(motion::NORMAL).with_easing(motion::ease),
                move |el, delta| el.opacity(delta).ml(px(direction * (1.0 - delta))),
            )
            .into_any_element()
    }

    pub(crate) fn instance_page(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.instance_detail {
            return self.instance_detail_panel(cx);
        }
        let list_direction = if self.instance_nav_forward {
            -24.0
        } else {
            24.0
        };
        let query = self
            .instance_search
            .read(cx)
            .value()
            .to_string()
            .to_lowercase();
        let filtered: Vec<(usize, VersionEntry)> = self
            .versions
            .iter()
            .enumerate()
            .filter(|(_, version)| {
                query.is_empty()
                    || version.id.to_lowercase().contains(&query)
                    || version.loader.to_lowercase().contains(&query)
                    || version.mc_version.contains(&query)
            })
            .map(|(index, version)| (index, version.clone()))
            .collect();
        let expanded = self.instance_expanded;
        let closing = self.instance_closing;
        let count = filtered.len();
        let cx_ref = &*cx;

        let rows: Vec<AnyElement> = filtered
            .into_iter()
            .map(|(index, version)| {
                let active = self.selected == Some(index);
                let row_id = SharedString::from(format!("instance-row-{index}"));
                let state = self.hover_states.get(&row_id).copied().unwrap_or_default();
                let icon_path = loader_icon_path(&version.loader);
                let name = version.id.clone();
                let subtitle = format!("{} {}", loader_title(&version.loader), version.mc_version);
                self.hoverable(
                    row_id,
                    HoverConfig::new().bg(
                        if active {
                            self.palette.brand_bg
                        } else {
                            0x00000000
                        },
                        self.palette.surface_hover,
                    ),
                    cx_ref,
                )
                .flex()
                .items_center()
                .gap(px(spacing::MD))
                .px(px(spacing::LG))
                .py(px(spacing::MD))
                .on_click(cx_ref.listener(move |this, _, _, cx| {
                    this.selected = Some(index);
                    this.refresh_detail_items();
                    this.instance_detail = true;
                    cx.notify();
                }))
                .child(
                    img(Path::new(icon_path))
                        .size(px(32.))
                        .rounded(px(3.))
                        .object_fit(ObjectFit::Contain),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(font::BASE))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba(self.palette.text_primary))
                                .child(name),
                        )
                        .child(
                            div()
                                .text_size(px(font::XS))
                                .text_color(rgba(self.palette.text_tertiary))
                                .child(subtitle),
                        ),
                )
                .child(if state.hovered {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(2.))
                        .child(row_action(IconName::Settings2, false))
                        .child(row_action(IconName::Trash, true))
                        .into_any_element()
                } else {
                    div().into_any_element()
                })
                .into_any_element()
            })
            .collect();

        div()
            .flex()
            .flex_1()
            .h_full()
            .child(self.instance_sidebar(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::LG))
                    .flex_1()
                    .min_h_0()
                    .bg(rgba(self.palette.surface_page))
                    .p(px(spacing::XL))
                    .child(
                        div()
                            .w(px(360.))
                            .child(crate::ui::controls::text_field(self, &self.instance_search)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .rounded(px(radius::LG))
                            .bg(rgba(self.palette.surface_card))
                            .border_1()
                            .border_color(rgba(self.palette.border_default))
                            .overflow_hidden()
                            .child(
                                div()
                                    .id("instance-all")
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::SM))
                                    .px(px(spacing::LG))
                                    .py(px(spacing::MD))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            cx.stop_propagation();
                                            if this.instance_expanded {
                                                this.close_instance_list(cx);
                                            } else {
                                                this.instance_closing = false;
                                                this.instance_expanded = true;
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(font::MD))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgba(self.palette.text_primary))
                                            .child(
                                                t!("settings.version.select.allVersions")
                                                    .to_string(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(font::SM))
                                            .text_color(rgba(self.palette.text_tertiary))
                                            .child(count.to_string()),
                                    )
                                    .child(div().flex_1())
                                    .child(
                                        Icon::new(IconName::ChevronDown)
                                            .size(px(14.))
                                            .with_animation(
                                                SharedString::from(format!(
                                                    "instance-chevron-{expanded}"
                                                )),
                                                Animation::new(motion::FAST)
                                                    .with_easing(motion::ease),
                                                move |icon, delta| {
                                                    let angle = if expanded {
                                                        std::f32::consts::PI * delta
                                                    } else {
                                                        std::f32::consts::PI * (1.0 - delta)
                                                    };
                                                    icon.rotate(radians(angle))
                                                },
                                            ),
                                    ),
                            )
                            .child(if expanded || closing {
                                div()
                                    .flex()
                                    .flex_col()
                                    .children(rows)
                                    .with_animation(
                                        SharedString::from(if expanded {
                                            "instance-rows"
                                        } else {
                                            "instance-rows-out"
                                        }),
                                        Animation::new(motion::FAST).with_easing(motion::ease),
                                        move |el, delta| {
                                            if expanded {
                                                el.opacity(delta)
                                            } else {
                                                el.opacity(1.0 - delta)
                                            }
                                        },
                                    )
                                    .into_any_element()
                            } else {
                                div().into_any_element()
                            }),
                    )
                    .child(if count == 0 && !query.is_empty() {
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(
                                t!(
                                    "settings.version.select.noMatch",
                                    query = self.instance_search.read(cx).value().to_string()
                                )
                                .to_string(),
                            )
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    }),
            )
            .with_animation(
                SharedString::from("instance-list"),
                Animation::new(motion::NORMAL).with_easing(motion::ease),
                move |el, delta| el.opacity(delta).ml(px(list_direction * (1.0 - delta))),
            )
            .into_any_element()
    }
    fn dir_menu(&self, cx: &mut Context<Self>) -> AnyElement {
        let menu_open = self.dir_menu_open;
        let item = |label: String| {
            let id = SharedString::from(format!("dir-menu-{label}"));
            div()
                .id(id)
                .px(px(spacing::SM))
                .py(px(6.))
                .rounded(px(radius::SM))
                .text_size(px(font::SM))
                .text_color(rgba(self.palette.text_primary))
                .cursor_pointer()
                .hover(|style| {
                    style
                        .bg(rgba(self.palette.brand_bg))
                        .text_color(rgba(self.palette.brand))
                })
                .child(label)
        };
        div()
            .absolute()
            .top_full()
            .right_0()
            .mt(px(4.))
            .w(px(170.))
            .p(px(spacing::XS))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(radius::MD))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(2.))
            .with_animation(
                SharedString::from(if menu_open {
                    "dir-menu"
                } else {
                    "dir-menu-out"
                }),
                Animation::new(motion::FAST).with_easing(motion::ease),
                move |el, delta| {
                    if menu_open {
                        el.opacity(delta)
                    } else {
                        el.opacity(1.0 - delta)
                    }
                },
            )
            .child(
                item(t!("settings.version.select.rename").to_string()).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.rename_target = Some(this.game_dir.display().to_string());
                        this.rename_open = true;
                        this.rename_error = None;
                        this.close_dir_menu(cx);
                        let name = this.game_dir_name.clone();
                        this.rename_state.update(cx, |state, cx| {
                            state.set_value(name, window, cx);
                        });
                        cx.notify();
                    },
                )),
            )
            .child(
                item(t!("settings.version.select.open").to_string()).on_click(cx.listener(
                    |this, _, _, cx| {
                        cx.open_with_system(&this.game_dir);
                        this.close_dir_menu(cx);
                        cx.notify();
                    },
                )),
            )
            .child(
                item(t!("settings.version.select.delete").to_string()).on_click(cx.listener(
                    |this, _, _, cx| {
                        let path = this.game_dir.display().to_string();
                        this.settings.remove_dir(&path);
                        this.settings.save();
                        if let Some(next) = this.settings.game_dirs.first().cloned() {
                            this.set_game_dir(std::path::PathBuf::from(next.path));
                        } else {
                            this.versions.clear();
                            this.selected = None;
                            this.refresh_detail_items();
                        }
                        this.close_dir_menu(cx);
                        cx.notify();
                    },
                )),
            )
            .child(
                item(t!("settings.version.select.refresh").to_string()).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.versions = crate::core::versions::scan_versions(&this.game_dir);
                        this.selected = (!this.versions.is_empty()).then_some(0);
                        this.refresh_detail_items();
                        this.close_dir_menu(cx);
                        cx.notify();
                    },
                )),
            )
            .child(
                item(t!("settings.version.select.importModpack").to_string()).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.push_sys_log("整合包安装尚未接入".into());
                        this.last_action = t!("settings.version.select.importModpack").to_string();
                        this.close_dir_menu(cx);
                        cx.notify();
                    }),
                ),
            )
            .into_any_element()
    }

    fn instance_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let dir_name = if self.game_dir_name.is_empty() {
            self.game_dir.display().to_string()
        } else {
            self.game_dir_name.clone()
        };
        let dir_path = self.game_dir.display().to_string();
        let dir_state = self
            .hover_states
            .get(&SharedString::from("dir-current"))
            .copied()
            .unwrap_or_default();
        div()
            .w(px(240.))
            .min_w(px(220.))
            .h_full()
            .flex()
            .flex_col()
            .bg(rgba(self.palette.surface_card))
            .border_r_1()
            .border_color(rgba(self.palette.border_default))
            .p(px(spacing::LG))
            .child(group_label(
                t!("settings.version.select.gameList").to_string(),
                self.palette.text_tertiary,
            ))
            .child(
                self.hoverable(
                    "dir-current",
                    HoverConfig::new()
                        .bg(self.palette.brand_bg, self.palette.brand_bg)
                        .radius(radius::MD),
                    cx,
                )
                .flex()
                .items_center()
                .gap(px(spacing::SM))
                .p(px(spacing::SM))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(font::BASE))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgba(self.palette.text_primary))
                                .child(dir_name),
                        )
                        .child(
                            div()
                                .text_size(px(font::XS))
                                .text_color(rgba(self.palette.text_tertiary))
                                .overflow_hidden()
                                .child(dir_path),
                        ),
                )
                .child(if dir_state.hovered || self.dir_menu_open {
                    div()
                        .id("dir-more")
                        .size(px(26.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::SM))
                        .cursor_pointer()
                        .text_color(rgba(self.palette.text_tertiary))
                        .hover(|style| {
                            style
                                .bg(rgba(self.palette.surface_hover))
                                .text_color(rgba(self.palette.text_primary))
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                if this.dir_menu_open {
                                    this.close_dir_menu(cx);
                                } else {
                                    this.dir_menu_closing = false;
                                    this.dir_menu_open = true;
                                    cx.notify();
                                }
                            }),
                        )
                        .child(Icon::new(IconName::Ellipsis).size(px(15.)))
                        .into_any_element()
                } else {
                    div().into_any_element()
                })
                .child(deferred(if self.dir_menu_open || self.dir_menu_closing {
                    self.dir_menu(cx)
                } else {
                    div().into_any_element()
                })),
            )
            .child(group_label(
                t!("settings.version.select.addOrImport").to_string(),
                self.palette.text_tertiary,
            ))
            .child(
                self.hoverable(
                    "dir-add",
                    HoverConfig::new()
                        .bg(0x00000000, self.palette.surface_hover)
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_center()
                .gap(px(spacing::SM))
                .p(px(spacing::SM))
                .text_size(px(font::BASE))
                .text_color(rgba(self.palette.text_secondary))
                .on_click(cx.listener(|_this, _, _, cx| {
                    let rx = cx.prompt_for_paths(PathPromptOptions {
                        files: false,
                        directories: true,
                        multiple: false,
                        prompt: None,
                    });
                    cx.spawn(async move |this, cx| {
                        if let Ok(Ok(Some(paths))) = rx.await
                            && let Some(path) = paths.first()
                        {
                            let path = path.clone();
                            this.update(cx, |this, cx| {
                                this.set_game_dir(path);
                                cx.notify();
                            })
                            .ok();
                        }
                    })
                    .detach();
                }))
                .child(Icon::new(IconName::FolderPlus).size(px(14.)))
                .child(t!("settings.version.select.addExistingDir").to_string()),
            )
            .into_any_element()
    }
}

fn group_label(text: String, color: u32) -> AnyElement {
    div()
        .px(px(spacing::SM))
        .py(px(spacing::SM))
        .text_size(px(font::XS))
        .text_color(rgba(color))
        .child(text)
        .into_any_element()
}

fn row_action(icon: IconName, danger: bool) -> AnyElement {
    let color = if danger {
        rgba(0xE5484DFF)
    } else {
        rgba(0x6B7280FF)
    };
    div()
        .size(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .cursor_pointer()
        .text_color(color)
        .hover(move |style| {
            if danger {
                style.bg(rgba(0xE5484D1F)).text_color(rgba(0xE5484DFF))
            } else {
                style.bg(rgba(0x05966914)).text_color(rgba(0x059669FF))
            }
        })
        .child(Icon::new(icon).size(px(15.)))
        .into_any_element()
}
