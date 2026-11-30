//! 设置页通用控件：下拉、复选、滑动条。

use std::rc::Rc;

use crate::ui::ds::hover::HoverRoot;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::slider::{Slider, SliderState};
use crate::ui::ds::surface::{Surface, hover_row};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::components::select::{PickHandler, SelectOption, drop_select};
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
    _shell: &Shell,
    id: SharedString,
    checked: bool,
    label: String,
    cx: &mut Context<Shell>,
) -> HoverRoot {
    let mark = if checked {
        Surface::brand()
            .size(px(size::ICON_MD))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::XS))
            .child(
                Icon::new(IconName::Check)
                    .size(px(size::ICON_XS))
                    .tone(TextTone::Brand),
            )
            .into_any_element()
    } else {
        Surface::outline()
            .size(px(size::ICON_MD))
            .flex_none()
            .rounded(px(radius::XS))
            .into_any_element()
    };
    hover_row(id, cx)
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .px(px(spacing::N2))
        .py(px(spacing::N2))
        .cursor_pointer()
        .child(mark)
        .child(
            Text::new(label)
                .size(TextSize::Base)
                .tone(TextTone::Primary),
        )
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
