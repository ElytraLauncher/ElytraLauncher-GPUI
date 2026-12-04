//! 分隔线：横竖两种方向，只读取主题边框色。

use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, size};

enum Axis {
    Horizontal,
    Vertical,
}

#[derive(IntoElement)]
pub(crate) struct Divider {
    axis: Axis,
    style: StyleRefinement,
}

impl Divider {
    pub(crate) fn horizontal() -> Self {
        Self {
            axis: Axis::Horizontal,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn vertical() -> Self {
        Self {
            axis: Axis::Vertical,
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for Divider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Divider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let divider = match self.axis {
            Axis::Horizontal => div().w_full().h(px(size::HAIRLINE)),
            Axis::Vertical => div().w(px(size::HAIRLINE)).self_stretch(),
        }
        .flex_none()
        .bg(rgba(palette.border_default));
        divider.refine_style(&self.style)
    }
}
