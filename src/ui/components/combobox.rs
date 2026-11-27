//! 搜索选择弹层：触发器内可含搜索框，面板统一负责锚定、翻转和滚动隔离。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::Input;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

/// 可搜索选择项：value 写入业务状态，label 显示并回填输入框，desc 显示在右侧。
#[derive(Clone)]
pub(crate) struct SearchOption {
    pub value: String,
    pub label: String,
    pub desc: String,
}

pub(crate) type SearchAction = Rc<dyn Fn(&mut Shell, &mut Context<Shell>)>;
pub(crate) type SearchPick = Rc<dyn Fn(String, &mut Shell, &mut Context<Shell>)>;

pub(crate) struct SearchSelect {
    pub id: SharedString,
    pub input: Entity<gpui_kit::component::input::InputState>,
    pub open: bool,
    pub closing: bool,
    pub options: Vec<SearchOption>,
    pub selected: Option<String>,
    pub allow_custom: bool,
    pub on_open: SearchAction,
    pub on_close: SearchAction,
    pub on_pick: SearchPick,
}

/// 搜索选择：搜索框 + 结果浮层。空输入展示全部候选，输入后按 label/value 过滤。
pub(crate) fn search_select(
    shell: &Shell,
    select: SearchSelect,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let SearchSelect {
        id,
        input,
        open,
        closing,
        options,
        selected,
        allow_custom,
        on_open,
        on_close,
        on_pick,
    } = select;
    let selected = selected.as_deref();
    let query = input.read(cx).value().trim().to_lowercase();
    let selected_label = selected.and_then(|value| {
        options
            .iter()
            .find(|option| option.value == value)
            .map(|option| option.label.to_lowercase())
    });
    let filter = if query.is_empty() || Some(&query) == selected_label.as_ref() {
        String::new()
    } else {
        query
    };
    let filtered: Vec<(usize, SearchOption)> = options
        .iter()
        .enumerate()
        .filter(|(_, option)| {
            filter.is_empty()
                || option.label.to_lowercase().contains(&filter)
                || option.value.to_lowercase().contains(&filter)
        })
        .take(if filter.is_empty() { 200 } else { 50 })
        .map(|(index, option)| (index, option.clone()))
        .collect();
    let highlighted = shell.select_highlight.get(&id).copied().unwrap_or(0);
    let pick_for_key = on_pick.clone();
    let options_for_key = options.clone();
    let input_for_key = input.clone();
    let close_for_key = on_close.clone();
    let open_for_key = on_open.clone();
    let close_mouse = on_close.clone();
    let open_mouse = on_open.clone();
    let id_mouse = id.clone();
    let id_key = id.clone();

    let trigger = div()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .h(px(size::INPUT_H))
        .px(px(spacing::N10))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(if open {
            shell.palette.brand
        } else {
            shell.palette.border_default
        }))
        .bg(rgba(shell.palette.surface_page))
        .hover(|style| style.border_color(rgba(shell.palette.brand)))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                if open {
                    close_mouse(this, cx);
                } else {
                    this.select_highlight.insert(id_mouse.clone(), 0);
                    open_mouse(this, cx);
                }
            }),
        )
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            let key = event.keystroke.key.as_str();
            if key == "escape" {
                cx.stop_propagation();
                close_for_key(this, cx);
                return;
            }
            if key != "down" && key != "up" && key != "enter" {
                return;
            }
            cx.stop_propagation();
            if !open {
                this.select_highlight.insert(id_key.clone(), 0);
                open_for_key(this, cx);
                return;
            }
            if options_for_key.is_empty() {
                return;
            }
            let current = this.select_highlight.get(&id_key).copied().unwrap_or(0);
            if key == "enter" {
                if let Some(option) = options_for_key.get(current) {
                    input_for_key
                        .update(cx, |state, cx| state.set_value(&option.label, window, cx));
                    pick_for_key(option.value.clone(), this, cx);
                }
                return;
            }
            let len = options_for_key.len();
            let next = if key == "down" {
                (current + 1) % len
            } else {
                (current + len - 1) % len
            };
            this.select_highlight.insert(id_key.clone(), next);
            cx.notify();
        }))
        .child(
            Icon::new(IconName::Search)
                .size(px(size::ICON_SM))
                .text_color(rgba(if open {
                    shell.palette.brand
                } else {
                    shell.palette.text_tertiary
                })),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(Input::new(&input).appearance(false).h(px(size::INPUT_H))),
        );

    let rows: Vec<AnyElement> = if filtered.is_empty() {
        vec![
            div()
                .px(px(spacing::N10))
                .py(px(spacing::N12))
                .text_size(px(font::SM))
                .text_color(rgba(shell.palette.text_tertiary))
                .child(t!("tools.search.empty").to_string())
                .into_any_element(),
        ]
    } else {
        filtered
            .into_iter()
            .map(|(index, option)| {
                let pick = on_pick.clone();
                let input = input.clone();
                let label = option.label.clone();
                let active = option.value == selected.unwrap_or_default() || highlighted == index;
                shell
                    .hoverable(
                        SharedString::from(format!("{id}-option-{index}")),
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
                    .gap(px(spacing::N8))
                    .px(px(spacing::N10))
                    .py(px(spacing::N6))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            input.update(cx, |state, cx| state.set_value(&label, window, cx));
                            pick(option.value.clone(), this, cx);
                        }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(font::BASE))
                            .text_color(rgba(shell.palette.text_primary))
                            .truncate()
                            .child(option.label),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(font::XS))
                            .text_color(rgba(shell.palette.text_tertiary))
                            .truncate()
                            .child(option.desc),
                    )
                    .into_any_element()
            })
            .collect()
    };

    let show = open && (!allow_custom || !rows.is_empty());
    results_popup(shell, id, show, closing, trigger, rows, cx)
}

pub(crate) fn results_popup(
    shell: &Shell,
    id: SharedString,
    open: bool,
    closing: bool,
    trigger: impl IntoElement + 'static,
    rows: Vec<AnyElement>,
    cx: &mut Context<Shell>,
) -> AnyElement {
    if !open && !closing {
        return div().relative().w_full().child(trigger).into_any_element();
    }

    let above = shell.select_above.get(&id).copied().unwrap_or(false);
    let weak_shell = cx.entity().downgrade();
    let panel = if above {
        div().absolute().bottom_full().mb(px(spacing::N4))
    } else {
        div().absolute().top_full().mt(px(spacing::N4))
    };
    let panel = panel
        .id(SharedString::from(format!("combo-panel-{id}")))
        .left(px(0.))
        .right(px(0.))
        .max_h(px(288.))
        .overflow_y_scroll()
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .p(px(spacing::N4))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .rounded(px(radius::SM))
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(spacing::N2))
        .children(rows)
        .with_animation(
            SharedString::from(if open {
                format!("combo-pop-{id}")
            } else {
                format!("combo-pop-out-{id}")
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

    div()
        .relative()
        .w_full()
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .on_children_prepainted({
            let key = id;
            move |bounds, window, cx| {
                let Some(trigger) = bounds.first() else {
                    return;
                };
                let above = trigger.bottom() + px(244.) > window.viewport_size().height;
                let key = key.clone();
                weak_shell
                    .update(cx, |this, cx| {
                        if this.select_above.get(&key).copied() == Some(above) {
                            return;
                        }
                        this.select_above.insert(key, above);
                        cx.notify();
                    })
                    .ok();
            }
        })
        .child(trigger)
        .child(deferred(panel))
        .into_any_element()
}
