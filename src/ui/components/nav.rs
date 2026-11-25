//! 侧栏导航项：图标 + 文本，统一选中态和 hover。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

pub(crate) fn nav_item(
    shell: &Shell,
    id: impl Into<SharedString>,
    icon: IconName,
    label: String,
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
                .fg(
                    if active {
                        shell.palette.brand
                    } else {
                        shell.palette.text_secondary
                    },
                    shell.palette.brand,
                )
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .px(px(spacing::N12))
        .py(px(spacing::N8))
        .rounded(px(radius::SM))
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .focusable()
        .tab_stop(true)
        .focus_visible(|style| style.border_color(rgba(shell.palette.brand)))
        .child(Icon::new(icon).size(px(size::ICON_MD)))
        .child(label)
}
