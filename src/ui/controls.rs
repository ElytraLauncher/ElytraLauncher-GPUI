//! 设置页通用控件：下拉、复选、滑动条。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::component::slider::{Slider, SliderState};
use gpui_kit::*;

use crate::app::Shell;
use crate::theme::*;
use crate::ui::motion::HoverConfig;

pub(crate) fn select_field(
    shell: &Shell,
    id: &'static str,
    current: String,
    options: Vec<(String, String)>,
    on_pick: Rc<dyn Fn(usize, &mut Shell, &mut Context<Shell>)>,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let open = shell.open_select.as_deref() == Some(id);
    let button = shell
        .hoverable(
            SharedString::from(format!("select-{id}")),
            HoverConfig::new()
                .bg(shell.palette.surface_card, shell.palette.surface_hover)
                .border(shell.palette.border_default, shell.palette.brand)
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .justify_between()
        .gap(px(spacing::SM))
        .h(px(30.))
        .px(px(spacing::SM))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(if open {
            rgba(shell.palette.brand)
        } else {
            rgba(shell.palette.border_default)
        })
        .cursor_pointer()
        .text_size(px(font::SM))
        .text_color(rgba(shell.palette.text_primary))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_select = if this.open_select.as_deref() == Some(id) {
                None
            } else {
                Some(SharedString::from(id))
            };
            cx.notify();
        }))
        .child(div().overflow_hidden().child(current))
        .child(
            Icon::new(IconName::ChevronDown)
                .size(px(14.))
                .text_color(rgba(shell.palette.text_tertiary)),
        );
    if !open {
        return div().relative().w_full().child(button).into_any_element();
    }
    let rows: Vec<AnyElement> = options
        .iter()
        .enumerate()
        .map(|(index, (_, label))| {
            let label = label.clone();
            let pick = on_pick.clone();
            let item_id = SharedString::from(format!("select-{id}-{index}"));
            hover_row(shell, item_id, label, cx)
                .on_click(cx.listener(move |this, _, _, cx| {
                    pick(index, this, cx);
                    this.open_select = None;
                    cx.notify();
                }))
                .into_any_element()
        })
        .collect();
    div()
        .relative()
        .w_full()
        .child(button)
        .child(deferred(
            div()
                .absolute()
                .top_full()
                .left(px(0.))
                .right(px(0.))
                .mt(px(4.))
                .p(px(4.))
                .rounded(px(radius::SM))
                .bg(rgba(shell.palette.surface_card))
                .border_1()
                .border_color(rgba(shell.palette.border_default))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(2.))
                .children(rows),
        ))
        .into_any_element()
}

fn hover_row(
    shell: &Shell,
    id: SharedString,
    label: String,
    cx: &mut Context<Shell>,
) -> Stateful<Div> {
    shell
        .hoverable(
            id,
            HoverConfig::new()
                .bg(0x00000000, shell.palette.brand_bg)
                .radius(radius::SM),
            cx,
        )
        .px(px(spacing::SM))
        .py(px(5.))
        .rounded(px(radius::SM))
        .cursor_pointer()
        .text_size(px(font::SM))
        .text_color(rgba(shell.palette.text_primary))
        .child(label)
}

/// 单层边框输入框：容器负责边框/背景，Input 仅负责编辑。
pub(crate) fn text_field(shell: &Shell, input: &Entity<InputState>) -> AnyElement {
    let _ = shell;
    div()
        .h(px(30.))
        .flex()
        .items_center()
        .child(Input::new(input).h(px(30.)))
        .into_any_element()
}

/// 单行输入（带行内清空按钮），用于参数列表的添加行。
pub(crate) fn text_field_clear(shell: &Shell, input: &Entity<InputState>) -> AnyElement {
    let _ = shell;
    div()
        .h(px(30.))
        .flex()
        .items_center()
        .child(Input::new(input).h(px(30.)).cleanable(true))
        .into_any_element()
}

pub(crate) fn text_field_masked(shell: &Shell, input: &Entity<InputState>) -> AnyElement {
    let _ = shell;
    div()
        .h(px(30.))
        .flex()
        .items_center()
        .child(Input::new(input).mask_toggle().h(px(30.)))
        .into_any_element()
}

/// 单层边框多行输入：容器负责边框/背景，Textarea 仅负责编辑。
pub(crate) fn text_area(
    shell: &Shell,
    input: &Entity<TextareaState>,
    min_height: f32,
    focused: bool,
) -> AnyElement {
    // 组件自身的 focus ring 与边框会叠成两层，这里只由容器绘制单层边框。
    div()
        .min_h(px(min_height))
        .flex()
        .flex_col()
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(if focused {
            shell.palette.brand
        } else {
            shell.palette.border_default
        }))
        .p(px(spacing::SM))
        .child(Textarea::new(input).appearance(false).bordered(false))
        .into_any_element()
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
            .size(px(16.))
            .rounded(px(4.))
            .bg(rgba(shell.palette.brand))
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(IconName::Check)
                    .size(px(12.))
                    .text_color(rgba(0xFFFFFFFF)),
            )
            .into_any_element()
    } else {
        div()
            .size(px(16.))
            .rounded(px(4.))
            .border_1()
            .border_color(rgba(shell.palette.border_default))
            .into_any_element()
    };
    shell
        .hoverable(
            id,
            HoverConfig::new()
                .bg(0x00000000, shell.palette.surface_hover)
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(2.))
        .py(px(2.))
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
