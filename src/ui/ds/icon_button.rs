//! 图标按钮：Base Button 负责焦点与激活，外观按语义 tone 统一。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::Button as BaseButton;
use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::ds::icon::Icon;
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::theme::{ElytraTheme, color, radius, size};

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
        let palette = ElytraTheme::global(cx).palette;
        let (fg, hover_bg, hover_fg) = match (self.tone, self.active) {
            (_, true) => (palette.brand, palette.brand_bg, palette.brand),
            (IconButtonTone::Brand, false) => {
                (palette.text_tertiary, palette.brand_bg, palette.brand)
            }
            (IconButtonTone::Neutral, false) => (
                palette.text_tertiary,
                palette.surface_hover,
                palette.text_primary,
            ),
        };
        let bg = if self.active {
            palette.brand_bg
        } else {
            color::TRANSPARENT
        };
        let mut button = BaseButton::new(self.id)
            .flex()
            .items_center()
            .justify_center()
            .size(px(self.size))
            .flex_none()
            .rounded(px(radius::SM))
            .bg(rgba(bg))
            .text_color(rgba(fg))
            .hover(move |style| style.bg(rgba(hover_bg)).text_color(rgba(hover_fg)))
            .active(|style| style.opacity(0.85))
            .focus_visible(|style| style.border_color(rgba(palette.brand)))
            .child(Icon::new(self.icon).size(px(size::ICON_SM)));
        if let Some(tooltip) = self.tooltip {
            button = button.tip(tooltip);
        }
        if let Some(handler) = self.on_click {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }
        button = button.cursor_pointer();
        button.refine_style(&self.style)
    }
}
