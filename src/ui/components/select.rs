//! 下拉选择组件：触发器 + 浮层选项列表。
//! 展开状态由 Shell 统一管理，触发器支持 toggle。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

/// 下拉选项回调（索引、Shell、上下文）。
pub(crate) type PickHandler = Rc<dyn Fn(usize, &mut Shell, &mut Context<Shell>)>;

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
    id: impl Into<SharedString>,
    current: String,
    options: Vec<SelectOption>,
    on_pick: PickHandler,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let id: SharedString = id.into();
    let open = shell.open_select.as_deref() == Some(id.as_str());
    let closing = shell.select_closing.as_deref() == Some(id.as_str());
    let above = shell.select_above.get(&id).copied().unwrap_or(false);
    let right_aligned = shell
        .select_right_aligned
        .get(&id)
        .copied()
        .unwrap_or(false);
    let selected_label = current.clone();
    let option_count = options.len();
    let selected_index = options
        .iter()
        .position(|option| option.label == selected_label)
        .unwrap_or(0);
    let pick_for_key = on_pick.clone();
    let weak_shell = cx.entity().downgrade();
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
        .gap(px(spacing::N8))
        .h(px(size::CONTROL_H))
        .px(px(spacing::N10))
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
        .focusable()
        .tab_stop(true)
        .focus_visible(|style| style.border_color(rgba(shell.palette.brand)))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener({
                let id = id.clone();
                move |this, _, window, cx| {
                    cx.stop_propagation();
                    window.focus(&this.focus_handle, cx);
                    this.select_highlight.insert(id.clone(), selected_index);
                    this.toggle_select(id.clone(), cx);
                }
            }),
        )
        .on_key_down(cx.listener({
            let id = id.clone();
            move |this, event: &KeyDownEvent, _window, cx| {
                let key = event.keystroke.key.as_str();
                let select_id = id.clone();
                if key == "enter" || key == "space" {
                    cx.stop_propagation();
                    if this.open_select.as_ref() == Some(&select_id) {
                        if key == "enter" && option_count > 0 {
                            let index = this
                                .select_highlight
                                .get(&select_id)
                                .copied()
                                .unwrap_or(selected_index)
                                .min(option_count - 1);
                            pick_for_key(index, this, cx);
                        }
                        this.close_select(cx);
                    } else {
                        this.select_highlight
                            .insert(select_id.clone(), selected_index);
                        this.toggle_select(select_id, cx);
                    }
                } else if key == "down" || key == "up" {
                    cx.stop_propagation();
                    if this.open_select.as_ref() != Some(&select_id) {
                        this.select_highlight
                            .insert(select_id.clone(), selected_index);
                        this.toggle_select(select_id, cx);
                    } else if option_count > 0 {
                        let current = this
                            .select_highlight
                            .get(&select_id)
                            .copied()
                            .unwrap_or(selected_index);
                        let next = if key == "down" {
                            (current + 1) % option_count
                        } else {
                            (current + option_count - 1) % option_count
                        };
                        this.select_highlight.insert(select_id, next);
                        cx.notify();
                    }
                }
            }
        }))
        .child(div().flex_1().min_w(px(0.)).truncate().child(current))
        .child(
            Icon::new(if open {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            })
            .size(px(size::ICON_XS))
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
            let highlighted = shell.select_highlight.get(&id).copied() == Some(index);
            let active = selected || highlighted;
            let mut row = shell
                .hoverable(
                    SharedString::from(format!("select-{id}-{index}")),
                    HoverConfig::new()
                        .bg(
                            if active {
                                shell.palette.brand_bg
                            } else {
                                color::TRANSPARENT
                            },
                            shell.palette.surface_hover,
                        )
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_center()
                .justify_between()
                .gap(px(spacing::N10))
                .px(px(spacing::N10))
                .py(px(spacing::N8))
                .rounded(px(radius::SM))
                .bg(if active {
                    rgba(shell.palette.brand_bg)
                } else {
                    rgba(color::TRANSPARENT)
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
                            .text_color(if active {
                                rgba(shell.palette.brand)
                            } else {
                                rgba(shell.palette.text_primary)
                            })
                            .child(option.label.clone()),
                    );
                    if !option.desc.is_empty() {
                        main = main.child(
                            div()
                                .text_size(px(font::XS))
                                .line_height(relative(font::LH_TIGHT))
                                .text_color(rgba(shell.palette.text_tertiary))
                                .truncate()
                                .child(option.desc.clone()),
                        );
                    }
                    main
                })
                .child(if selected {
                    Icon::new(IconName::Check)
                        .size(px(size::ICON_SM))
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
    let panel = if above {
        div().absolute().bottom_full().mb(px(spacing::N4))
    } else {
        div().absolute().top_full().mt(px(spacing::N4))
    };
    let panel = if right_aligned {
        panel.right_0()
    } else {
        panel.left_0()
    };
    let panel = panel
        .id(SharedString::from(format!("select-panel-{id}")))
        .w_full()
        .min_w(px(180.))
        .max_w(px(380.))
        .p(px(spacing::N6))
        .max_h(px(280.))
        .overflow_y_scroll()
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .rounded(px(radius::MD))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(spacing::N4))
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
                    el.opacity(delta)
                } else {
                    el.opacity(1.0 - delta)
                }
            },
        );
    let key = id;
    div()
        .relative()
        .w_full()
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .on_children_prepainted({
            let weak_shell = weak_shell.clone();
            move |bounds, window, cx| {
                let Some(trigger) = bounds.first() else {
                    return;
                };
                // 预留面板最大高度，空间不足时向上展开。
                let above = trigger.bottom() + px(284.) > window.viewport_size().height;
                let right_aligned = trigger.right() + px(220.) > window.viewport_size().width;
                let key = key.clone();
                weak_shell
                    .update(cx, |this, cx| {
                        if this.select_above.get(&key).copied() == Some(above)
                            && this.select_right_aligned.get(&key).copied() == Some(right_aligned)
                        {
                            return;
                        }
                        this.select_above.insert(key.clone(), above);
                        this.select_right_aligned.insert(key, right_aligned);
                        cx.notify();
                    })
                    .ok();
            }
        })
        .child(button)
        .child(deferred(panel))
        .into_any_element()
}
