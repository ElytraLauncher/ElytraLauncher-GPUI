//! 设置页通用控件：下拉、复选、滑动条。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::slider::{Slider, SliderState};
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::components::select::{PickHandler, SelectOption, drop_select};
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

pub(crate) use crate::ui::components::input::{
    text_area, text_field, text_field_clear, text_field_masked, text_field_sized,
};

/// 无窗口的动作回调。
pub(crate) type ActionHandler = Rc<dyn Fn(&mut Shell, &mut Context<Shell>)>;
/// 需要窗口的动作回调（目录选择等）。
pub(crate) type WindowActionHandler = Rc<dyn Fn(&mut Shell, &mut Window, &mut Context<Shell>)>;

/// 无描述下拉（`(值, 标签)` 选项）。
pub(crate) fn select_field(
    shell: &Shell,
    id: &'static str,
    current: String,
    options: Vec<(String, String)>,
    on_pick: PickHandler,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let items = options
        .into_iter()
        .map(|(_, label)| SelectOption::new(label))
        .collect();
    drop_select(shell, id, current, items, on_pick, cx)
}

/// 带描述行的下拉（`(标签, 描述)` 选项）。
pub(crate) fn select_field_desc(
    shell: &Shell,
    id: &'static str,
    current: String,
    options: Vec<(String, String)>,
    on_pick: PickHandler,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let items = options
        .into_iter()
        .map(|(label, desc)| SelectOption::with_desc(label, desc))
        .collect();
    drop_select(shell, id, current, items, on_pick, cx)
}

pub(crate) fn check_toggle(
    shell: &Shell,
    id: SharedString,
    checked: bool,
    label: String,
    cx: &mut Context<Shell>,
) -> Stateful<Div> {
    let mark = if checked {
        div()
            .size(px(size::ICON_MD))
            .rounded(px(radius::XS))
            .bg(rgba(shell.palette.brand))
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(IconName::Check)
                    .size(px(size::ICON_XS))
                    .text_color(rgba(shell.palette.text_inverse)),
            )
            .into_any_element()
    } else {
        div()
            .size(px(size::ICON_MD))
            .rounded(px(radius::XS))
            .border_1()
            .border_color(rgba(shell.palette.border_default))
            .into_any_element()
    };
    shell
        .hoverable(
            id,
            HoverConfig::new()
                .bg(color::TRANSPARENT, shell.palette.surface_hover)
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .px(px(spacing::N2))
        .py(px(spacing::N2))
        .cursor_pointer()
        .text_size(px(font::BASE))
        .text_color(rgba(shell.palette.text_primary))
        .child(mark)
        .child(label)
}

pub(crate) fn slider(_shell: &Shell, state: &Entity<SliderState>, disabled: bool) -> AnyElement {
    div()
        .w_full()
        .flex_1()
        .min_w(px(120.))
        .child(Slider::new(state).disabled(disabled).w_full())
        .into_any_element()
}

/// 窄容器用滑条：不保留 120px 最小宽度，避免撑破底栏分组。
pub(crate) fn slider_compact(
    _shell: &Shell,
    state: &Entity<SliderState>,
    disabled: bool,
) -> AnyElement {
    div()
        .w_full()
        .flex_1()
        .min_w(px(0.))
        .child(Slider::new(state).disabled(disabled).w_full())
        .into_any_element()
}
