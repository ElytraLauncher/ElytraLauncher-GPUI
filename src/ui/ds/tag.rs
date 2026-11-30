//! 状态标签：语义色胶囊；Soft/Tint/Solid/Outline 与两档尺寸统一在这里。

use gpui_kit::*;

use crate::app::Shell;

use crate::ui::ds::text::{Text, TextSize};
use crate::ui::theme::{ElytraTheme, color, radius, spacing};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TagTone {
    Brand,
    Success,
    Warning,
    Danger,
    Neutral,
    Color(u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TagStyle {
    Soft,
    Tint,
    Solid,
    Outline,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TagSize {
    Tiny,
    Small,
}

#[derive(IntoElement)]
pub(crate) struct Tag {
    label: SharedString,
    tone: TagTone,
    style: TagStyle,
    size: TagSize,
}

impl Tag {
    pub(crate) fn new(label: impl Into<SharedString>, tone: TagTone) -> Self {
        Self {
            label: label.into(),
            tone,
            style: TagStyle::Soft,
            size: TagSize::Small,
        }
    }

    pub(crate) fn brand(label: impl Into<SharedString>) -> Self {
        Self::new(label, TagTone::Brand)
    }

    pub(crate) fn tone(label: impl Into<SharedString>, tone: TagTone) -> Self {
        Self::new(label, tone)
    }

    pub(crate) fn style(mut self, style: TagStyle) -> Self {
        self.style = style;
        self
    }

    pub(crate) fn tiny(mut self) -> Self {
        self.size = TagSize::Tiny;
        self
    }
}

impl RenderOnce for Tag {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let (pad_x, pad_y, text_size) = match self.size {
            TagSize::Tiny => (spacing::N4, 1.0, TextSize::Xxs),
            TagSize::Small => (spacing::N6, spacing::N2, TextSize::Xs),
        };
        let mut element = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .px(px(pad_x))
            .py(px(pad_y))
            .rounded(px(radius::XS));
        let text = match self.tone {
            TagTone::Color(color) => {
                match self.style {
                    TagStyle::Soft => element = element.bg(rgba(palette.surface_hover)),
                    TagStyle::Tint => element = element.bg(rgba(color & 0xFFFFFF3A)),
                    TagStyle::Solid => element = element.bg(rgba(color)),
                    TagStyle::Outline => {
                        element = element
                            .bg(rgba(color::TRANSPARENT))
                            .border_1()
                            .border_color(rgba(color));
                    }
                }
                let fg = if self.style == TagStyle::Solid {
                    color::WHITE
                } else {
                    color
                };
                Text::new(self.label)
                    .size(text_size)
                    .weight(FontWeight::MEDIUM)
                    .text_color(rgba(fg))
            }
            TagTone::Brand => {
                let (bg, fg) = match self.style {
                    TagStyle::Soft => (palette.brand_bg, palette.brand),
                    TagStyle::Tint => (palette.brand & 0xFFFFFF3A, palette.brand),
                    TagStyle::Solid => (palette.brand, palette.text_inverse),
                    TagStyle::Outline => (color::TRANSPARENT, palette.brand),
                };
                element = apply_static_style(element, self.style, bg, fg);
                Text::new(self.label)
                    .size(text_size)
                    .weight(FontWeight::MEDIUM)
                    .text_color(rgba(fg))
            }
            TagTone::Success => {
                let (bg, fg) = match self.style {
                    TagStyle::Soft => (palette.success & 0xFFFFFF1F, palette.success),
                    TagStyle::Tint => (palette.success & 0xFFFFFF3A, palette.success),
                    TagStyle::Solid => (palette.success, palette.text_inverse),
                    TagStyle::Outline => (color::TRANSPARENT, palette.success),
                };
                element = apply_static_style(element, self.style, bg, fg);
                Text::new(self.label)
                    .size(text_size)
                    .weight(FontWeight::MEDIUM)
                    .text_color(rgba(fg))
            }
            TagTone::Warning => {
                let (bg, fg) = match self.style {
                    TagStyle::Soft => (palette.warning_bg, palette.warning),
                    TagStyle::Tint => (palette.warning & 0xFFFFFF3A, palette.warning),
                    TagStyle::Solid => (palette.warning, palette.text_inverse),
                    TagStyle::Outline => (color::TRANSPARENT, palette.warning),
                };
                element = apply_static_style(element, self.style, bg, fg);
                Text::new(self.label)
                    .size(text_size)
                    .weight(FontWeight::MEDIUM)
                    .text_color(rgba(fg))
            }
            TagTone::Danger => {
                let (bg, fg) = match self.style {
                    TagStyle::Soft => (palette.danger_bg, palette.danger),
                    TagStyle::Tint => (palette.danger & 0xFFFFFF3A, palette.danger),
                    TagStyle::Solid => (palette.danger, palette.text_inverse),
                    TagStyle::Outline => (color::TRANSPARENT, palette.danger),
                };
                element = apply_static_style(element, self.style, bg, fg);
                Text::new(self.label)
                    .size(text_size)
                    .weight(FontWeight::MEDIUM)
                    .text_color(rgba(fg))
            }
            TagTone::Neutral => {
                let (bg, fg) = match self.style {
                    TagStyle::Soft => (palette.surface_hover, palette.text_tertiary),
                    TagStyle::Tint => (palette.surface_hover, palette.text_secondary),
                    TagStyle::Solid => (palette.text_secondary, palette.text_inverse),
                    TagStyle::Outline => (color::TRANSPARENT, palette.text_tertiary),
                };
                element = apply_static_style(element, self.style, bg, fg);
                Text::new(self.label)
                    .size(text_size)
                    .weight(FontWeight::MEDIUM)
                    .text_color(rgba(fg))
            }
        };
        element.child(text)
    }
}

fn apply_static_style(mut element: Div, style: TagStyle, bg: u32, fg: u32) -> Div {
    element = element.bg(rgba(bg));
    match style {
        TagStyle::Outline => element.border_1().border_color(rgba(fg)),
        TagStyle::Solid => element,
        TagStyle::Soft | TagStyle::Tint => element.border_0(),
    }
}

/// 旧徽标调用入口：统一使用 Tag 的渲染与尺寸。
pub(crate) type Badge = Tag;
pub(crate) type BadgeTone = TagTone;
pub(crate) type BadgeStyle = TagStyle;

pub(crate) fn badge(_shell: &Shell, spec: Tag) -> AnyElement {
    spec.into_any_element()
}
