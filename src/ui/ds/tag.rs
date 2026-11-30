//! 状态标签：语义色软底胶囊。

use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, font, radius, spacing};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TagTone {
    Brand,
    Success,
    Danger,
    Neutral,
}

#[derive(IntoElement)]
pub(crate) struct Tag {
    label: SharedString,
    tone: TagTone,
}

impl Tag {
    pub(crate) fn brand(label: impl Into<SharedString>) -> Self {
        Self::tone(label, TagTone::Brand)
    }

    pub(crate) fn tone(label: impl Into<SharedString>, tone: TagTone) -> Self {
        Self {
            label: label.into(),
            tone,
        }
    }
}

impl RenderOnce for Tag {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let (bg, fg) = match self.tone {
            TagTone::Brand => (palette.brand_bg, palette.brand),
            TagTone::Success => (palette.success & 0xFFFFFF1F, palette.success),
            TagTone::Danger => (palette.danger_bg, palette.danger),
            TagTone::Neutral => (palette.surface_hover, palette.text_tertiary),
        };
        div()
            .flex_none()
            .rounded(px(radius::SM))
            .bg(rgba(bg))
            .px(px(spacing::N8))
            .py(px(2.))
            .text_size(px(font::XS))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgba(fg))
            .child(self.label)
    }
}
