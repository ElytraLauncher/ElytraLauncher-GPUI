//! 输入框：Base 负责编辑、IME 与选择，这里只提供外框、清除和密码显隐。

use gpui_kit::assets::IconName;
use gpui_kit::base::InputBase;
use gpui_kit::base::input::{Input as BaseInput, InputEditorStyle, Textarea as BaseTextarea};
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::ds::hover::{self, HoverStyle};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::surface::Surface;
use crate::ui::theme::{ElytraTheme, color, font, radius, size, spacing};

pub(crate) use gpui_kit::base::input::{InputEvent, InputState, TextareaState};

fn editor_style(cx: &App) -> InputEditorStyle {
    let palette = ElytraTheme::global(cx).palette;

    InputEditorStyle {
        foreground: rgba(palette.text_primary).into(),
        muted_foreground: rgba(palette.text_tertiary).into(),
        background: rgba(palette.surface_card).into(),
        border: rgba(palette.border_default).into(),
        selection: rgba(palette.brand_bg).into(),
        caret: rgba(palette.brand).into(),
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
        let palette = ElytraTheme::global(cx).palette;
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
            .gap(px(spacing::N4))
            .text_size(px(font::SM))
            .text_color(rgba(palette.text_primary))
            .styles(|styles| styles.focused(|style| style.border_color(rgba(palette.brand))));
        if framed {
            frame = frame.rounded(px(radius::MD));
            if self.appearance {
                frame = frame.bg(rgba(palette.surface_card)).px(px(spacing::N8));
            }
            if self.bordered {
                frame = frame.border_1().border_color(if focused {
                    rgba(palette.brand)
                } else {
                    rgba(palette.border_default)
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
            let id = ("ds-input-clear", state.entity_id());
            let style = HoverStyle::icon_neutral(false, cx);
            let (hovered, _) = hover::status(id, cx);
            let (_, hover_fg) = style.fg.unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
            frame = frame.child(
                hover::root(id, style, cx)
                    .flex_shrink_0()
                    .size(px(size::ICON_MD))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius::XS))
                    .cursor_pointer()
                    .text_color(rgba(if hovered {
                        hover_fg
                    } else {
                        palette.text_tertiary
                    }))
                    .on_click(move |_, window, cx| {
                        clear.update(cx, |state, cx| state.set_value("", window, cx));
                    })
                    .child(Icon::new(IconName::X).size(px(size::ICON_XS))),
            );
        }

        if self.mask_toggle {
            let toggle = state.clone();
            let icon = if masked {
                IconName::Eye
            } else {
                IconName::EyeOff
            };
            let id = ("ds-input-mask", state.entity_id());
            let style = HoverStyle::icon_neutral(false, cx);
            let (hovered, _) = hover::status(id, cx);
            let (_, hover_fg) = style.fg.unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
            frame = frame.child(
                hover::root(id, style, cx)
                    .flex_shrink_0()
                    .size(px(size::ICON_MD))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius::XS))
                    .cursor_pointer()
                    .text_color(rgba(if hovered {
                        hover_fg
                    } else {
                        palette.text_tertiary
                    }))
                    .on_click(move |_, window, cx| {
                        toggle.update(cx, |state, cx| state.toggle_masked(window, cx));
                    })
                    .child(Icon::new(icon).size(px(size::ICON_XS))),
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
        let palette = ElytraTheme::global(cx).palette;
        let style = editor_style(cx);
        let disabled = self.disabled;

        self.state.update(cx, |state, cx| {
            state.set_editor_style(style);
            state.set_disabled(disabled, cx);
        });

        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let state = self.state.clone();
        let editor = div()
            .size_full()
            .text_size(px(font::SM))
            .child(BaseTextarea::new(&state));
        let framed = self.appearance;

        let mut frame = InputBase::new(("ds-textarea", state.entity_id()))
            .semantic_owner(state.entity_id())
            .focused(focused)
            .disabled(self.disabled)
            .text_size(px(font::SM))
            .flex_col()
            .size_full();

        if framed {
            frame = frame
                .rounded(px(radius::MD))
                .p(px(spacing::N8))
                .styles(|styles| styles.focused(|style| style.border_color(rgba(palette.brand))));
            if self.appearance {
                frame = frame.bg(rgba(palette.surface_card));
            }
            if self.bordered {
                frame = frame.border_1().border_color(if focused {
                    rgba(palette.brand)
                } else {
                    rgba(palette.border_default)
                });
            }
        }

        frame.child(editor)
    }
}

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
