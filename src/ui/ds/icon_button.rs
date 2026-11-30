//! 图标按钮：Base Button 负责焦点与激活，外观按语义 tone 统一。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::Button as BaseButton;
use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::ds::hover::{self, HoverStyle};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::theme::{color, radius, size};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IconButtonTone {
    Neutral,
    Brand,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub(crate) struct IconButton {
    id: ElementId,
    icon: IconName,
    tone: IconButtonTone,
    active: bool,
    size: f32,
    tooltip: Option<SharedString>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl IconButton {
    pub(crate) fn new(id: impl Into<ElementId>, icon: IconName) -> Self {
        Self {
            id: id.into(),
            icon,
            tone: IconButtonTone::Neutral,
            active: false,
            size: size::ICON_BOX_MD,
            tooltip: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn tone(mut self, tone: IconButtonTone) -> Self {
        self.tone = tone;
        self
    }

    pub(crate) fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub(crate) fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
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

impl Styled for IconButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = match (self.tone, self.active) {
            (IconButtonTone::Brand, true) => HoverStyle::icon_brand(true, cx),
            (IconButtonTone::Neutral, true) => HoverStyle::icon_neutral(true, cx),
            (IconButtonTone::Brand, false) => HoverStyle::icon_brand(false, cx),
            (IconButtonTone::Neutral, false) => HoverStyle::icon_neutral(false, cx),
        };
        let (hovered, _) = hover::status(self.id.clone(), cx);
        let (bg, _) = style.bg.unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
        let (fg, hover_fg) = style.fg.unwrap_or((color::TRANSPARENT, color::TRANSPARENT));
        let id = self.id.clone();
        let icon = self.icon;
        let icon_size = self.size;
        let mut button = hover::track(
            BaseButton::new(id.clone())
                .flex()
                .items_center()
                .justify_center()
                .size(px(icon_size))
                .flex_none()
                .rounded(px(radius::SM))
                .bg(rgba(bg))
                .text_color(rgba(if hovered { hover_fg } else { fg }))
                .active(|style| style.opacity(0.85))
                .focus_visible(move |style| style.border_color(rgba(hover_fg)))
                .child(hover::fx(id.clone(), style, cx))
                .child(Icon::new(icon).size(px(size::ICON_SM))),
            id.clone(),
            cx,
        );
        if let Some(tooltip) = self.tooltip {
            button = button.tip(tooltip);
        }
        if let Some(handler) = self.on_click {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }
        button = button.cursor_pointer();
        hover::animate(button.refine_style(&self.style), id, style, cx)
    }
}
