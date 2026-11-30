//! 语义色调：页面需要动态色块时使用，不直接读取 palette 字段。

use gpui_kit::*;

use crate::ui::ds::tag::TagTone;
use crate::ui::theme::{ElytraTheme, radius};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Brand,
    Success,
    Danger,
    Warning,
    Neutral,
}

impl Tone {
    pub(crate) fn color(self, cx: &App) -> u32 {
        let palette = ElytraTheme::global(cx).palette;
        match self {
            Tone::Brand => palette.brand,
            Tone::Success => palette.success,
            Tone::Danger => palette.danger,
            Tone::Warning => palette.warning,
            Tone::Neutral => palette.text_tertiary,
        }
    }
}

impl From<Tone> for TagTone {
    fn from(tone: Tone) -> Self {
        match tone {
            Tone::Brand => TagTone::Brand,
            Tone::Success => TagTone::Success,
            Tone::Danger => TagTone::Danger,
            Tone::Warning | Tone::Neutral => TagTone::Neutral,
        }
    }
}

#[derive(IntoElement)]
pub(crate) struct StatusDot {
    tone: Tone,
    size: f32,
}

impl StatusDot {
    pub(crate) fn new(tone: Tone, size: f32) -> Self {
        Self { tone, size }
    }
}

impl RenderOnce for StatusDot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .size(px(self.size))
            .flex_none()
            .rounded(px(radius::FULL))
            .bg(rgba(self.tone.color(cx)))
    }
}

pub(crate) fn dot(tone: Tone, size: f32, cx: &App) -> AnyElement {
    div()
        .size(px(size))
        .flex_none()
        .rounded(px(radius::FULL))
        .bg(rgba(tone.color(cx)))
        .into_any_element()
}
