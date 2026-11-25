//! 卡片组件：设置页统一标题、说明与内容容器。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

pub(crate) fn settings_card(
    shell: &Shell,
    title: String,
    subtitle: String,
    body: AnyElement,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w(px(0.))
        .gap(px(spacing::N16))
        .px(px(spacing::N24))
        .py(px(spacing::N20))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .rounded(px(radius::LG))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .child(
                    div()
                        .text_size(px(font::LG))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(shell.palette.text_primary))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(shell.palette.text_tertiary))
                        .child(subtitle),
                ),
        )
        .child(body)
        .into_any_element()
}
