//! 状态标签：品牌色软底胶囊。

use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, font, radius, spacing};

#[derive(IntoElement)]
pub(crate) struct Tag {
    label: SharedString,
}

impl Tag {
    pub(crate) fn brand(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
        }
    }
}

impl RenderOnce for Tag {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        div()
            .flex_none()
            .rounded(px(radius::SM))
            .bg(rgba(palette.brand_bg))
            .px(px(spacing::N6))
            .py(px(spacing::N2))
            .text_size(px(font::XS))
            .text_color(rgba(palette.brand))
            .child(self.label)
    }
}
