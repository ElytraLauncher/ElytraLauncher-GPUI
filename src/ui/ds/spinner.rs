//! 加载指示器：旋转 `Loader` 图标，不依赖组件库。

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::ui::ds::text::TextTone;
use crate::ui::theme::ElytraTheme;

const DEFAULT_SIZE: f32 = 14.0;

#[derive(IntoElement)]
pub(crate) struct Spinner {
    size: Pixels,
    tone: Option<TextTone>,
}

impl Spinner {
    pub(crate) fn new() -> Self {
        Self {
            size: px(DEFAULT_SIZE),
            tone: None,
        }
    }

    pub(crate) fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn tone(mut self, tone: TextTone) -> Self {
        self.tone = Some(tone);
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self
            .tone
            .map(|tone| rgba(tone.color(&ElytraTheme::global(cx).palette)).into())
            .unwrap_or_else(|| window.text_style().color);
        svg()
            .path(IconName::Loader.path())
            .flex_shrink_0()
            .size(self.size)
            .text_color(color)
            .with_animation(
                "ds-spinner",
                Animation::new(Duration::from_millis(800))
                    .repeat()
                    .with_easing(ease_in_out),
                |icon, delta| icon.with_transformation(Transformation::rotate(percentage(delta))),
            )
    }
}
