use std::path::Path;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::core::utils::format::fmt_size;
use crate::core::versions::loader_title;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::{font, lerp_color, motion, radius, spacing};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DetailTab {
    Worlds,
    Mods,
    Resourcepacks,
    Datapacks,
    Shaderpacks,
}

impl DetailTab {
    fn all() -> [DetailTab; 5] {
        [
            DetailTab::Worlds,
            DetailTab::Mods,
            DetailTab::Resourcepacks,
            DetailTab::Datapacks,
            DetailTab::Shaderpacks,
        ]
    }

    fn icon(self) -> IconName {
        match self {
            DetailTab::Worlds => IconName::Map,
            DetailTab::Mods => IconName::Puzzle,
            DetailTab::Resourcepacks => IconName::Palette,
            DetailTab::Datapacks => IconName::Database,
            DetailTab::Shaderpacks => IconName::Sun,
        }
    }

    pub(crate) fn dir_name(self) -> &'static str {
        match self {
            DetailTab::Worlds => "saves",
            DetailTab::Mods => "mods",
            DetailTab::Resourcepacks => "resourcepacks",
            DetailTab::Datapacks => "datapacks",
            DetailTab::Shaderpacks => "shaderpacks",
        }
    }

    fn empty(self) -> String {
        match self {
            DetailTab::Worlds => t!("launch.version.emptyWorlds").to_string(),
            DetailTab::Mods => t!("launch.version.emptyMods").to_string(),
            DetailTab::Resourcepacks => t!("launch.version.emptyResourcepacks").to_string(),
            DetailTab::Datapacks => t!("launch.version.emptyDatapacks").to_string(),
            DetailTab::Shaderpacks => t!("launch.version.emptyShaderpacks").to_string(),
        }
    }
}

pub(crate) fn loader_icon_path(loader: &str) -> &'static str {
    match loader {
        "fabric" => "assets/loader/fabric.png",
        "forge" => "assets/loader/forge.png",
        "neoforge" => "assets/loader/neoforge.png",
        "optifine" => "assets/loader/optifine.png",
        "quilt" => "assets/loader/quilt.png",
        _ => "assets/loader/vanilla.png",
    }
}

impl Shell {
    pub(crate) fn version_detail_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(version) = self.selected.and_then(|index| self.versions.get(index)) else {
            return div()
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .bg(rgba(self.palette.surface_card))
                .border_1()
                .border_color(rgba(self.palette.border_default))
                .rounded(px(radius::XL))
                .text_size(px(font::BASE))
                .text_color(rgba(self.palette.text_tertiary))
                .child(t!("launch.noSelection").to_string())
                .into_any_element();
        };

        let tab = self.detail_tab;
        let subtitle = format!(
            "{} {}",
            loader_title(&version.loader),
            version.loader_version
        );
        let online = self.online_panel(cx);
        let cx_ref = &*cx;

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(radius::XL))
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(spacing::LG))
                    .py(px(spacing::MD))
                    .border_b_1()
                    .border_color(rgba(self.palette.border_default))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::MD))
                            .child(
                                img(Path::new(loader_icon_path(&version.loader)))
                                    .size(px(40.))
                                    .object_fit(ObjectFit::Contain),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(px(font::LG))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgba(self.palette.text_primary))
                                            .child(version.id.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(font::BASE))
                                            .text_color(rgba(self.palette.text_tertiary))
                                            .child(subtitle),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(spacing::XS))
                            .child(self.detail_icon_button(
                                "detail-setup",
                                IconName::Settings2,
                                cx_ref,
                            ))
                            .child(self.detail_icon_button(
                                "detail-icon",
                                IconName::ImagePlus,
                                cx_ref,
                            ))
                            .child(self.detail_icon_button(
                                "detail-rename",
                                IconName::Pencil,
                                cx_ref,
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .w(px(44.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .py(px(spacing::SM))
                            .gap(px(6.))
                            .border_r_1()
                            .border_color(rgba(self.palette.border_default))
                            .bg(rgba(self.palette.surface_page))
                            .children(DetailTab::all().map(|item| {
                                let active = item == tab;
                                let id = SharedString::from(format!("detail-tab-{}", item as u8));
                                let state = self.hover_states.get(&id).copied().unwrap_or_default();
                                let base = if active {
                                    self.palette.brand
                                } else {
                                    self.palette.text_tertiary
                                };
                                let hover = self.palette.text_primary;
                                let key = state.key;
                                let hovered = state.hovered;
                                let icon = Icon::new(item.icon())
                                    .size(px(16.))
                                    .cursor_pointer()
                                    .with_animation(
                                        SharedString::from(format!("tab-fg-{key}")),
                                        Animation::new(motion::FAST).with_easing(motion::ease),
                                        move |icon, delta| {
                                            let color = if key == 0 {
                                                base
                                            } else {
                                                lerp_color(
                                                    base,
                                                    hover,
                                                    if hovered { delta } else { 1.0 - delta },
                                                )
                                            };
                                            icon.text_color(rgba(color))
                                        },
                                    );
                                self.hoverable(
                                    id,
                                    HoverConfig::new()
                                        .bg(0x00000000, self.palette.brand_bg)
                                        .radius(radius::MD),
                                    cx_ref,
                                )
                                .size(px(30.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .right_0()
                                        .bottom_0()
                                        .rounded(px(radius::MD))
                                        .cursor_pointer()
                                        .bg(rgba(self.palette.brand_bg))
                                        .with_animation(
                                            SharedString::from(format!(
                                                "tab-active-{}-{active}",
                                                item as u8
                                            )),
                                            Animation::new(motion::NORMAL)
                                                .with_easing(motion::ease),
                                            move |el, delta| {
                                                el.opacity(if active { delta } else { 0.0 })
                                            },
                                        ),
                                )
                                .on_click(cx_ref.listener(move |this, _, _, cx| {
                                    this.detail_tab = item;
                                    this.refresh_detail_items();
                                    cx.notify();
                                }))
                                .child(icon)
                            }))
                            .child(div().flex_1())
                            .child(
                                self.hoverable(
                                    "detail-open-folder",
                                    HoverConfig::new()
                                        .border(self.palette.border_default, self.palette.brand)
                                        .radius(radius::MD),
                                    cx_ref,
                                )
                                .size(px(30.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_color(rgba(self.palette.text_secondary))
                                .child(Icon::new(IconName::FolderOpen).size(px(15.))),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .child(if self.detail_items.is_empty() {
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(spacing::MD))
                                    .child(
                                        Icon::new(tab.icon())
                                            .size(px(48.))
                                            .text_color(rgba(self.palette.text_tertiary)),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(font::BASE))
                                            .text_color(rgba(self.palette.text_tertiary))
                                            .child(tab.empty()),
                                    )
                                    .into_any_element()
                            } else {
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .overflow_hidden()
                                    .children(self.detail_items.iter().take(50).map(|item| {
                                        let item_name = item.name.clone();
                                        let kind = tab.dir_name().to_string();
                                        let row_id =
                                            SharedString::from(format!("res-{kind}-{}", item.name));
                                        let state = self
                                            .hover_states
                                            .get(&row_id)
                                            .copied()
                                            .unwrap_or_default();
                                        let enabled = item.enabled;
                                        let is_dir = item.is_dir;
                                        let size = item.size;
                                        let toggle_kind = kind.clone();
                                        let toggle_name = item_name.clone();
                                        let delete_kind = kind.clone();
                                        let delete_name = item_name.clone();
                                        let name_color = if enabled {
                                            self.palette.text_primary
                                        } else {
                                            self.palette.text_tertiary
                                        };
                                        self.hoverable(
                                            row_id,
                                            HoverConfig::new()
                                                .bg(0x00000000, self.palette.surface_hover),
                                            cx_ref,
                                        )
                                        .flex()
                                        .items_center()
                                        .gap(px(spacing::SM))
                                        .px(px(spacing::MD))
                                        .py(px(spacing::SM))
                                        .child(
                                            Icon::new(if is_dir {
                                                IconName::Folder
                                            } else {
                                                IconName::File
                                            })
                                            .size(px(15.))
                                            .text_color(rgba(self.palette.text_tertiary)),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_size(px(font::SM))
                                                .text_color(rgba(name_color))
                                                .child(item_name.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(font::XS))
                                                .text_color(rgba(self.palette.text_tertiary))
                                                .child(fmt_size(size)),
                                        )
                                        .child(
                                            if state.hovered {
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(2.))
                                                    .child(
                                                        div()
                                                            .id(SharedString::from(format!(
                                                                "res-toggle-{kind}-{item_name}"
                                                            )))
                                                            .size(px(22.))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded(px(radius::SM))
                                                            .cursor_pointer()
                                                            .text_color(rgba(
                                                                self.palette.text_secondary,
                                                            ))
                                                            .hover(|style| {
                                                                style
                                                                    .bg(rgba(
                                                                        self.palette.surface_hover,
                                                                    ))
                                                                    .text_color(rgba(
                                                                        self.palette.brand,
                                                                    ))
                                                            })
                                                            .on_click(cx_ref.listener(
                                                                move |this, _, _, cx| {
                                                                    this.toggle_resource(
                                                                        &toggle_kind,
                                                                        &toggle_name,
                                                                    );
                                                                    cx.notify();
                                                                },
                                                            ))
                                                            .child(
                                                                Icon::new(if enabled {
                                                                    IconName::EyeOff
                                                                } else {
                                                                    IconName::Eye
                                                                })
                                                                .size(px(14.)),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .id(SharedString::from(format!(
                                                                "res-delete-{kind}-{item_name}"
                                                            )))
                                                            .size(px(22.))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded(px(radius::SM))
                                                            .cursor_pointer()
                                                            .text_color(rgba(
                                                                self.palette.text_secondary,
                                                            ))
                                                            .hover(|style| {
                                                                style
                                                                    .bg(rgba(0xE5484D1F))
                                                                    .text_color(rgba(0xE5484DFF))
                                                            })
                                                            .on_click(cx_ref.listener(
                                                                move |this, _, _, cx| {
                                                                    this.pending_delete = Some((
                                                                        delete_kind.clone(),
                                                                        delete_name.clone(),
                                                                    ));
                                                                    cx.notify();
                                                                },
                                                            ))
                                                            .child(
                                                                Icon::new(IconName::Trash)
                                                                    .size(px(14.)),
                                                            ),
                                                    )
                                                    .into_any_element()
                                            } else {
                                                div().into_any_element()
                                            },
                                        )
                                    }))
                                    .child(if self.detail_items.len() > 50 {
                                        div()
                                            .px(px(spacing::MD))
                                            .py(px(spacing::SM))
                                            .text_size(px(font::XS))
                                            .text_color(rgba(self.palette.text_tertiary))
                                            .child(format!("+{}", self.detail_items.len() - 50))
                                            .into_any_element()
                                    } else {
                                        div().into_any_element()
                                    })
                                    .into_any_element()
                            })
                            .with_animation(
                                SharedString::from(format!("detail-{}", tab as u8)),
                                Animation::new(motion::NORMAL).with_easing(motion::ease),
                                |el, delta| el.opacity(delta),
                            ),
                    ),
            )
            .child(online)
            .child(
                div()
                    .flex()
                    .gap(px(spacing::SM))
                    .p(px(spacing::MD))
                    .border_t_1()
                    .border_color(rgba(self.palette.border_default))
                    .child(self.detail_foot_button(
                        "detail-folder",
                        IconName::FolderOpen,
                        t!("launch.action.gameFolder").to_string(),
                        cx_ref,
                    ))
                    .child(self.detail_foot_button(
                        "detail-repair",
                        IconName::Wrench,
                        t!("launch.action.repair").to_string(),
                        cx_ref,
                    )),
            )
            .into_any_element()
    }

    fn online_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let expanded = self.online_expanded;
        let closing = self.online_closing;
        let trigger = self
            .hoverable(
                "online-header",
                HoverConfig::new()
                    .bg(self.palette.surface_card, self.palette.surface_hover)
                    .radius(0.0),
                cx,
            )
            .flex()
            .items_center()
            .gap(px(spacing::SM))
            .h(px(38.))
            .px(px(spacing::MD))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| {
                if this.online_expanded {
                    this.start_online_close(cx);
                } else {
                    this.online_expanded = true;
                    cx.notify();
                }
            }))
            .child(
                Icon::new(IconName::Users)
                    .size(px(15.))
                    .text_color(rgba(self.palette.text_secondary)),
            )
            .child(
                div()
                    .text_size(px(font::SM))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(self.palette.text_secondary))
                    .child(t!("tools.online.title").to_string()),
            )
            .child(
                div()
                    .flex_1()
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("tools.online.statusIdle").to_string()),
            )
            .child(
                div()
                    .size(px(7.))
                    .rounded_full()
                    .bg(rgba(self.palette.text_tertiary)),
            )
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(14.))
                    .text_color(rgba(self.palette.text_tertiary))
                    .with_animation(
                        SharedString::from(format!("online-chevron-{expanded}")),
                        Animation::new(motion::FAST).with_easing(motion::ease),
                        move |icon, delta| {
                            let angle = if expanded {
                                std::f32::consts::PI * delta
                            } else {
                                std::f32::consts::PI * (1.0 - delta)
                            };
                            icon.rotate(radians(angle))
                        },
                    ),
            );
        let popover =
            if expanded {
                let primary =
                    |id: &'static str, icon: IconName, label: String, cx: &mut Context<Self>| {
                        simple_button(self, SharedString::from(id), icon, label, true, cx)
                    };
                let secondary =
                    |id: &'static str, icon: IconName, label: String, cx: &mut Context<Self>| {
                        simple_button(self, SharedString::from(id), icon, label, false, cx)
                    };
                deferred(
                    div()
                        .id("online-pop")
                        .absolute()
                        .bottom_full()
                        .left(px(8.))
                        .right(px(8.))
                        .mb(px(8.))
                        .max_h(px(430.))
                        .overflow_y_scroll()
                        .px(px(14.))
                        .py(px(12.))
                        .bg(rgba(self.palette.surface_card))
                        .border_1()
                        .border_color(rgba(self.palette.border_default))
                        .rounded(px(radius::LG))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .with_animation(
                            SharedString::from(if closing {
                                "online-pop-out"
                            } else {
                                "online-pop"
                            }),
                            Animation::new(motion::NORMAL).with_easing(motion::ease),
                            move |el, delta| {
                                if closing {
                                    el.opacity(1.0 - delta).mt(px(4.0 * delta))
                                } else {
                                    el.opacity(delta).mt(px(4.0 * (1.0 - delta)))
                                }
                            },
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .pb(px(8.))
                                .border_b_1()
                                .border_color(rgba(self.palette.border_default))
                                .text_size(px(font::SM))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba(self.palette.text_primary))
                                .child(t!("tools.online.title").to_string())
                                .child(
                                    div()
                                        .id("online-close")
                                        .size(px(24.))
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
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.start_online_close(cx);
                                        }))
                                        .child(Icon::new(IconName::X).size(px(14.))),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_end()
                                .gap(px(spacing::SM))
                                .py(px(spacing::SM))
                                .child(
                                    div()
                                        .size(px(8.))
                                        .rounded_full()
                                        .bg(rgba(self.palette.text_tertiary)),
                                )
                                .child(
                                    div()
                                        .text_size(px(font::SM))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgba(self.palette.text_secondary))
                                        .child(t!("tools.online.statusIdle").to_string()),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgba(self.palette.text_tertiary))
                                .text_align(TextAlign::Right)
                                .mb(px(6.))
                                .child(t!("tools.online.protocol").to_string()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .py(px(spacing::MD))
                                .border_t_1()
                                .border_color(rgba(self.palette.border_default))
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba(self.palette.text_primary))
                                        .mb(px(4.))
                                        .child(t!("tools.online.hostSection").to_string()),
                                )
                                .child(
                                    div()
                                        .text_size(px(font::XS))
                                        .text_color(rgba(self.palette.text_tertiary))
                                        .mb(px(spacing::SM))
                                        .child(t!("tools.online.hostDesc1").to_string()),
                                )
                                .child(
                                    div()
                                        .text_size(px(font::XS))
                                        .text_color(rgba(self.palette.text_tertiary))
                                        .mb(px(spacing::SM))
                                        .child(t!("tools.online.hostDesc2").to_string()),
                                )
                                .child(div().flex().justify_end().pt(px(spacing::SM)).child(
                                    primary(
                                        "online-start-host",
                                        IconName::Link,
                                        t!("tools.online.startHost").to_string(),
                                        cx,
                                    ),
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .py(px(spacing::MD))
                                .border_t_1()
                                .border_color(rgba(self.palette.border_default))
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba(self.palette.text_primary))
                                        .mb(px(4.))
                                        .child(t!("tools.online.joinSection").to_string()),
                                )
                                .child(
                                    div()
                                        .text_size(px(font::XS))
                                        .text_color(rgba(self.palette.text_tertiary))
                                        .mb(px(spacing::SM))
                                        .child(t!("tools.online.joinDesc").to_string()),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(10.))
                                        .py(px(5.))
                                        .child(
                                            div()
                                                .w(px(64.))
                                                .text_size(px(12.5))
                                                .text_color(rgba(self.palette.text_secondary))
                                                .child(t!("tools.online.roomCode").to_string()),
                                        )
                                        .child(div().flex_1().child(
                                            crate::ui::controls::text_field(
                                                self,
                                                &self.online_room_input,
                                            ),
                                        )),
                                )
                                .child(div().flex().justify_end().pt(px(spacing::SM)).child(
                                    secondary(
                                        "online-join",
                                        IconName::Link,
                                        t!("tools.online.join").to_string(),
                                        cx,
                                    ),
                                )),
                        ),
                )
                .into_any_element()
            } else {
                div().into_any_element()
            };
        div()
            .relative()
            .flex_shrink_0()
            .border_t_1()
            .border_color(rgba(self.palette.border_default))
            .child(trigger)
            .child(popover)
            .into_any_element()
    }

    fn detail_icon_button(
        &self,
        id: &'static str,
        icon: IconName,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        self.hoverable(
            id,
            HoverConfig::new()
                .bg(0x00000000, self.palette.brand_bg)
                .radius(radius::SM),
            cx,
        )
        .size(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_color(rgba(self.palette.text_tertiary))
        .child(Icon::new(icon).size(px(15.)))
    }

    fn detail_foot_button(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        self.hoverable(
            id,
            HoverConfig::new()
                .border(self.palette.border_default, self.palette.brand)
                .radius(radius::MD),
            cx,
        )
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(spacing::XS))
        .py(px(spacing::SM))
        .cursor_pointer()
        .text_size(px(font::SM))
        .text_color(rgba(self.palette.text_secondary))
        .hover(|style| style.text_color(rgba(self.palette.brand)))
        .child(Icon::new(icon).size(px(14.)))
        .child(label)
    }

    pub(crate) fn launch_area(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.and_then(|index| self.versions.get(index));
        let (label, subtitle) = match selected {
            Some(version) => (t!("launch.action.launch").to_string(), version.id.clone()),
            None => (
                t!("launch.action.downloadGame").to_string(),
                t!("launch.status.noVersion").to_string(),
            ),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .id("launch-game")
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(2.))
                    .p(px(16.))
                    .rounded(px(10.))
                    .bg(linear_gradient(
                        135.0,
                        LinearColorStop {
                            color: rgba(self.palette.brand).into(),
                            percentage: 0.0,
                        },
                        LinearColorStop {
                            color: rgba(self.palette.brand_light).into(),
                            percentage: 1.0,
                        },
                    ))
                    .text_color(rgba(0xFFFFFFFF))
                    .shadow_lg()
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.96))
                    .on_click(cx.listener(|this, _, _, cx| {
                        let name = this
                            .selected
                            .and_then(|index| this.versions.get(index))
                            .map(|version| version.id.clone())
                            .unwrap_or_default();
                        this.last_action = t!("launch.launchPlaceholder", name = name).to_string();
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(label),
                            )
                            .child(div().text_size(px(12.)).opacity(0.8).child(subtitle)),
                    ),
            )
            .child(
                self.hoverable(
                    "manage-instances",
                    HoverConfig::new()
                        .bg(self.palette.surface_card, self.palette.surface_card)
                        .border(self.palette.border_default, self.palette.brand)
                        .radius(radius::LG),
                    cx,
                )
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .py(px(8.))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(self.palette.border_strong))
                .bg(rgba(self.palette.surface_card))
                .text_size(px(font::SM))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba(self.palette.text_secondary))
                .cursor_pointer()
                .hover(|style| {
                    style
                        .border_color(rgba(self.palette.brand))
                        .text_color(rgba(self.palette.brand))
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.active = crate::app::Nav::InstanceManage;
                    cx.notify();
                }))
                .child(Icon::new(IconName::LayoutGrid).size(px(15.)))
                .child(t!("launch.action.selectVersion").to_string()),
            )
    }
}

fn simple_button(
    shell: &Shell,
    id: SharedString,
    icon: IconName,
    label: String,
    primary: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let palette = shell.palette;
    let log_text = label.clone();
    shell
        .hoverable(
            id,
            HoverConfig::new()
                .bg(
                    if primary { palette.brand } else { 0x00000000 },
                    if primary {
                        palette.brand_dark
                    } else {
                        palette.brand_bg
                    },
                )
                .border(
                    if primary {
                        palette.brand
                    } else {
                        palette.border_default
                    },
                    palette.brand,
                )
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(32.))
        .px(px(14.))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(if primary {
            rgba(palette.brand)
        } else {
            rgba(palette.border_default)
        })
        .bg(if primary {
            rgba(palette.brand)
        } else {
            rgba(0x00000000)
        })
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if primary {
            rgba(0xFFFFFFFF)
        } else {
            rgba(palette.text_secondary)
        })
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.push_sys_log(format!("{log_text}（迁移中）"));
            cx.notify();
        }))
        .child(Icon::new(icon).size(px(14.)))
        .child(label)
        .into_any_element()
}
