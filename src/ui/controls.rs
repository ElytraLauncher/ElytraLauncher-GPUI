//! 设置页通用控件：下拉、复选、滑动条。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::component::slider::{Slider, SliderState};
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

/// 下拉选项：`label` 必填，`desc` 为空时不显示第二行。
/// 下拉选项回调（索引、Shell、上下文）。
pub(crate) type PickHandler = Rc<dyn Fn(usize, &mut Shell, &mut Context<Shell>)>;
/// 无窗口的动作回调。
pub(crate) type ActionHandler = Rc<dyn Fn(&mut Shell, &mut Context<Shell>)>;
/// 需要窗口的动作回调（目录选择等）。
pub(crate) type WindowActionHandler = Rc<dyn Fn(&mut Shell, &mut Window, &mut Context<Shell>)>;

pub(crate) struct SelectOption {
    pub label: String,
    pub desc: String,
}

impl SelectOption {
    pub(crate) fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            desc: String::new(),
        }
    }

    pub(crate) fn with_desc(label: impl Into<String>, desc: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            desc: desc.into(),
        }
    }
}

/// 通用下拉：按钮 34px / 13px；展开项两行（标签 13px + 描述 11px）；
/// 再次点击按钮或点击按钮外任意位置收起。
pub(crate) fn drop_select(
    shell: &Shell,
    id: &'static str,
    current: String,
    options: Vec<SelectOption>,
    on_pick: PickHandler,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let open = shell.open_select.as_deref() == Some(id);
    let closing = shell.select_closing.as_deref() == Some(id);
    let selected_label = current.clone();
    let button = shell
        .hoverable(
            SharedString::from(format!("select-{id}")),
            HoverConfig::new()
                .bg(shell.palette.surface_card, shell.palette.surface_card)
                .border(shell.palette.border_strong, shell.palette.brand)
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .h(px(34.))
        .px(px(10.))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(if open {
            rgba(shell.palette.brand)
        } else {
            rgba(shell.palette.border_strong)
        })
        .cursor_pointer()
        .text_size(px(font::BASE))
        .font_weight(FontWeight::NORMAL)
        .text_color(rgba(shell.palette.text_primary))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                if this.open_select.as_deref() == Some(id) {
                    this.close_select(cx);
                } else {
                    this.select_closing = None;
                    this.open_select = Some(SharedString::from(id));
                    cx.notify();
                }
            }),
        )
        .child(div().flex_1().min_w(px(0.)).truncate().child(current))
        .child(
            Icon::new(if open {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            })
            .size(px(12.))
            .text_color(rgba(shell.palette.text_tertiary)),
        );
    if !open && !closing {
        return div().relative().w_full().child(button).into_any_element();
    }
    let rows: Vec<AnyElement> = options
        .into_iter()
        .enumerate()
        .map(|(index, option)| {
            let pick = on_pick.clone();
            let selected = option.label == selected_label;
            let mut row = shell
                .hoverable(
                    SharedString::from(format!("select-{id}-{index}")),
                    HoverConfig::new()
                        .bg(
                            if selected {
                                shell.palette.brand_bg
                            } else {
                                0x00000000
                            },
                            shell.palette.surface_hover,
                        )
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .px(px(10.))
                .py(px(8.))
                .rounded(px(radius::SM))
                .bg(if selected {
                    rgba(shell.palette.brand_bg)
                } else {
                    rgba(0x00000000)
                })
                .cursor_pointer()
                .child({
                    let mut main = div().flex().flex_col().flex_1().min_w(px(0.)).child(
                        div()
                            .text_size(px(font::BASE))
                            .font_weight(if selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if selected {
                                rgba(shell.palette.brand)
                            } else {
                                rgba(shell.palette.text_primary)
                            })
                            .child(option.label.clone()),
                    );
                    if !option.desc.is_empty() {
                        main = main.child(
                            div()
                                .text_size(px(11.))
                                .line_height(relative(1.4))
                                .text_color(rgba(shell.palette.text_tertiary))
                                .truncate()
                                .child(option.desc.clone()),
                        );
                    }
                    main
                })
                .child(if selected {
                    Icon::new(IconName::Check)
                        .size(px(14.))
                        .text_color(rgba(shell.palette.brand))
                        .into_any_element()
                } else {
                    div().into_any_element()
                });
            row = row.on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    pick(index, this, cx);
                    this.close_select(cx);
                }),
            );
            row.into_any_element()
        })
        .collect();
    div()
        .relative()
        .w_full()
        .child(button)
        .child(deferred(
            div()
                .id(SharedString::from(format!("select-panel-{id}")))
                .absolute()
                .top_full()
                .left(px(0.))
                .min_w(px(180.))
                .max_w(px(380.))
                .mt(px(4.))
                .p(px(6.))
                .max_h(px(280.))
                .overflow_y_scroll()
                .rounded(px(radius::MD))
                .bg(rgba(shell.palette.surface_card))
                .border_1()
                .border_color(rgba(shell.palette.border_default))
                .shadow_lg()
                .flex()
                .flex_col()
                .children(rows)
                .with_animation(
                    SharedString::from(if open {
                        format!("select-pop-{id}")
                    } else {
                        format!("select-pop-out-{id}")
                    }),
                    Animation::new(motion::FAST).with_easing(motion::ease),
                    move |el, delta| {
                        if open {
                            el.opacity(delta).mt(px(-4. * (1.0 - delta)))
                        } else {
                            el.opacity(1.0 - delta).mt(px(-4. * delta))
                        }
                    },
                ),
        ))
        .into_any_element()
}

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

/// 指定高度的单行输入（设置页 32px 行）。
pub(crate) fn text_field_sized(
    shell: &Shell,
    input: &Entity<InputState>,
    height: f32,
) -> AnyElement {
    let _ = shell;
    div()
        .h(px(height))
        .flex()
        .items_center()
        .child(Input::new(input).h(px(height)))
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
