//! 实例设置列表的多选操作栏：全选 / 取消 / 计数 + 业务按钮槽。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

pub(crate) struct BatchActionBarSpec {
    pub all_selected: bool,
    pub count: usize,
    pub actions: Vec<AnyElement>,
    /// 独立浮层卡（存档列表）用 boxed；其余贴列表卡底部。
    pub boxed: bool,
}

pub(crate) fn batch_action_bar(
    shell: &Shell,
    spec: BatchActionBarSpec,
    on_toggle_all: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_clear: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &Context<Shell>,
) -> AnyElement {
    let button = |id: SharedString, label: String| {
        shell
            .hoverable(
                id,
                HoverConfig::new()
                    .border(shell.palette.border_strong, shell.palette.brand)
                    .fg(shell.palette.text_secondary, shell.palette.brand)
                    .radius(radius::SM),
                cx,
            )
            .flex()
            .items_center()
            .gap(px(spacing::N4))
            .px(px(spacing::N14))
            .py(px(spacing::N6))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(shell.palette.border_strong))
            .cursor_pointer()
            .text_size(px(font::SM))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgba(shell.palette.text_secondary))
            .child(label)
    };
    let mut bar = div()
        .flex()
        .items_center()
        .gap(px(spacing::N6))
        .mx(px(spacing::N12))
        .mb(px(spacing::N12))
        .px(px(spacing::N14))
        .py(px(spacing::N10))
        .bg(rgba(shell.palette.surface_card))
        .shadow_md();
    bar = if spec.boxed {
        bar.rounded(px(radius::MD))
            .border_1()
            .border_color(rgba(shell.palette.border_default))
    } else {
        bar.border_t_1()
            .border_color(rgba(shell.palette.border_default))
    };
    bar.child(
        button(
            SharedString::from(if spec.all_selected {
                "instance-batch-toggle-all-on"
            } else {
                "instance-batch-toggle-all-off"
            }),
            if spec.all_selected {
                t!("settings.version.setup.common.deselectAll").to_string()
            } else {
                t!("settings.version.setup.common.selectAll").to_string()
            },
        )
        .on_click(on_toggle_all),
    )
    .child(
        button(
            SharedString::from("instance-batch-clear"),
            t!("settings.version.setup.common.deselect").to_string(),
        )
        .on_click(on_clear),
    )
    .child(
        div()
            .flex_1()
            .min_w(px(0.))
            .text_size(px(font::SM))
            .text_color(rgba(shell.palette.text_secondary))
            .child(
                t!(
                    "settings.version.setup.common.selectedCount",
                    count = spec.count
                )
                .to_string(),
            ),
    )
    .children(spec.actions)
    .into_any_element()
}
