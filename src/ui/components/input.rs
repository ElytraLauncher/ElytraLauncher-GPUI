//! 输入框组件：统一高度、边框与组件库外观。

use crate::ui::ds::input::{Input, InputState, Textarea, TextareaState};
use crate::ui::ds::surface::Surface;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

/// 单层边框输入框：容器负责边框/背景，Input 仅负责编辑。
pub(crate) fn text_field(_shell: &Shell, input: &Entity<InputState>) -> AnyElement {
    text_field_sized(_shell, input, size::INPUT_H)
}

/// 指定高度的单行输入。
pub(crate) fn text_field_sized(
    _shell: &Shell,
    input: &Entity<InputState>,
    height: f32,
) -> AnyElement {
    div()
        .h(px(height))
        .flex()
        .items_center()
        .child(Input::new(input).h(px(height)))
        .into_any_element()
}

/// 单行输入（带行内清空按钮）。
pub(crate) fn text_field_clear(_shell: &Shell, input: &Entity<InputState>) -> AnyElement {
    div()
        .h(px(size::INPUT_H))
        .flex()
        .items_center()
        .child(Input::new(input).h(px(size::INPUT_H)).cleanable(true))
        .into_any_element()
}

pub(crate) fn text_field_masked(_shell: &Shell, input: &Entity<InputState>) -> AnyElement {
    div()
        .h(px(size::INPUT_H))
        .flex()
        .items_center()
        .child(Input::new(input).mask_toggle().h(px(size::INPUT_H)))
        .into_any_element()
}

/// 单层边框多行输入：容器负责边框/背景，Textarea 仅负责编辑。
pub(crate) fn text_area(
    _shell: &Shell,
    input: &Entity<TextareaState>,
    min_height: f32,
    focused: bool,
) -> AnyElement {
    // 组件自身的 focus ring 与边框会叠成两层，这里只由容器绘制单层边框。
    let surface = if focused {
        Surface::featured_card().bg(rgba(color::TRANSPARENT))
    } else {
        Surface::outline()
    };
    surface
        .min_h(px(min_height))
        .flex()
        .flex_col()
        .rounded(px(radius::SM))
        .p(px(spacing::N8))
        .child(Textarea::new(input).appearance(false).bordered(false))
        .into_any_element()
}
