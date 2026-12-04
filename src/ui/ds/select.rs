//! 下拉选择：Base Popover 负责开合、外部关闭和焦点，选项与触发器外观由这里组合。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{ElementExt as _, Selectable};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::ds::hover::{self, HoverStyle};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::popover::Popover as AnimatedPopover;
use crate::ui::ds::scroll::ScrollableElement as _;
use crate::ui::theme::{ElytraTheme, color, font, radius, size, spacing};

const LIST_MAX_H: f32 = 240.0;

#[derive(Clone)]
pub(crate) struct SelectOption {
    label: SharedString,
    desc: Option<SharedString>,
}

impl SelectOption {
    pub(crate) fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            desc: None,
        }
    }

    pub(crate) fn with_desc(label: impl Into<SharedString>, desc: impl Into<SharedString>) -> Self {
        let desc: SharedString = desc.into();
        Self {
            label: label.into(),
            desc: (!desc.is_empty()).then_some(desc),
        }
    }
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type KeyHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;

struct SelectState {
    open: bool,
    highlight: usize,
}

struct SelectWidth {
    width: Pixels,
}

#[derive(IntoElement)]
pub(crate) struct Select {
    id: ElementId,
    options: Vec<SelectOption>,
    selected: Option<usize>,
    placeholder: SharedString,
    on_select: Option<SelectHandler>,
}

impl Select {
    pub(crate) fn new(
        id: impl Into<ElementId>,
        options: Vec<SelectOption>,
        selected: Option<usize>,
    ) -> Self {
        Self {
            id: id.into(),
            options,
            selected,
            placeholder: SharedString::default(),
            on_select: None,
        }
    }

    pub(crate) fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub(crate) fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

#[derive(IntoElement)]
struct Trigger {
    id: ElementId,
    label: SharedString,
    open: bool,
    focus: FocusHandle,
    width: Entity<SelectWidth>,
    parent_view: EntityId,
    state: Entity<SelectState>,
    on_key: KeyHandler,
}

impl Selectable for Trigger {
    fn selected(mut self, selected: bool) -> Self {
        self.open = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.open
    }
}

impl RenderOnce for Trigger {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let id = self.id.clone();
        let style = HoverStyle::select_trigger(self.open, cx);
        let (hovered, _) = hover::status(id.clone(), cx);
        let (bg, _) = style.bg.unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
        let (border, hover_border) = style
            .border
            .unwrap_or((color::TRANSPARENT, color::TRANSPARENT));

        // 触发器滚出祖先裁剪区后，延迟渲染的菜单会停在窗口边缘；这里在布局后收起。
        let state = self.state.clone();
        let parent_view = self.parent_view;
        let visibility = canvas(
            move |bounds, window, cx| {
                if !state.read(cx).open || bounds.intersects(&window.content_mask().bounds) {
                    return;
                }
                state.update(cx, |state, cx| {
                    if state.open {
                        state.open = false;
                        cx.notify();
                    }
                });
                cx.notify(parent_view);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        let trigger = hover::track(div().id(id.clone()), id.clone(), cx)
            .relative()
            .track_focus(&self.focus)
            .tab_stop(true)
            .focusable()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(spacing::N8))
            .h(px(size::CONTROL_H))
            .px(px(spacing::N10))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(if hovered { hover_border } else { border }))
            .bg(rgba(bg))
            .text_size(px(font::BASE))
            .text_color(rgba(palette.text_primary))
            .cursor_pointer()
            .focus_visible(move |style| style.border_color(rgba(palette.brand)))
            .on_prepaint({
                let width = self.width.clone();
                let parent_view = self.parent_view;
                move |bounds, _, cx| {
                    let changed = width.update(cx, |state, cx| {
                        let next = bounds.size.width;
                        if state.width == next {
                            false
                        } else {
                            state.width = next;
                            cx.notify();
                            true
                        }
                    });
                    if changed {
                        cx.notify(parent_view);
                    }
                }
            })
            .on_key_down(move |event, window, cx| (self.on_key)(event, window, cx))
            .child(hover::fx(id.clone(), style, cx))
            .child(self.label)
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(font::SM))
                    .text_color(rgba(palette.text_tertiary)),
            )
            .child(visibility);

        hover::animate(trigger, id, style, cx)
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let parent_view = window.current_view();
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| SelectState {
            open: false,
            highlight: self.selected.unwrap_or(0),
        });
        let trigger_focus = window
            .use_keyed_state((self.id.clone(), "trigger-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        let width = window.use_keyed_state((self.id.clone(), "width"), cx, |_, _| SelectWidth {
            width: px(size::PANEL_MD_W),
        });

        let open = state.read(cx).open;
        let options = self.options;
        let selected = self.selected;
        let on_select = self.on_select;
        let label = selected
            .filter(|index| *index < options.len())
            .map(|index| options[index].label.clone())
            .unwrap_or_else(|| self.placeholder.clone());

        let key_state = state.clone();
        let key_on_select = on_select.clone();
        let key_len = options.len();
        let key_selected = selected;
        let key_handler = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
            let key = event.keystroke.key.as_str();
            let open = key_state.read(cx).open;
            match key {
                "enter" | "space" => {
                    if open {
                        let index = key_state.read(cx).highlight.min(key_len.saturating_sub(1));
                        if let Some(handler) = key_on_select.as_ref() {
                            handler(index, window, cx);
                        }
                        key_state.update(cx, |state, cx| {
                            state.open = false;
                            cx.notify();
                        });
                    } else {
                        key_state.update(cx, |state, cx| {
                            state.open = true;
                            state.highlight = key_selected.unwrap_or(0);
                            cx.notify();
                        });
                    }
                    cx.notify(parent_view);
                    cx.stop_propagation();
                }
                "down" => {
                    key_state.update(cx, |state, cx| {
                        state.open = true;
                        state.highlight = (state.highlight + 1).min(key_len.saturating_sub(1));
                        cx.notify();
                    });
                    cx.notify(parent_view);
                    cx.stop_propagation();
                }
                "up" => {
                    key_state.update(cx, |state, cx| {
                        state.open = true;
                        state.highlight = state.highlight.saturating_sub(1);
                        cx.notify();
                    });
                    cx.notify(parent_view);
                    cx.stop_propagation();
                }
                "escape" if open => {
                    key_state.update(cx, |state, cx| {
                        state.open = false;
                        cx.notify();
                    });
                    cx.notify(parent_view);
                    cx.stop_propagation();
                }
                _ => {}
            }
        };

        let content = {
            let state = state.clone();
            let width = width.clone();
            let id = self.id.clone();
            move |_: &mut Window, cx: &mut App| {
                let highlighted = state.read(cx).highlight;
                let rows = options.iter().enumerate().map(|(index, option)| {
                    let is_selected = selected == Some(index);
                    let active = index == highlighted;
                    let move_state = state.clone();
                    let click_state = state.clone();
                    let on_select = on_select.clone();
                    let label = option.label.clone();
                    let desc = option.desc.clone();
                    let id = id.clone();

                    let row_id = SharedString::from(format!("{id}-{index}"));
                    let mut hover_style = HoverStyle::menu_item(active, cx);
                    hover_style.radius = radius::SM;
                    hover::root(row_id, hover_style, cx)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(spacing::N8))
                        .px(px(spacing::N10))
                        .py(px(spacing::N8))
                        .cursor_pointer()
                        .on_mouse_move(move |_, _, cx| {
                            let changed = move_state.update(cx, |state, cx| {
                                if state.highlight == index {
                                    false
                                } else {
                                    state.highlight = index;
                                    cx.notify();
                                    true
                                }
                            });
                            if changed {
                                cx.notify(parent_view);
                            }
                        })
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = on_select.as_ref() {
                                handler(index, window, cx);
                            }
                            click_state.update(cx, |state, cx| {
                                state.open = false;
                                cx.notify();
                            });
                            cx.notify(parent_view);
                        })
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .min_w(px(0.0))
                                .child(
                                    div()
                                        .text_size(px(font::BASE))
                                        .font_weight(if is_selected {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .truncate()
                                        .child(label),
                                )
                                .when_some(desc, |el, desc| {
                                    el.child(
                                        div()
                                            .text_size(px(font::XS))
                                            .line_height(relative(font::LH_TIGHT))
                                            .text_color(rgba(palette.text_tertiary))
                                            .truncate()
                                            .child(desc),
                                    )
                                }),
                        )
                        .when(is_selected, |el| {
                            el.child(
                                Icon::new(IconName::Check)
                                    .size(px(font::SM))
                                    .text_color(rgba(palette.brand)),
                            )
                        })
                });

                let list = div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N2))
                    .p(px(spacing::N4))
                    .max_h(px(LIST_MAX_H))
                    .overflow_y_scrollbar()
                    .children(rows);

                let panel_width = width.read(cx).width.max(px(size::PANEL_MD_W));

                div()
                    .w(panel_width)
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .bg(rgba(palette.surface_card))
                    .shadow_lg()
                    .child(list)
                    .into_any_element()
            }
        };

        let trigger = Trigger {
            id: self.id.clone(),
            label,
            open: false,
            focus: trigger_focus.clone(),
            width: width.clone(),
            parent_view,
            state: state.clone(),
            on_key: Rc::new(key_handler),
        };

        let motion_handler = {
            let state = state.clone();
            move |open, _window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.open = open;
                    if open {
                        state.highlight = selected.unwrap_or(0);
                    }
                    cx.notify();
                });
            }
        };

        AnimatedPopover::new(self.id.clone(), trigger)
            .anchor(Anchor::TopLeft)
            .offset(px(spacing::N4))
            .open(open)
            .track_focus(&trigger_focus)
            .on_open_change(motion_handler)
            .content(content)
    }
}

/// 下拉选项回调（索引、Shell、上下文）。
pub(crate) type PickHandler = Rc<dyn Fn(usize, &mut Shell, &mut Context<Shell>)>;

/// 通用下拉：保留旧调用入口，内部仍由本模块的 `Select` 渲染。
pub(crate) fn drop_select(
    _shell: &Shell,
    id: impl Into<SharedString>,
    current: String,
    options: Vec<SelectOption>,
    on_pick: PickHandler,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let id: SharedString = id.into();
    let selected = options.iter().position(|option| option.label == current);
    let shell = cx.entity();

    Select::new(id, options, selected)
        .placeholder(current)
        .on_select(move |index, _window, cx| {
            shell.update(cx, |shell, cx| on_pick(index, shell, cx));
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::SelectOption;

    #[test]
    fn empty_description_is_single_line() {
        let option = SelectOption::with_desc("中文（简体）", "");
        assert!(option.desc.is_none());
        let option = SelectOption::with_desc("自动", "跟随系统");
        assert!(option.desc.is_some());
    }
}
