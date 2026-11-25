//! 标签/分段项：统一选中态、hover 和尺寸。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

fn tab_base(
    shell: &Shell,
    id: impl Into<SharedString>,
    active: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    shell
        .hoverable(
            id,
            HoverConfig::new()
                .bg(
                    if active {
                        shell.palette.brand_bg
                    } else {
                        color::TRANSPARENT
                    },
                    shell.palette.surface_hover,
                )
                .border(
                    if active {
                        shell.palette.brand
                    } else {
                        shell.palette.border_default
                    },
                    shell.palette.brand,
                )
                .fg(
                    if active {
                        shell.palette.brand
                    } else {
                        shell.palette.text_secondary
                    },
                    shell.palette.brand,
                )
                .radius(radius::MD),
            cx,
        )
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .py(px(spacing::N8))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(if active {
            rgba(shell.palette.brand)
        } else {
            rgba(shell.palette.border_default)
        })
        .cursor_pointer()
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .focusable()
        .tab_stop(true)
        .focus_visible(|style| style.border_color(rgba(shell.palette.brand)))
}

/// 返回已套好样式的标签容器；调用方继续 `.on_click(...)`。
pub(crate) fn tab_item(
    shell: &Shell,
    id: impl Into<SharedString>,
    label: String,
    active: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    tab_base(shell, id, active, cx).child(label)
}

/// 带图标的标签项。
pub(crate) fn tab_with_icon(
    shell: &Shell,
    id: impl Into<SharedString>,
    icon: IconName,
    label: String,
    active: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    tab_base(shell, id, active, cx)
        .gap(px(spacing::N5))
        .child(Icon::new(icon).size(px(size::ICON_MD)))
        .child(label)
}
