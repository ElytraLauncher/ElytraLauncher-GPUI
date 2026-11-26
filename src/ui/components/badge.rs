//! 标签/徽标：统一状态胶囊、来源、Loader 和版本标签。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BadgeTone {
    Brand,
    Success,
    Danger,
    Neutral,
    Color(u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BadgeStyle {
    /// 灰底 + 语义色文字。
    Soft,
    /// 半透明语义色底 + 语义色文字。
    Tint,
    /// 实色底 + 反色文字。
    Solid,
    /// 透明底 + 语义色描边。
    Outline,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BadgeSize {
    Tiny,
    Small,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BadgeShape {
    Rounded,
    Pill,
}

pub(crate) struct Badge {
    pub label: String,
    pub tone: BadgeTone,
    pub style: BadgeStyle,
    pub size: BadgeSize,
    pub shape: BadgeShape,
}

impl Badge {
    pub(crate) fn new(label: impl Into<String>, tone: BadgeTone) -> Self {
        Self {
            label: label.into(),
            tone,
            style: BadgeStyle::Soft,
            size: BadgeSize::Small,
            shape: BadgeShape::Rounded,
        }
    }

    pub(crate) fn style(mut self, style: BadgeStyle) -> Self {
        self.style = style;
        self
    }

    pub(crate) fn tiny(mut self) -> Self {
        self.size = BadgeSize::Tiny;
        self
    }

    pub(crate) fn pill(mut self) -> Self {
        self.shape = BadgeShape::Pill;
        self
    }
}

fn tone_color(shell: &Shell, tone: BadgeTone) -> u32 {
    match tone {
        BadgeTone::Brand => shell.palette.brand,
        BadgeTone::Success => shell.palette.success,
        BadgeTone::Danger => shell.palette.danger,
        BadgeTone::Neutral => shell.palette.text_tertiary,
        BadgeTone::Color(color) => color,
    }
}

pub(crate) fn badge(shell: &Shell, spec: Badge) -> AnyElement {
    let color = tone_color(shell, spec.tone);
    let (bg, border, text) = match spec.style {
        BadgeStyle::Soft => (shell.palette.surface_hover, color::TRANSPARENT, color),
        BadgeStyle::Tint => (color & 0xFFFFFF3A, color::TRANSPARENT, color),
        BadgeStyle::Solid => (color, color, shell.palette.text_inverse),
        BadgeStyle::Outline => (color::TRANSPARENT, color, color),
    };
    let (pad_x, pad_y, text_size) = match spec.size {
        BadgeSize::Tiny => (spacing::N4, 1.0, font::XXS),
        BadgeSize::Small => (spacing::N6, spacing::N2, font::XS),
    };
    let mut element = div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .px(px(pad_x))
        .py(px(pad_y))
        .rounded(px(match spec.shape {
            BadgeShape::Rounded => radius::XS,
            BadgeShape::Pill => radius::FULL,
        }))
        .text_size(px(text_size))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgba(text))
        .child(spec.label);
    if bg != color::TRANSPARENT {
        element = element.bg(rgba(bg));
    }
    if border != color::TRANSPARENT {
        element = element.border_1().border_color(rgba(border));
    }
    element.into_any_element()
}
