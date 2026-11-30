//! 加载指示器：旋转 `Loader` 图标，不依赖组件库。

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::*;

#[derive(IntoElement)]
pub(crate) struct Spinner {
    size: Pixels,
}

impl Spinner {
    pub(crate) fn new() -> Self {
        Self { size: px(14.0) }
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        svg()
            .path(IconName::Loader.path())
            .size(self.size)
            .with_animation(
                "ds-spinner",
                Animation::new(Duration::from_millis(800))
                    .repeat()
                    .with_easing(ease_in_out),
                |icon, delta| icon.with_transformation(Transformation::rotate(percentage(delta))),
            )
    }
}
