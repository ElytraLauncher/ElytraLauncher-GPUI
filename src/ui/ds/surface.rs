//! 语义表面：页面底色的填充、边框与圆角。

use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, radius};

#[derive(IntoElement)]
pub(crate) struct Surface {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Surface {
    pub(crate) fn page() -> Self {
        Self {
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
        div()
            .bg(rgba(palette.surface_page))
            .border_1()
            .border_color(rgba(palette.border_default))
            .rounded(px(radius::MD))
            .children(self.children)
            .refine_style(&self.style)
    }
}
