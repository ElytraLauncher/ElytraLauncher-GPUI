//! 浮层面板：菜单/账号列表共用宽度档位、内边距、滚动与表面样式。

use gpui_kit::*;

use crate::ui::ds::scroll::ScrollableElement as _;
use crate::ui::ds::surface::Surface;
use crate::ui::theme::{radius, size, spacing};

#[derive(Clone, Copy)]
pub(crate) enum PanelSize {
    Sm,
    Md,
}

impl PanelSize {
    fn width(self) -> f32 {
        match self {
            PanelSize::Sm => size::PANEL_SM_W,
            PanelSize::Md => size::PANEL_MD_W,
        }
    }

    fn max_height(self) -> f32 {
        match self {
            PanelSize::Sm => 240.0,
            PanelSize::Md => 320.0,
        }
    }
}

#[derive(IntoElement)]
pub(crate) struct PopoverPanel {
    id: ElementId,
    size: PanelSize,
    max_height: Option<f32>,
    children: Vec<AnyElement>,
}

impl PopoverPanel {
    pub(crate) fn new(id: impl Into<ElementId>, size: PanelSize) -> Self {
        Self {
            id: id.into(),
            size,
            max_height: None,
            children: Vec::new(),
        }
    }

    pub(crate) fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }
}

impl ParentElement for PopoverPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PopoverPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let max_height = self.max_height.unwrap_or_else(|| self.size.max_height());
        Surface::card()
            .w(px(self.size.width()))
            .max_h(px(max_height))
            .rounded(px(radius::MD))
            .shadow_lg()
            .p(px(spacing::N4))
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .child(
                div()
                    .id(self.id)
                    .max_h(px(max_height))
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N2))
                    .children(self.children),
            )
    }
}
