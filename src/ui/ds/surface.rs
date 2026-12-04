//! 语义表面：页面/卡片底色的填充、边框与圆角。

use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::ds::hover::{self, HoverRoot, HoverStyle};
use crate::ui::theme::{ElytraTheme, color, radius};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SurfaceTone {
    Page,
    Card,
    Outline,
    Brand,
    Warning,
    Featured,
    Muted,
}

#[derive(IntoElement)]
pub(crate) struct Surface {
    tone: SurfaceTone,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Surface {
    pub(crate) fn page() -> Self {
        Self {
            tone: SurfaceTone::Page,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn card() -> Self {
        Self {
            tone: SurfaceTone::Card,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn outline() -> Self {
        Self {
            tone: SurfaceTone::Outline,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn brand() -> Self {
        Self {
            tone: SurfaceTone::Brand,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn warning() -> Self {
        Self {
            tone: SurfaceTone::Warning,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn featured_card() -> Self {
        Self {
            tone: SurfaceTone::Featured,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn muted() -> Self {
        Self {
            tone: SurfaceTone::Muted,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl ParentElement for Surface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Surface {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Surface {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let (bg, border) = match self.tone {
            SurfaceTone::Page => (palette.surface_page, palette.border_default),
            SurfaceTone::Card => (palette.surface_card, palette.border_default),
            SurfaceTone::Outline => (color::TRANSPARENT, palette.border_default),
            SurfaceTone::Brand => (palette.brand_bg, palette.brand),
            SurfaceTone::Warning => (palette.warning_bg, palette.warning),
            SurfaceTone::Featured => (palette.surface_card, palette.brand),
            SurfaceTone::Muted => (palette.surface_hover, color::TRANSPARENT),
        };
        div()
            .bg(rgba(bg))
            .border_1()
            .border_color(rgba(border))
            .rounded(px(radius::MD))
            .children(self.children)
            .refine_style(&self.style)
    }
}

pub(crate) fn interactive_card(id: impl Into<ElementId>, cx: &App) -> HoverRoot {
    hover::root(id, HoverStyle::card(cx), cx)
}

pub(crate) fn selectable_card(id: impl Into<ElementId>, active: bool, cx: &App) -> HoverRoot {
    hover::root(id, HoverStyle::selectable(active, cx), cx)
}

pub(crate) fn color_swatch(color: u32, size: f32, cx: &App) -> AnyElement {
    let palette = ElytraTheme::global(cx).palette;
    div()
        .size(px(size))
        .flex_none()
        .rounded(px(radius::XXS))
        .bg(rgba(color))
        .border_1()
        .border_color(rgba(palette.border_strong))
        .into_any_element()
}

pub(crate) fn page_container(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    let palette = ElytraTheme::global(cx).palette;
    div().id(id).bg(rgba(palette.surface_page))
}

pub(crate) fn card_container(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    let palette = ElytraTheme::global(cx).palette;
    div()
        .id(id)
        .bg(rgba(palette.surface_card))
        .border_r_1()
        .border_color(rgba(palette.border_default))
}

pub(crate) fn hover_row(id: impl Into<ElementId>, cx: &App) -> HoverRoot {
    hover::root(id, HoverStyle::row(cx), cx)
}

/// 主题边框色；页面层需要画分隔线时通过此入口取色，不直接读 `Palette`。
pub(crate) fn border_color(cx: &App) -> Rgba {
    rgba(ElytraTheme::global(cx).palette.border_default)
}
