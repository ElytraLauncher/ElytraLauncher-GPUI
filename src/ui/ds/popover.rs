//! 受控浮层：Base Popover 负责开合行为，这里补上淡入淡出与延迟卸载。

use std::rc::Rc;

use gpui_kit::base::{Popover as BasePopover, Selectable};
use gpui_kit::*;

use crate::ui::theme::motion;

pub(crate) type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type ContentBuilder = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;

struct MotionState {
    open: bool,
    closing: bool,
    requested: bool,
    generation: u64,
}

#[derive(IntoElement)]
struct Trigger {
    child: AnyElement,
}

impl Selectable for Trigger {
    fn selected(self, _: bool) -> Self {
        self
    }

    fn is_selected(&self) -> bool {
        false
    }
}

impl RenderOnce for Trigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.child
    }
}

#[derive(IntoElement)]
pub(crate) struct Popover {
    id: ElementId,
    open: bool,
    on_open_change: Option<OpenHandler>,
    anchor: Anchor,
    offset: Pixels,
    track_focus: Option<FocusHandle>,
    open_fade: bool,
    trigger: AnyElement,
    content: Option<ContentBuilder>,
}

impl Popover {
    pub(crate) fn new(id: impl Into<ElementId>, trigger: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            open: false,
            on_open_change: None,
            anchor: Anchor::TopLeft,
            offset: px(0.),
            track_focus: None,
            open_fade: true,
            trigger: trigger.into_any_element(),
            content: None,
        }
    }

    pub(crate) fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub(crate) fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub(crate) fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = anchor.into();
        self
    }

    pub(crate) fn offset(mut self, offset: Pixels) -> Self {
        self.offset = offset;
        self
    }

    pub(crate) fn open_fade(mut self, enabled: bool) -> Self {
        self.open_fade = enabled;
        self
    }

    pub(crate) fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.track_focus = Some(focus.clone());
        self
    }

    pub(crate) fn content(
        mut self,
        content: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content = Some(Box::new(content));
        self
    }
}

fn start_close(
    state: &Entity<MotionState>,
    handler: &Option<OpenHandler>,
    parent_view: EntityId,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(generation) = state.update(cx, |state, cx| {
        if !state.open || state.closing {
            return None;
        }
        state.closing = true;
        state.generation += 1;
        cx.notify();
        Some(state.generation)
    }) else {
        return;
    };
    let state = state.clone();
    let handler = handler.clone();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor()
                .timer(crate::ui::theme::motion::FAST)
                .await;
            cx.update(|window, cx| {
                let finished = state.update(cx, |state, cx| {
                    if state.generation != generation || !state.closing {
                        return false;
                    }
                    state.open = false;
                    state.closing = false;
                    state.requested = false;
                    cx.notify();
                    true
                });
                if finished {
                    if let Some(handler) = handler.as_ref() {
                        handler(false, window, cx);
                    }
                    cx.notify(parent_view);
                }
            })
            .ok();
        })
        .detach();
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let parent_view = window.current_view();
        let state = window.use_keyed_state((self.id.clone(), "motion"), cx, |_, _| MotionState {
            open: self.open,
            closing: false,
            requested: self.open,
            generation: 0,
        });
        let requested = self.open;
        let (was_open, was_closing, was_requested) = {
            let snapshot = state.read(cx);
            (snapshot.open, snapshot.closing, snapshot.requested)
        };
        if requested != was_requested {
            state.update(cx, |state, cx| {
                state.requested = requested;
                if requested {
                    state.open = true;
                    state.closing = false;
                    state.generation += 1;
                }
                cx.notify();
            });
        }
        if !requested && was_open && !was_closing {
            start_close(&state, &self.on_open_change, parent_view, window, cx);
        }

        let snapshot = state.read(cx);
        let display_open = snapshot.open || snapshot.closing;
        let closing = snapshot.closing;
        let generation = snapshot.generation;
        let content = self.content;
        let _ = generation;
        let animation_id = (
            self.id.clone(),
            SharedString::from(if closing {
                "motion-close"
            } else {
                "motion-open"
            }),
        );
        let handler = self.on_open_change.clone();
        let open_fade = self.open_fade;
        let state_for_base = state.clone();

        let mut popover = BasePopover::new((self.id.clone(), "popover"))
            .anchor(self.anchor)
            .offset(self.offset)
            .open(display_open)
            .trigger(Trigger {
                child: self.trigger,
            })
            .on_open_change(move |open, window, cx| {
                if *open {
                    let changed = state_for_base.update(cx, |state, cx| {
                        if state.open && !state.closing && state.requested {
                            return false;
                        }
                        state.open = true;
                        state.closing = false;
                        state.requested = true;
                        state.generation += 1;
                        cx.notify();
                        true
                    });
                    if changed && let Some(handler) = handler.as_ref() {
                        handler(true, window, cx);
                    }
                } else {
                    start_close(&state_for_base, &handler, parent_view, window, cx);
                }
            });
        if let Some(focus) = self.track_focus.as_ref() {
            popover = popover.track_focus(focus);
        }
        if let Some(content) = content {
            popover = popover.content(move |_, window, cx| {
                let content = content(window, cx);
                let body = div().child(content);
                if !closing && !open_fade {
                    return body.into_any_element();
                }
                body.with_animation(
                    animation_id,
                    Animation::new(motion::FAST).with_easing(motion::ease),
                    move |el, delta| {
                        if closing {
                            el.opacity(1.0 - delta)
                        } else {
                            el.opacity(delta)
                        }
                    },
                )
                .into_any_element()
            });
        }
        popover
    }
}
