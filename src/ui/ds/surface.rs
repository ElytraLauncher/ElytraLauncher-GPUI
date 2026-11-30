//! 语义表面：页面/卡片底色的填充、边框与圆角。

use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, color, radius};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SurfaceTone {
    Page,
    Card,
    Outline,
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
        let bg = match self.tone {
            SurfaceTone::Page => palette.surface_page,
            SurfaceTone::Card => palette.surface_card,
            SurfaceTone::Outline => color::TRANSPARENT,
        };
        div()
            .bg(rgba(bg))
            .border_1()
            .border_color(rgba(palette.border_default))
            .rounded(px(radius::MD))
            .children(self.children)
            .refine_style(&self.style)
    }
}
