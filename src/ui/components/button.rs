//! 通用按钮：统一高度、圆角、间距和 hover/disabled 状态。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::surface::{Surface, hover_row, interactive_card};
use crate::ui::ds::text::TextTone;
use crate::ui::ds::tone::Tone;
use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonTone {
    Primary,
    Secondary,
    Ghost,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonSize {
    Sm,
    Md,
}

impl ButtonSize {
    fn height(self) -> f32 {
        match self {
            ButtonSize::Sm => size::BUTTON_H_SM,
            ButtonSize::Md => size::BUTTON_H,
        }
    }

    fn padding(self) -> f32 {
        match self {
            ButtonSize::Sm => spacing::N10,
            ButtonSize::Md => spacing::N14,
        }
    }
}

/// 品牌底上的文字颜色：按背景亮度在白/近黑之间取反，等价于主题的 `text_inverse`。
fn on_brand(bg: u32) -> u32 {
    fn linear(channel: u32) -> f32 {
        let c = channel as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    let r = linear((bg >> 24) & 0xFF);
    let g = linear((bg >> 16) & 0xFF);
    let b = linear((bg >> 8) & 0xFF);
    let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if luminance > 0.33 {
        0x0B100DFF
    } else {
        color::WHITE
    }
}

/// 返回已套好样式的按钮容器；调用方继续 `.child(...)` 和 `.on_click(...)`。
pub(crate) fn button(
    shell: &Shell,
    id: impl Into<SharedString>,
    tone: ButtonTone,
    disabled: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    button_sized(shell, id, tone, ButtonSize::Md, disabled, cx)
}

pub(crate) fn button_sized(
    _shell: &Shell,
    id: impl Into<SharedString>,
    tone: ButtonTone,
    size: ButtonSize,
    disabled: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let brand = Tone::Brand.color(cx);
    let neutral = Tone::Neutral.color(cx);
    let id: SharedString = id.into();

    let mut button = match tone {
        ButtonTone::Primary => div()
            .id(id)
            .bg(rgba(brand))
            .border_1()
            .border_color(rgba(brand))
            .text_color(rgba(on_brand(brand))),
        ButtonTone::Secondary if disabled => div()
            .id(id)
            .relative()
            .text_color(rgba(neutral))
            .child(Surface::card().absolute().inset_0().rounded(px(radius::SM))),
        ButtonTone::Secondary => interactive_card(id, cx).text_color(rgba(neutral)),
        ButtonTone::Ghost if disabled => div()
            .id(id)
            .border_1()
            .border_color(rgba(color::TRANSPARENT))
            .text_color(rgba(neutral)),
        ButtonTone::Ghost => hover_row(id, cx)
            .border_1()
            .border_color(rgba(color::TRANSPARENT))
            .text_color(rgba(neutral)),
    };

    button = button
        .flex()
        .items_center()
        .justify_center()
        .gap(px(spacing::N6))
        .h(px(size.height()))
        .px(px(size.padding()))
        .rounded(px(radius::SM))
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM);

    if disabled {
        button.opacity(0.5).cursor_not_allowed()
    } else {
        button = button
            .cursor_pointer()
            .focusable()
            .tab_stop(true)
            .focus_visible(move |style| style.border_color(rgba(brand)));
        if tone == ButtonTone::Primary {
            button = button.hover(|style| style.opacity(0.92));
        }
        button
    }
}

/// 图标 + 文案按钮；调用方继续挂 `.activate(...)` / `.on_click(...)`。
#[allow(clippy::too_many_arguments)]
pub(crate) fn action_button(
    shell: &Shell,
    id: impl Into<SharedString>,
    icon: Option<IconName>,
    label: String,
    tone: ButtonTone,
    size: ButtonSize,
    disabled: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let icon_size = match size {
        ButtonSize::Sm => size::ICON_SM,
        ButtonSize::Md => size::ICON_MD,
    };
    let mut button = button_sized(shell, id, tone, size, disabled, cx);
    if let Some(icon) = icon {
        button = button.child(Icon::new(icon).size(px(icon_size)));
    }
    button.child(label)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IconActionTone {
    Neutral,
    Brand,
    Danger,
}

/// 固定尺寸的图标操作按钮，常用于列表行尾部。
pub(crate) fn icon_action(
    _shell: &Shell,
    id: impl Into<SharedString>,
    icon: IconName,
    tone: IconActionTone,
    box_size: f32,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let icon_tone = match tone {
        IconActionTone::Neutral => TextTone::Tertiary,
        IconActionTone::Brand => TextTone::Brand,
        IconActionTone::Danger => TextTone::Danger,
    };
    let tip = match icon {
        IconName::Trash | IconName::Delete => Some(t!("common.action.delete").to_string()),
        IconName::RefreshCw => Some(t!("common.tooltip.refresh").to_string()),
        IconName::Plus => Some(t!("common.action.add").to_string()),
        IconName::ExternalLink => Some(t!("common.action.open").to_string()),
        _ => None,
    };
    let id: SharedString = id.into();
    let el = hover_row(id, cx)
        .size(px(box_size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::SM))
        .cursor_pointer()
        .child(Icon::new(icon).size(px(size::ICON_SM)).tone(icon_tone));
    match tip {
        Some(tip) => el.tip(tip),
        None => el,
    }
}
