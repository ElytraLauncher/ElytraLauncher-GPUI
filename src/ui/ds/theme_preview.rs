//! 主题预览：主题卡与设置页预览；颜色来自传入的 Palette。

use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::ui::ds::hover::HoverRoot;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::surface::selectable_card;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;
use rust_i18n::t;

pub(crate) struct ThemeTileSpec {
    pub id: SharedString,
    pub label: String,
    pub desc: String,
    pub colors: (u32, u32),
    pub active: bool,
    pub ops: Option<AnyElement>,
}

pub(crate) fn theme_tile(spec: ThemeTileSpec, cx: &App) -> HoverRoot {
    let ThemeTileSpec {
        id,
        label,
        desc,
        colors,
        active,
        ops,
    } = spec;
    let tile = selectable_card(id, active, cx)
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(spacing::N10))
        .aspect_ratio(1.0)
        .w_full()
        .px(px(spacing::N12))
        .py(px(spacing::N14))
        .rounded(px(radius::XL))
        .cursor_pointer()
        .child(
            div()
                .size(px(size::HERO_ICON))
                .flex_none()
                .rounded(px(radius::XL))
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(rgba(colors.0), 0.),
                    linear_color_stop(rgba(colors.1), 1.),
                )),
        )
        .child(
            Text::new(label)
                .tone(if active {
                    TextTone::Brand
                } else {
                    TextTone::Primary
                })
                .size(TextSize::Base)
                .weight(FontWeight::SEMIBOLD)
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis(),
        )
        .child(
            Text::new(desc)
                .tone(TextTone::Tertiary)
                .size(TextSize::Xs)
                .line_height(font::LH_TIGHT)
                .text_align(gpui_kit::TextAlign::Center),
        );
    match ops {
        Some(ops) => tile.child(ops),
        None => tile,
    }
}

pub(crate) fn theme_editor_preview(palette: Palette) -> AnyElement {
    let bar = |width: f32, height: f32, color: u32| {
        div()
            .w(relative(width))
            .h(px(height))
            .rounded(px(radius::XXS))
            .bg(rgba(color))
    };
    let nav_item = |icon: IconName, label: String, active: bool| {
        let fg = if active {
            palette.titlebar_fg
        } else {
            palette.titlebar_fg_dim
        };
        div()
            .h(px(spacing::N28))
            .px(px(spacing::N8))
            .flex()
            .items_center()
            .gap(px(spacing::N4))
            .rounded(px(radius::SM))
            .bg(rgba(if active {
                palette.titlebar_active
            } else {
                color::TRANSPARENT
            }))
            .child(Icon::new(icon).size(px(size::ICON_XS)).text_color(rgba(fg)))
            .child(
                div()
                    .text_size(px(font::XXS))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(fg))
                    .child(label),
            )
    };
    let window_button = |icon: IconName, close: bool| {
        div()
            .size(px(spacing::N24))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::SM))
            .bg(rgba(if close {
                palette.danger_bg
            } else {
                color::TRANSPARENT
            }))
            .child(
                Icon::new(icon)
                    .size(px(size::ICON_XS))
                    .text_color(rgba(palette.titlebar_fg_dim)),
            )
    };
    let auth_tab = |active: bool| {
        div()
            .flex_1()
            .h(px(spacing::N24))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(spacing::N4))
            .rounded(px(radius::XS))
            .bg(rgba(if active {
                palette.brand_bg
            } else {
                color::TRANSPARENT
            }))
            .border_1()
            .border_color(rgba(if active {
                palette.brand
            } else {
                color::TRANSPARENT
            }))
            .child(
                div()
                    .size(px(spacing::N8))
                    .rounded(px(radius::XXS))
                    .bg(rgba(if active {
                        palette.brand
                    } else {
                        palette.text_tertiary
                    })),
            )
            .child(bar(
                0.5,
                3.,
                if active {
                    palette.brand
                } else {
                    palette.text_tertiary
                },
            ))
    };
    let shortcut = |icon: IconName| {
        div()
            .flex_1()
            .h(px(spacing::N32))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(spacing::N6))
            .rounded(px(radius::SM))
            .bg(rgba(palette.surface_page))
            .border_1()
            .border_color(rgba(palette.border_default))
            .child(
                Icon::new(icon)
                    .size(px(size::ICON_XS))
                    .text_color(rgba(palette.text_secondary)),
            )
            .child(bar(0.45, 4., palette.text_secondary))
    };
    let rail_item = |active: bool| {
        div()
            .size(px(spacing::N28))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::SM))
            .bg(rgba(if active {
                palette.brand_bg
            } else {
                color::TRANSPARENT
            }))
            .child(
                div()
                    .size(px(spacing::N10))
                    .rounded(px(radius::XXS))
                    .bg(rgba(if active {
                        palette.brand
                    } else {
                        palette.text_tertiary
                    })),
            )
    };
    let version_row = |active: bool| {
        div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .p(px(spacing::N8))
            .rounded(px(radius::SM))
            .bg(rgba(if active {
                palette.brand_bg
            } else {
                palette.surface_hover
            }))
            .child(
                div()
                    .size(px(spacing::N24))
                    .flex_none()
                    .rounded(px(radius::XS))
                    .bg(rgba(if active {
                        palette.brand
                    } else {
                        palette.border_strong
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .child(bar(0.62, 5., palette.text_primary))
                    .child(bar(0.38, 4., palette.text_tertiary)),
            )
            .child(
                div()
                    .w(px(spacing::N28))
                    .h(px(spacing::N10))
                    .rounded(px(radius::FULL))
                    .bg(rgba(if active {
                        palette.brand
                    } else {
                        palette.surface_card
                    }))
                    .border_1()
                    .border_color(rgba(palette.border_default)),
            )
    };
    let rows: Vec<AnyElement> = (0..7)
        .map(|index| version_row(index == 0).into_any_element())
        .collect();
    div()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .flex()
        .flex_col()
        .rounded(px(radius::LG))
        .border_1()
        .border_color(rgba(palette.border_default))
        .overflow_hidden()
        .bg(rgba(palette.surface_page))
        .child(
            div()
                .h(px(size::TITLEBAR))
                .flex_none()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .px(px(spacing::N12))
                .rounded_tl(px(radius::LG))
                .rounded_tr(px(radius::LG))
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(rgba(palette.brand_dark), 0.),
                    linear_color_stop(rgba(palette.brand), 1.),
                ))
                .child(
                    div().flex().flex_1().min_w(px(0.)).items_center().child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N6))
                            .h(px(size::LOGO_H))
                            .px(px(spacing::N10))
                            .rounded(px(radius::SM))
                            .bg(rgba(palette.logo_bg))
                            .child(
                                Icon::new(IconName::Feather)
                                    .size(px(size::LOGO_ICON))
                                    .text_color(rgba(palette.logo_fg)),
                            )
                            .child(
                                div()
                                    .text_size(px(font::XXL))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgba(palette.logo_fg))
                                    .child("Elytra"),
                            ),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(spacing::N4))
                        .child(nav_item(IconName::Play, t!("nav.launch").to_string(), true))
                        .child(nav_item(
                            IconName::Download,
                            t!("nav.download").to_string(),
                            false,
                        ))
                        .child(nav_item(
                            IconName::ListChecks,
                            t!("nav.downloadDetail").to_string(),
                            false,
                        ))
                        .child(nav_item(
                            IconName::Settings,
                            t!("nav.settings").to_string(),
                            false,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w(px(0.))
                        .items_center()
                        .justify_end()
                        .gap(px(spacing::N2))
                        .child(window_button(IconName::Minus, false))
                        .child(window_button(IconName::Square, false))
                        .child(window_button(IconName::X, true)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .child(
                    div()
                        .w(relative(size::LAUNCH_SIDEBAR_RATIO))
                        .min_w(px(size::LAUNCH_SIDEBAR_MIN_W))
                        .max_w(px(size::LAUNCH_SIDEBAR_MAX_W))
                        .flex_none()
                        .h_full()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N16))
                        .p(px(spacing::N20))
                        .bg(rgba(palette.surface_card))
                        .border_r_1()
                        .border_color(rgba(palette.border_default))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(spacing::N4))
                                .child(auth_tab(true))
                                .child(auth_tab(false))
                                .child(auth_tab(false)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_h(px(0.))
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(spacing::N12))
                                .child(div().size(px(size::AVATAR)).flex_none().rounded_full().bg(
                                    linear_gradient(
                                        135.,
                                        linear_color_stop(rgba(palette.brand), 0.),
                                        linear_color_stop(rgba(palette.brand_light), 1.),
                                    ),
                                ))
                                .child(bar(0.46, 7., palette.text_primary))
                                .child(
                                    div()
                                        .w(relative(0.78))
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap(px(spacing::N6))
                                        .child(bar(0.9, 4., palette.text_secondary))
                                        .child(bar(0.56, 4., palette.text_tertiary)),
                                )
                                .child(
                                    div()
                                        .h(px(spacing::N28))
                                        .px(px(spacing::N14))
                                        .flex()
                                        .items_center()
                                        .rounded(px(radius::SM))
                                        .bg(rgba(palette.brand))
                                        .child(bar(0.5, 4., palette.text_inverse)),
                                ),
                        )
                        .child(
                            div()
                                .flex_none()
                                .p(px(spacing::N12))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(spacing::N4))
                                .rounded(px(radius::LG))
                                .bg(linear_gradient(
                                    135.,
                                    linear_color_stop(rgba(palette.brand), 0.),
                                    linear_color_stop(rgba(palette.brand_light), 1.),
                                ))
                                .child(bar(0.36, 7., palette.text_inverse))
                                .child(bar(0.56, 4., palette.text_inverse)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .gap(px(spacing::N8))
                                .child(shortcut(IconName::LayoutGrid))
                                .child(shortcut(IconName::Wrench)),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .p(px(spacing::N16))
                        .bg(rgba(palette.surface_page))
                        .child(
                            div()
                                .flex_1()
                                .min_h(px(0.))
                                .flex()
                                .flex_col()
                                .rounded(px(radius::MD))
                                .bg(rgba(palette.surface_card))
                                .border_1()
                                .border_color(rgba(palette.border_default))
                                .overflow_hidden()
                                .child(
                                    div()
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .gap(px(spacing::N10))
                                        .p(px(spacing::N12))
                                        .border_b_1()
                                        .border_color(rgba(palette.border_default))
                                        .child(
                                            div()
                                                .size(px(size::CARD_ICON))
                                                .flex_none()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded(px(radius::SM))
                                                .bg(rgba(palette.brand_bg))
                                                .child(
                                                    div()
                                                        .size(px(spacing::N20))
                                                        .rounded(px(radius::XS))
                                                        .bg(rgba(palette.brand)),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w(px(0.))
                                                .flex()
                                                .flex_col()
                                                .gap(px(spacing::N5))
                                                .child(bar(0.48, 7., palette.text_primary))
                                                .child(bar(0.72, 4., palette.text_tertiary)),
                                        )
                                        .child(div().flex().gap(px(spacing::N4)).children(
                                            (0..3).map(|_| {
                                                div()
                                                    .size(px(spacing::N24))
                                                    .rounded(px(radius::XS))
                                                    .bg(rgba(palette.surface_page))
                                                    .border_1()
                                                    .border_color(rgba(palette.border_default))
                                                    .into_any_element()
                                            }),
                                        )),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_h(px(0.))
                                        .flex()
                                        .child(
                                            div()
                                                .w(px(size::DETAIL_RAIL_W))
                                                .flex_none()
                                                .flex()
                                                .flex_col()
                                                .items_center()
                                                .gap(px(spacing::N6))
                                                .py(px(spacing::N8))
                                                .bg(rgba(palette.surface_page))
                                                .border_r_1()
                                                .border_color(rgba(palette.border_default))
                                                .child(rail_item(true))
                                                .child(rail_item(false))
                                                .child(rail_item(false))
                                                .child(rail_item(false))
                                                .child(div().flex_1())
                                                .child(rail_item(false)),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w(px(0.))
                                                .min_h(px(0.))
                                                .flex()
                                                .flex_col()
                                                .gap(px(spacing::N6))
                                                .p(px(spacing::N12))
                                                .child(
                                                    div()
                                                        .flex_none()
                                                        .flex()
                                                        .items_center()
                                                        .gap(px(spacing::N6))
                                                        .h(px(spacing::N28))
                                                        .px(px(spacing::N10))
                                                        .rounded(px(radius::SM))
                                                        .bg(rgba(palette.surface_page))
                                                        .border_1()
                                                        .border_color(rgba(palette.border_default))
                                                        .child(
                                                            div()
                                                                .size(px(spacing::N10))
                                                                .rounded(px(radius::XXS))
                                                                .bg(rgba(palette.text_tertiary)),
                                                        )
                                                        .child(bar(
                                                            0.35,
                                                            4.,
                                                            palette.text_tertiary,
                                                        )),
                                                )
                                                .children(rows)
                                                .child(div().flex_1())
                                                .child(
                                                    div()
                                                        .flex_none()
                                                        .flex()
                                                        .items_center()
                                                        .gap(px(spacing::N6))
                                                        .child(
                                                            div()
                                                                .size(px(spacing::N6))
                                                                .rounded_full()
                                                                .bg(rgba(palette.success)),
                                                        )
                                                        .child(bar(0.4, 4., palette.text_tertiary))
                                                        .child(div().flex_1())
                                                        .child(
                                                            div()
                                                                .w(px(spacing::N32))
                                                                .h(px(spacing::N12))
                                                                .rounded(px(radius::FULL))
                                                                .bg(rgba(palette.brand)),
                                                        ),
                                                ),
                                        ),
                                ),
                        ),
                ),
        )
        .into_any_element()
}
