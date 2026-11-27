//! 通用按钮：统一高度、圆角、间距和 hover/disabled 状态。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::motion::HoverConfig;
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
    shell: &Shell,
    id: impl Into<SharedString>,
    tone: ButtonTone,
    size: ButtonSize,
    disabled: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let (bg, hover_bg, border, hover_border, fg, hover_fg) = match tone {
        ButtonTone::Primary => (
            shell.palette.brand,
            shell.palette.brand_dark,
            shell.palette.brand,
            shell.palette.brand_dark,
            shell.palette.text_inverse,
            shell.palette.text_inverse,
        ),
        ButtonTone::Secondary => (
            shell.palette.surface_card,
            shell.palette.surface_hover,
            shell.palette.border_default,
            shell.palette.brand,
            shell.palette.text_secondary,
            shell.palette.brand,
        ),
        ButtonTone::Ghost => (
            color::TRANSPARENT,
            shell.palette.surface_hover,
            color::TRANSPARENT,
            color::TRANSPARENT,
            shell.palette.text_secondary,
            shell.palette.brand,
        ),
    };

    let (hover_bg, hover_border, hover_fg) = if disabled {
        (bg, border, fg)
    } else {
        (hover_bg, hover_border, hover_fg)
    };

    let button = shell
        .hoverable(
            id,
            HoverConfig::new()
                .bg(bg, hover_bg)
                .border(border, hover_border)
                .fg(fg, hover_fg)
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .justify_center()
        .gap(px(spacing::N6))
        .h(px(size.height()))
        .px(px(size.padding()))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(border))
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM);

    if disabled {
        button.opacity(0.5).cursor_not_allowed()
    } else {
        button
            .cursor_pointer()
            .focusable()
            .tab_stop(true)
            .focus_visible(|style| style.border_color(rgba(shell.palette.brand)))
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
    shell: &Shell,
    id: impl Into<SharedString>,
    icon: IconName,
    tone: IconActionTone,
    box_size: f32,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let (bg, hover_bg, fg, hover_fg) = match tone {
        IconActionTone::Neutral => (
            color::TRANSPARENT,
            shell.palette.surface_hover,
            shell.palette.text_tertiary,
            shell.palette.text_primary,
        ),
        IconActionTone::Brand => (
            color::TRANSPARENT,
            shell.palette.brand_bg,
            shell.palette.text_tertiary,
            shell.palette.brand,
        ),
        IconActionTone::Danger => (
            color::TRANSPARENT,
            shell.palette.danger_bg,
            shell.palette.text_tertiary,
            shell.palette.danger,
        ),
    };
    let tip = match icon {
        IconName::Trash | IconName::Delete => Some(t!("common.action.delete").to_string()),
        IconName::RefreshCw => Some(t!("common.tooltip.refresh").to_string()),
        IconName::Plus => Some(t!("common.action.add").to_string()),
        IconName::ExternalLink => Some(t!("common.action.open").to_string()),
        _ => None,
    };
    let el = shell
        .hoverable(
            id,
            HoverConfig::new()
                .bg(bg, hover_bg)
                .fg(fg, hover_fg)
                .radius(radius::SM),
            cx,
        )
        .size(px(box_size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::SM))
        .cursor_pointer()
        .child(Icon::new(icon).size(px(size::ICON_SM)));
    match tip {
        Some(tip) => el.tip(tip),
        None => el,
    }
}
