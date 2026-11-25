//! 通用按钮：统一高度、圆角、间距和 hover/disabled 状态。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonTone {
    Primary,
    Secondary,
    Ghost,
    Soft,
    Danger,
}

/// 返回已套好样式的按钮容器；调用方继续 `.child(...)` 和 `.on_click(...)`。
pub(crate) fn button(
    shell: &Shell,
    id: impl Into<SharedString>,
    tone: ButtonTone,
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
        ButtonTone::Soft => (
            shell.palette.brand_bg,
            shell.palette.brand_bg,
            shell.palette.brand_bg,
            shell.palette.brand,
            shell.palette.brand,
            shell.palette.brand,
        ),
        ButtonTone::Danger => (
            color::TRANSPARENT,
            shell.palette.danger_bg,
            color::TRANSPARENT,
            shell.palette.danger,
            shell.palette.danger,
            shell.palette.danger,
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
        .h(px(size::BUTTON_H))
        .px(px(spacing::N14))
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
