//! 可搜索选择：Base Popover 管理开合，输入框负责过滤，选项由这里组合。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{ElementExt as _, Selectable};
use gpui_kit::*;

use crate::ui::ds::hover::{self, HoverStyle};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::input::{Input, InputState};
use crate::ui::ds::popover::Popover as AnimatedPopover;
use crate::ui::ds::scroll::ScrollableElement as _;
use crate::ui::theme::{ElytraTheme, color, font, radius, size, spacing};

const LIST_MAX_H: f32 = 288.0;

#[derive(Clone)]
pub(crate) struct ComboboxOption {
    value: SharedString,
    label: SharedString,
    desc: SharedString,
}

impl ComboboxOption {
    pub(crate) fn new(
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        desc: impl Into<SharedString>,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            desc: desc.into(),
        }
    }
}

type PickHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type KeyHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;

struct ComboboxState {
    open: bool,
    highlight: usize,
}

struct Width {
    width: Pixels,
}

#[derive(IntoElement)]
pub(crate) struct Combobox {
    id: ElementId,
    input: Entity<InputState>,
    options: Vec<ComboboxOption>,
    selected: Option<SharedString>,
    allow_custom: bool,
    empty_label: SharedString,
    on_pick: Option<PickHandler>,
}

impl Combobox {
    pub(crate) fn new(
        id: impl Into<ElementId>,
        input: &Entity<InputState>,
        options: Vec<ComboboxOption>,
        selected: Option<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            input: input.clone(),
            options,
            selected,
            allow_custom: false,
            empty_label: SharedString::default(),
            on_pick: None,
        }
    }

    pub(crate) fn allow_custom(mut self, allow_custom: bool) -> Self {
        self.allow_custom = allow_custom;
        self
    }

    pub(crate) fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    pub(crate) fn on_pick(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }
}

#[derive(IntoElement)]
struct Trigger {
    id: ElementId,
    input: Entity<InputState>,
    open: bool,
    width: Entity<Width>,
    parent_view: EntityId,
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
        let width = self.width.clone();
        let parent_view = self.parent_view;
        let id = self.id.clone();
        let style = HoverStyle::input_frame(self.open, cx);
        let (hovered, _) = hover::status(id.clone(), cx);
        let (bg, _) = style.bg.unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
        let (border, hover_border) = style
            .border
            .unwrap_or((color::TRANSPARENT, color::TRANSPARENT));

        let trigger = hover::track(div().id(id.clone()), id.clone(), cx)
            .on_prepaint(move |bounds, _, cx| {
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
            })
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .h(px(size::INPUT_H))
            .px(px(spacing::N10))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(if hovered { hover_border } else { border }))
            .bg(rgba(bg))
            .child(hover::fx(id.clone(), style, cx))
            .child(
                Icon::new(IconName::Search)
                    .size(px(size::ICON_SM))
                    .text_color(rgba(if self.open {
                        palette.brand
                    } else {
                        palette.text_tertiary
                    })),
            )
            .child(
                div().flex_1().min_w(px(0.0)).child(
                    Input::new(&self.input)
                        .appearance(false)
                        .h(px(size::INPUT_H)),
                ),
            )
            .on_key_down(move |event, window, cx| (self.on_key)(event, window, cx));

        hover::animate(trigger, id, style, cx)
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let parent_view = window.current_view();
        let state = window.use_keyed_state((self.id.clone(), "state"), cx, |_, _| ComboboxState {
            open: false,
            highlight: 0,
        });
        let width = window.use_keyed_state((self.id.clone(), "width"), cx, |_, _| Width {
            width: px(size::PANEL_MD_W),
        });
        let input_focus = self.input.read(cx).focus_handle(cx).clone();
        let open = state.read(cx).open;

        let options = Rc::new(self.options);
        let selected = self.selected;
        let allow_custom = self.allow_custom;
        let empty_label = self.empty_label;
        let on_pick = self.on_pick;
        let input = self.input;

        let key_state = state.clone();
        let key_input = input.clone();
        let key_options = options.clone();
        let key_on_pick = on_pick.clone();
        let key_selected = selected.clone();
        let key_handler = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
            let key = event.keystroke.key.as_str();
            let open = key_state.read(cx).open;
            match key {
                "escape" if open => {
                    key_state.update(cx, |state, cx| {
                        state.open = false;
                        cx.notify();
                    });
                    cx.notify(parent_view);
                    cx.stop_propagation();
                }
                "enter" | "down" | "up" => {
                    let indices = filtered_indices(
                        &key_options,
                        key_input.read(cx).value().as_ref(),
                        key_selected.as_deref(),
                    );
                    if !open {
                        key_state.update(cx, |state, cx| {
                            state.open = true;
                            state.highlight = 0;
                            cx.notify();
                        });
                        cx.notify(parent_view);
                        cx.stop_propagation();
                        return;
                    }
                    if indices.is_empty() {
                        return;
                    }
                    if key == "enter" {
                        let highlight = key_state
                            .read(cx)
                            .highlight
                            .min(indices.len().saturating_sub(1));
                        if let Some(option) = indices
                            .get(highlight)
                            .and_then(|index| key_options.get(*index))
                        {
                            key_input.update(cx, |state, cx| {
                                state.set_value(option.label.clone(), window, cx);
                            });
                            if let Some(handler) = key_on_pick.as_ref() {
                                handler(option.value.clone(), window, cx);
                            }
                            key_state.update(cx, |state, cx| {
                                state.open = false;
                                cx.notify();
                            });
                        }
                    } else {
                        let step = if key == "down" { 1isize } else { -1 };
                        key_state.update(cx, |state, cx| {
                            let len = indices.len() as isize;
                            state.highlight =
                                ((state.highlight as isize + step).rem_euclid(len)) as usize;
                            cx.notify();
                        });
                    }
                    cx.notify(parent_view);
                    cx.stop_propagation();
                }
                _ => {}
            }
        };

        let content = {
            let state = state.clone();
            let width = width.clone();
            let input = input.clone();
            let options = options.clone();
            let selected = selected.clone();
            let on_pick = on_pick.clone();
            let id = self.id.clone();
            move |_: &mut Window, cx: &mut App| {
                let indices = filtered_indices(
                    &options,
                    input.read(cx).value().as_ref(),
                    selected.as_deref(),
                );
                let highlighted = state.read(cx).highlight;
                let rows: Vec<AnyElement> = if indices.is_empty() {
                    if empty_label.is_empty() {
                        Vec::new()
                    } else {
                        vec![
                            div()
                                .px(px(spacing::N10))
                                .py(px(spacing::N12))
                                .text_size(px(font::SM))
                                .text_color(rgba(palette.text_tertiary))
                                .child(empty_label.clone())
                                .into_any_element(),
                        ]
                    }
                } else {
                    indices
                        .iter()
                        .enumerate()
                        .filter_map(|(position, index)| {
                            let option = options.get(*index)?;
                            Some((position, option))
                        })
                        .map(|(position, option)| {
                            let active = selected.as_deref() == Some(option.value.as_ref())
                                || highlighted == position;
                            let label = option.label.clone();
                            let click_label = label.clone();
                            let desc = option.desc.clone();
                            let value = option.value.clone();
                            let state = state.clone();
                            let input = input.clone();
                            let on_pick = on_pick.clone();
                            let id = id.clone();

                            div()
                                .id(SharedString::from(format!("{id}-{position}")))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(spacing::N8))
                                .px(px(spacing::N10))
                                .py(px(spacing::N6))
                                .rounded(px(radius::SM))
                                .cursor_pointer()
                                .bg(rgba(if active {
                                    palette.brand_bg
                                } else {
                                    color::TRANSPARENT
                                }))
                                .on_mouse_move({
                                    let state = state.clone();
                                    move |_, _, cx| {
                                        let changed = state.update(cx, |state, cx| {
                                            if state.highlight == position {
                                                false
                                            } else {
                                                state.highlight = position;
                                                cx.notify();
                                                true
                                            }
                                        });
                                        if changed {
                                            cx.notify(parent_view);
                                        }
                                    }
                                })
                                .on_click(move |_, window, cx| {
                                    input.update(cx, |state, cx| {
                                        state.set_value(click_label.clone(), window, cx);
                                    });
                                    if let Some(handler) = on_pick.as_ref() {
                                        handler(value.clone(), window, cx);
                                    }
                                    state.update(cx, |state, cx| {
                                        state.open = false;
                                        cx.notify();
                                    });
                                    cx.notify(parent_view);
                                })
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .text_size(px(font::BASE))
                                        .text_color(rgba(if active {
                                            palette.brand
                                        } else {
                                            palette.text_primary
                                        }))
                                        .truncate()
                                        .child(label),
                                )
                                .child(
                                    div()
                                        .flex_none()
                                        .text_size(px(font::XS))
                                        .text_color(rgba(palette.text_tertiary))
                                        .truncate()
                                        .child(desc),
                                )
                                .into_any_element()
                        })
                        .collect()
                };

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
            input: input.clone(),
            open: false,
            width: width.clone(),
            parent_view,
            on_key: Rc::new(key_handler),
        };

        let show = open
            && (!allow_custom
                || !filtered_indices(
                    &options,
                    input.read(cx).value().as_ref(),
                    selected.as_deref(),
                )
                .is_empty());

        let motion_handler = {
            let state = state.clone();
            let input = input.clone();
            move |open, window: &mut Window, cx: &mut App| {
                if open {
                    input.update(cx, |state, cx| state.select_all(window, cx));
                }
                state.update(cx, |state, cx| {
                    state.open = open;
                    if open {
                        state.highlight = 0;
                    }
                    cx.notify();
                });
            }
        };

        AnimatedPopover::new(self.id.clone(), trigger)
            .anchor(Anchor::TopLeft)
            .offset(px(spacing::N4))
            .open(show)
            .track_focus(&input_focus)
            .on_open_change(motion_handler)
            .content(content)
    }
}

fn filtered_indices(options: &[ComboboxOption], query: &str, selected: Option<&str>) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let selected_label = selected.and_then(|value| {
        options
            .iter()
            .find(|option| option.value.as_ref() == value)
            .map(|option| option.label.to_lowercase())
    });
    let filter = if query.is_empty() || Some(&query) == selected_label.as_ref() {
        ""
    } else {
        query.as_str()
    };
    options
        .iter()
        .enumerate()
        .filter(|(_, option)| {
            filter.is_empty()
                || option.label.to_lowercase().contains(filter)
                || option.value.to_lowercase().contains(filter)
        })
        .take(if filter.is_empty() { 200 } else { 50 })
        .map(|(index, _)| index)
        .collect()
}
