//! 选择标记：复选、单选和实心小方块的纯视觉标记。

use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::ui::ds::icon::Icon;
use crate::ui::theme::{ElytraTheme, radius};

const MARKER_DOT: f32 = 6.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkerStyle {
    Check,
    Radio,
    Filled,
}

pub(crate) fn marker(checked: bool, size: f32, style: MarkerStyle, cx: &App) -> AnyElement {
    let palette = ElytraTheme::global(cx).palette;
    match style {
        MarkerStyle::Check => {
            if checked {
                div()
                    .size(px(size))
                    .flex_none()
                    .rounded(px(radius::XS))
                    .bg(rgba(palette.brand))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::Check)
                            .size(px(size * 0.65))
                            .text_color(rgba(palette.text_inverse)),
                    )
                    .into_any_element()
            } else {
                div()
                    .size(px(size))
                    .flex_none()
                    .rounded(px(radius::XS))
                    .border_1()
                    .border_color(rgba(palette.border_strong))
                    .into_any_element()
            }
        }
        MarkerStyle::Radio => div()
            .size(px(size))
            .flex_none()
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(if checked {
                palette.brand
            } else {
                palette.border_default
            }))
            .flex()
            .items_center()
            .justify_center()
            .child(if checked {
                div()
                    .size(px(MARKER_DOT))
                    .rounded(px(radius::XXS))
                    .bg(rgba(palette.brand))
                    .into_any_element()
            } else {
                div().into_any_element()
            })
            .into_any_element(),
        MarkerStyle::Filled => {
            let mut el = div().size(px(size)).flex_none().rounded(px(radius::XXS));
            if checked {
                el = el.bg(rgba(palette.brand));
            } else {
                el = el.border_1().border_color(rgba(palette.border_default));
            }
            el.into_any_element()
        }
    }
}
