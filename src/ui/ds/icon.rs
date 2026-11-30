//! 图标：只负责给资产里的 Lucide SVG 套尺寸与颜色。

pub(crate) use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::ui::ds::text::TextTone;
use crate::ui::theme::ElytraTheme;

#[derive(IntoElement)]
pub(crate) struct Icon {
    name: IconName,
    size: Option<Pixels>,
    color: Option<Hsla>,
    tone: Option<TextTone>,
    rotation: Option<Radians>,
    style: StyleRefinement,
}

impl Icon {
    pub(crate) fn new(name: IconName) -> Self {
        Self {
            name,
            size: None,
            color: None,
            tone: None,
            rotation: None,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn size(mut self, size: Pixels) -> Self {
        self.size = Some(size);
        self
    }

    pub(crate) fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub(crate) fn tone(mut self, tone: TextTone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub(crate) fn rotate(mut self, radians: impl Into<Radians>) -> Self {
        self.rotation = Some(radians.into());
        self
    }
}

impl Styled for Icon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text_style = window.text_style();
        let size = self
            .size
            .unwrap_or_else(|| text_style.font_size.to_pixels(window.rem_size()));
        let color = self.color.unwrap_or_else(|| {
            self.tone
                .map(|tone| rgba(tone.color(&ElytraTheme::global(cx).palette)).into())
                .unwrap_or(text_style.color)
        });

        let mut icon = svg();
        *icon.style() = self.style;
        let icon = icon
            .path(self.name.path())
            .flex_shrink_0()
            .size(size)
            .text_color(color);

        match self.rotation {
            Some(rotation) => icon.with_transformation(Transformation::rotate(rotation)),
            None => icon,
        }
    }
}
