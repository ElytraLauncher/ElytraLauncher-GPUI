//! 按钮：Base `Button` 负责交互与可访问性，这里只定义视觉变体。

use std::rc::Rc;

use gpui_kit::base::Button as BaseButton;
use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::ds::hover::{self, HoverStyle};
use crate::ui::theme::{color, font, radius, size, spacing};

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
        let style = match self.tone {
            ButtonTone::Primary => HoverStyle::primary(cx),
            ButtonTone::Secondary => HoverStyle::secondary(cx),
        };
        let (hovered, _) = if self.disabled {
            (false, 0)
        } else {
            hover::status(self.id.clone(), cx)
        };
        let (bg, _) = style.bg.unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
        let (border, hover_border) = style
            .border
            .unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
        let (fg, hover_fg) = style.fg.unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
        let id = self.id.clone();

        let base = BaseButton::new(id.clone())
            .disabled(self.disabled)
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .h(px(size::BUTTON_H))
            .px(px(spacing::N14))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(if hovered { hover_border } else { border }))
            .bg(rgba(bg))
            .text_color(rgba(if hovered { hover_fg } else { fg }))
            .text_size(px(font::SM))
            .font_weight(FontWeight::MEDIUM)
            .active(|style| style.opacity(0.92))
            .focus_visible(move |style| style.border_color(rgba(hover_border)));

        let mut button = if self.disabled {
            base
        } else {
            hover::track(base, id.clone(), cx).child(hover::fx(id.clone(), style, cx))
        };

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

        hover::animate(button.refine_style(&self.style), id, style, cx)
    }
}
