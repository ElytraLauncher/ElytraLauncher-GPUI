//! 竖向分隔线：只读取主题边框色。

use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::theme::ElytraTheme;

#[derive(IntoElement)]
pub(crate) struct Divider {
    style: StyleRefinement,
}

impl Divider {
    pub(crate) fn vertical() -> Self {
        Self {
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
        let divider = div()
            .w(px(1.))
            .self_stretch()
            .flex_none()
            .bg(rgba(palette.border_default));
        divider.refine_style(&self.style)
    }
}
