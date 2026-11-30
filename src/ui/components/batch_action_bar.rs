//! 实例设置列表的多选操作栏：全选 / 取消 / 计数 + 业务按钮槽。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::button::{ButtonSize, ButtonTone, button_sized};
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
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
        button_sized(shell, id, ButtonTone::Secondary, ButtonSize::Md, false, cx).child(label)
    };
    let bar = Surface::card()
        .flex()
        .items_center()
        .gap(px(spacing::N6))
        .mx(px(spacing::N12))
        .mb(px(spacing::N12))
        .px(px(spacing::N14))
        .py(px(spacing::N10))
        .shadow_md();
    let bar = if spec.boxed {
        bar
    } else {
        bar.border_0().border_t_1().rounded(px(0.))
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
        Text::new(
            t!(
                "settings.version.setup.common.selectedCount",
                count = spec.count
            )
            .to_string(),
        )
        .size(TextSize::Sm)
        .tone(TextTone::Secondary)
        .flex_1()
        .min_w(px(0.)),
    )
    .children(spec.actions)
    .into_any_element()
}
