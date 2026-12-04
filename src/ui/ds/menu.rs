//! 下拉菜单：Base Popover 负责开合与关闭，菜单项由这里组合。

use std::rc::Rc;

use gpui_kit::base::Selectable;
use gpui_kit::*;

use crate::ui::ds::hover::{self, HoverStyle};
use crate::ui::ds::popover::Popover as AnimatedPopover;
use crate::ui::ds::surface::Surface;

use crate::ui::theme::{font, radius, spacing};

type MenuAction = Rc<dyn Fn(&mut Window, &mut App)>;
type KeyHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;
pub(crate) type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

const MENU_MIN_W: f32 = 160.0;
const MENU_MAX_W: f32 = 240.0;

pub(crate) struct MenuItem {
    label: SharedString,
    on_click: Option<MenuAction>,
}

impl MenuItem {
    pub(crate) fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            on_click: None,
        }
    }

    pub(crate) fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

struct MenuState {
    open: bool,
    highlight: usize,
}

#[derive(IntoElement)]
pub(crate) struct Menu {
    id: ElementId,
    trigger: AnyElement,
    items: Vec<MenuItem>,
    open: Option<bool>,
    on_open_change: Option<OpenHandler>,
}

impl Menu {
    pub(crate) fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub(crate) fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub(crate) fn new(
        id: impl Into<ElementId>,
        trigger: impl IntoElement,
        items: Vec<MenuItem>,
    ) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            items,
            open: None,
            on_open_change: None,
        }
    }
}

#[derive(IntoElement)]
struct Trigger {
    id: ElementId,
    child: AnyElement,
    open: bool,
    focus: FocusHandle,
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
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .track_focus(&self.focus)
            .tab_stop(true)
            .focusable()
            .child(self.child)
            .on_key_down(move |event, window, cx| (self.on_key)(event, window, cx))
    }
}

fn notify_open(handler: &Option<OpenHandler>, open: bool, window: &mut Window, cx: &mut App) {
    if let Some(handler) = handler.as_ref() {
        handler(open, window, cx);
    }
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let parent_view = window.current_view();
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| MenuState {
            open: false,
            highlight: 0,
        });
        let trigger_focus = window
            .use_keyed_state((self.id.clone(), "trigger-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();

        let controlled_open = self.open;
        let open = controlled_open.unwrap_or_else(|| state.read(cx).open);
        let open_handler = self.on_open_change;
        let items = Rc::new(self.items);
        let item_count = items.len();

        let key_state = state.clone();
        let key_items = items.clone();
        let key_open_handler = open_handler.clone();
        let key_handler = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
            let key = event.keystroke.key.as_str();
            let open = controlled_open.unwrap_or_else(|| key_state.read(cx).open);
            match key {
                "enter" | "space" => {
                    if open {
                        let index = key_state
                            .read(cx)
                            .highlight
                            .min(item_count.saturating_sub(1));
                        if let Some(action) =
                            key_items.get(index).and_then(|item| item.on_click.as_ref())
                        {
                            action(window, cx);
                        }
                        key_state.update(cx, |state, cx| {
                            state.open = false;
                            cx.notify();
                        });
                    } else {
                        key_state.update(cx, |state, cx| {
                            state.open = true;
                            state.highlight = 0;
                            cx.notify();
                        });
                        notify_open(&key_open_handler, true, window, cx);
                    }
                    cx.notify(parent_view);
                    cx.stop_propagation();
                }
                "down" => {
                    key_state.update(cx, |state, cx| {
                        state.open = true;
                        state.highlight = (state.highlight + 1).min(item_count.saturating_sub(1));
                        cx.notify();
                    });
                    notify_open(&key_open_handler, true, window, cx);
                    cx.notify(parent_view);
                    cx.stop_propagation();
                }
                "up" => {
                    key_state.update(cx, |state, cx| {
                        state.open = true;
                        state.highlight = state.highlight.saturating_sub(1);
                        cx.notify();
                    });
                    notify_open(&key_open_handler, true, window, cx);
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
            let items = items.clone();
            let state = state.clone();
            let id = self.id.clone();
            move |_: &mut Window, cx: &mut App| {
                let highlighted = state.read(cx).highlight;
                let rows = items.iter().enumerate().map(|(index, item)| {
                    let state = state.clone();
                    let label = item.label.clone();
                    let action = item.on_click.clone();
                    let id = id.clone();

                    let row_id = SharedString::from(format!("{id}-{index}"));
                    let mut hover_style = HoverStyle::menu_item(index == highlighted, cx);
                    hover_style.radius = radius::XS;
                    hover::root(row_id, hover_style, cx)
                        .text_size(px(font::SM))
                        .px(px(spacing::N10))
                        .py(px(spacing::N6))
                        .cursor_pointer()
                        .on_mouse_move({
                            let state = state.clone();
                            move |_, _, cx| {
                                state.update(cx, |state, cx| {
                                    if state.highlight != index {
                                        state.highlight = index;
                                        cx.notify();
                                    }
                                });
                                cx.notify(parent_view);
                            }
                        })
                        .on_click(move |_, window, cx| {
                            if let Some(action) = action.as_ref() {
                                action(window, cx);
                            }
                            state.update(cx, |state, cx| {
                                state.open = false;
                                cx.notify();
                            });
                            cx.notify(parent_view);
                        })
                        .child(label)
                });

                let list = div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N2))
                    .p(px(spacing::N4))
                    .children(rows);

                Surface::card()
                    .min_w(px(MENU_MIN_W))
                    .max_w(px(MENU_MAX_W))
                    .rounded(px(radius::SM))
                    .shadow_lg()
                    .child(list)
                    .into_any_element()
            }
        };

        let trigger = Trigger {
            id: self.id.clone(),
            child: self.trigger,
            open: false,
            focus: trigger_focus.clone(),
            on_key: Rc::new(key_handler),
        };

        let motion_handler = {
            let state = state.clone();
            let handler = open_handler.clone();
            move |open, window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.open = open;
                    if open {
                        state.highlight = 0;
                    }
                    cx.notify();
                });
                notify_open(&handler, open, window, cx);
            }
        };

        AnimatedPopover::new(self.id.clone(), trigger)
            .anchor(Anchor::TopLeft)
            .offset(px(spacing::N4))
            .open(open)
            .track_focus(&trigger_focus)
            .open_fade(false)
            .on_open_change(motion_handler)
            .content(content)
    }
}
