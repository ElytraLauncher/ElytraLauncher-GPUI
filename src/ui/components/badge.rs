//! 标签/徽标：统一状态胶囊、来源、Loader 和版本标签。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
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

pub(crate) struct Badge {
    pub label: String,
    pub tone: BadgeTone,
    pub style: BadgeStyle,
    pub size: BadgeSize,
}

impl Badge {
    pub(crate) fn new(label: impl Into<String>, tone: BadgeTone) -> Self {
        Self {
            label: label.into(),
            tone,
            style: BadgeStyle::Soft,
            size: BadgeSize::Small,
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
}

fn semantic_tone(tone: BadgeTone) -> TextTone {
    match tone {
        BadgeTone::Brand => TextTone::Brand,
        BadgeTone::Success => TextTone::Success,
        BadgeTone::Danger => TextTone::Danger,
        BadgeTone::Neutral | BadgeTone::Color(_) => TextTone::Tertiary,
    }
}

pub(crate) fn badge(_shell: &Shell, spec: Badge) -> AnyElement {
    let Badge {
        label,
        tone,
        style,
        size,
    } = spec;
    let (pad_x, pad_y, text_size) = match size {
        BadgeSize::Tiny => (spacing::N4, 1.0, TextSize::Xxs),
        BadgeSize::Small => (spacing::N6, spacing::N2, TextSize::Xs),
    };

    let mut element = match style {
        BadgeStyle::Soft | BadgeStyle::Tint => Surface::muted(),
        BadgeStyle::Solid => Surface::brand(),
        BadgeStyle::Outline => Surface::outline(),
    }
    .flex_none()
    .flex()
    .items_center()
    .justify_center()
    .px(px(pad_x))
    .py(px(pad_y))
    .rounded(px(radius::XS));

    let (text_tone, text_color) = match tone {
        BadgeTone::Color(color) => {
            match style {
                BadgeStyle::Soft => element = element.border_0(),
                BadgeStyle::Tint => {
                    element = element.bg(rgba(color & 0xFFFFFF3A)).border_0();
                }
                BadgeStyle::Solid => {
                    element = element.bg(rgba(color)).border_1().border_color(rgba(color));
                }
                BadgeStyle::Outline => {
                    element = element
                        .bg(rgba(color::TRANSPARENT))
                        .border_1()
                        .border_color(rgba(color));
                }
            }
            let text_color = if style == BadgeStyle::Solid {
                color::WHITE
            } else {
                color
            };
            (None, Some(text_color))
        }
        BadgeTone::Brand | BadgeTone::Success | BadgeTone::Danger | BadgeTone::Neutral => {
            if matches!(style, BadgeStyle::Soft | BadgeStyle::Tint) {
                element = element.border_0();
            }
            (Some(semantic_tone(tone)), None)
        }
    };

    let mut text = Text::new(label).size(text_size).weight(FontWeight::MEDIUM);
    if let Some(tone) = text_tone {
        text = text.tone(tone);
    }
    if let Some(text_color) = text_color {
        text = text.text_color(rgba(text_color));
    }
    element.child(text).into_any_element()
}
