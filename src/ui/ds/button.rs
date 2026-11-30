//! 按钮：Base `Button` 负责交互与可访问性，这里只定义视觉变体。

use std::rc::Rc;

use gpui_kit::base::Button as BaseButton;
use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, font, radius, size, spacing};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ButtonTone {
    Primary,
    Secondary,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub(crate) struct Button {
    id: ElementId,
    tone: ButtonTone,
    disabled: bool,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl Button {
    pub(crate) fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tone: ButtonTone::Secondary,
            disabled: false,
            label: None,
            children: Vec::new(),
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn primary(mut self) -> Self {
        self.tone = ButtonTone::Primary;
        self
    }

    pub(crate) fn secondary(mut self) -> Self {
        self.tone = ButtonTone::Secondary;
        self
    }

    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub(crate) fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let (bg, hover_bg, border, hover_border, fg, hover_fg) = match self.tone {
            ButtonTone::Primary => (
                palette.brand,
                palette.brand_dark,
                palette.brand,
                palette.brand_dark,
                palette.text_inverse,
                palette.text_inverse,
            ),
            ButtonTone::Secondary => (
                palette.surface_card,
                palette.surface_hover,
                palette.border_default,
                palette.brand,
                palette.text_secondary,
                palette.brand,
            ),
        };

        let mut button = BaseButton::new(self.id)
            .disabled(self.disabled)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .h(px(size::BUTTON_H))
            .px(px(spacing::N14))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(border))
            .bg(rgba(bg))
            .text_color(rgba(fg))
            .text_size(px(font::SM))
            .font_weight(FontWeight::MEDIUM)
            .hover(move |style| {
                style
                    .bg(rgba(hover_bg))
                    .border_color(rgba(hover_border))
                    .text_color(rgba(hover_fg))
            })
            .active(|style| style.opacity(0.92))
            .focus_visible(|style| style.border_color(rgba(palette.brand)));

        if self.disabled {
            button = button.opacity(0.5).cursor_not_allowed();
        } else {
            button = button.cursor_pointer();
        }

        if let Some(label) = self.label {
            button = button.child(label);
        }
        button = button.children(self.children);

        if let Some(handler) = self.on_click {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }

        button.refine_style(&self.style)
    }
}
