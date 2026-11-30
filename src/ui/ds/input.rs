//! 输入框：Base 负责编辑、IME 与选择，这里只提供外框、清除和密码显隐。

use gpui_kit::assets::IconName;
use gpui_kit::base::InputBase;
use gpui_kit::base::input::{Input as BaseInput, InputEditorStyle, Textarea as BaseTextarea};
use gpui_kit::*;

use crate::ui::ds::icon::Icon;

pub(crate) use gpui_kit::base::input::{InputEvent, InputState, TextareaState};

fn editor_style(cx: &App) -> InputEditorStyle {
    let theme = gpui_kit::base::Theme::global(cx);
    let colors = theme.tokens.colors;

    InputEditorStyle {
        foreground: colors.foreground,
        muted_foreground: colors.muted_foreground,
        background: colors.surface,
        border: colors.border,
        selection: colors.accent,
        caret: colors.primary,
        ..Default::default()
    }
}

#[derive(IntoElement)]
pub(crate) struct Input {
    state: Entity<InputState>,
    height: Option<DefiniteLength>,
    appearance: bool,
    bordered: bool,
    cleanable: bool,
    mask_toggle: bool,
    align: Option<TextAlign>,
    disabled: bool,
}

impl Input {
    pub(crate) fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            height: None,
            appearance: true,
            bordered: true,
            cleanable: false,
            mask_toggle: false,
            align: None,
            disabled: false,
        }
    }

    pub(crate) fn h(mut self, height: impl Into<DefiniteLength>) -> Self {
        self.height = Some(height.into());
        self
    }

    pub(crate) fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    pub(crate) fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }

    pub(crate) fn mask_toggle(mut self) -> Self {
        self.mask_toggle = true;
        self
    }

    pub(crate) fn text_align(mut self, align: TextAlign) -> Self {
        self.align = Some(align);
        self
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = gpui_kit::base::Theme::global(cx);
        let colors = theme.tokens.colors;
        let style = editor_style(cx);
        let align = self.align;
        let disabled = self.disabled;

        self.state.update(cx, |state, cx| {
            state.set_editor_style(style);
            if let Some(align) = align {
                state.set_text_align(align, cx);
            }
            state.set_disabled(disabled, cx);
        });

        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let empty = self.state.read(cx).value().is_empty();
        let masked = self.state.read(cx).presentation().is_masked();
        let state = self.state.clone();
        let framed = self.appearance;

        let mut frame = InputBase::new(("ds-input", state.entity_id()))
            .semantic_owner(state.entity_id())
            .focused(focused)
            .disabled(self.disabled)
            .flex()
            .size_full()
            .items_center()
            .gap(px(4.0))
            .text_size(theme.tokens.typography.sm.size)
            .text_color(colors.foreground)
            .styles(|styles| styles.focused(|style| style.border_color(colors.ring)));
        if framed {
            frame = frame.rounded(theme.tokens.radius.md);
            if self.appearance {
                frame = frame.bg(colors.surface).px(px(8.0));
            }
            if self.bordered {
                frame = frame.border_1().border_color(if focused {
                    colors.ring
                } else {
                    colors.border
                });
            }
        }

        frame = frame.child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .child(BaseInput::new(&state)),
        );

        if self.cleanable && !empty {
            let clear = state.clone();
            frame = frame.child(
                div()
                    .id(("ds-input-clear", state.entity_id()))
                    .flex_shrink_0()
                    .size(px(16.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.0))
                    .cursor_pointer()
                    .hover(move |style| style.bg(colors.muted))
                    .on_click(move |_, window, cx| {
                        clear.update(cx, |state, cx| state.set_value("", window, cx));
                    })
                    .child(
                        Icon::new(IconName::X)
                            .size(px(12.0))
                            .text_color(colors.muted_foreground),
                    ),
            );
        }

        if self.mask_toggle {
            let toggle = state.clone();
            let icon = if masked {
                IconName::Eye
            } else {
                IconName::EyeOff
            };
            frame = frame.child(
                div()
                    .id(("ds-input-mask", state.entity_id()))
                    .flex_shrink_0()
                    .size(px(16.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.0))
                    .cursor_pointer()
                    .hover(move |style| style.bg(colors.muted))
                    .on_click(move |_, window, cx| {
                        toggle.update(cx, |state, cx| state.toggle_masked(window, cx));
                    })
                    .child(
                        Icon::new(icon)
                            .size(px(12.0))
                            .text_color(colors.muted_foreground),
                    ),
            );
        }

        frame
    }
}

#[derive(IntoElement)]
pub(crate) struct Textarea {
    state: Entity<TextareaState>,
    appearance: bool,
    bordered: bool,
    disabled: bool,
}

impl Textarea {
    pub(crate) fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state: state.clone(),
            appearance: true,
            bordered: true,
            disabled: false,
        }
    }

    pub(crate) fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    pub(crate) fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = gpui_kit::base::Theme::global(cx);
        let colors = theme.tokens.colors;
        let style = editor_style(cx);
        let disabled = self.disabled;

        self.state.update(cx, |state, cx| {
            state.set_editor_style(style);
            state.set_disabled(disabled, cx);
        });

        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let state = self.state.clone();
        let editor = div().size_full().child(BaseTextarea::new(&state));
        let framed = self.appearance;

        let mut frame = InputBase::new(("ds-textarea", state.entity_id()))
            .semantic_owner(state.entity_id())
            .focused(focused)
            .disabled(self.disabled)
            .flex_col()
            .size_full();

        if framed {
            frame = frame
                .rounded(theme.tokens.radius.md)
                .p(px(8.0))
                .styles(|styles| styles.focused(|style| style.border_color(colors.ring)));
            if self.appearance {
                frame = frame.bg(colors.surface);
            }
            if self.bordered {
                frame = frame.border_1().border_color(if focused {
                    colors.ring
                } else {
                    colors.border
                });
            }
        }

        frame.child(editor)
    }
}
