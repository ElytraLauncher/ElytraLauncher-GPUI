//! 语义文本：字号、颜色与行高从主题读取，页面只选择语义。

use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, Palette, font};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TextTone {
    Inherit,
    Primary,
    Secondary,
    Tertiary,
    Brand,
    Danger,
    Success,
    Warning,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TextSize {
    Xxs,
    Xs,
    Sm,
    Base,
    Md,
    Lg,
    Xxxl,
    Display,
}

impl TextSize {
    fn value(self) -> f32 {
        match self {
            TextSize::Xxs => font::XXS,
            TextSize::Xs => font::XS,
            TextSize::Sm => font::SM,
            TextSize::Base => font::BASE,
            TextSize::Md => font::MD,
            TextSize::Lg => font::LG,
            TextSize::Xxxl => font::XXXL,
            TextSize::Display => font::DISPLAY,
        }
    }
}

impl TextTone {
    pub(crate) fn color(self, palette: &Palette) -> u32 {
        match self {
            TextTone::Inherit | TextTone::Primary => palette.text_primary,
            TextTone::Secondary => palette.text_secondary,
            TextTone::Tertiary => palette.text_tertiary,
            TextTone::Brand => palette.brand,
            TextTone::Danger => palette.danger,
            TextTone::Success => palette.success,
            TextTone::Warning => palette.warning,
        }
    }
}

#[derive(IntoElement)]
pub(crate) struct Text {
    tone: TextTone,
    size: TextSize,
    line_height: Option<f32>,
    weight: Option<FontWeight>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Text {
    pub(crate) fn new(text: impl Into<SharedString>) -> Self {
        Self {
            tone: TextTone::Primary,
            size: TextSize::Base,
            line_height: None,
            weight: None,
            children: vec![text.into().into_any_element()],
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn tone(mut self, tone: TextTone) -> Self {
        self.tone = tone;
        self
    }

    pub(crate) fn size(mut self, size: TextSize) -> Self {
        self.size = size;
        self
    }

    pub(crate) fn line_height(mut self, line_height: f32) -> Self {
        self.line_height = Some(line_height);
        self
    }

    pub(crate) fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }
}

impl Styled for Text {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Text {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Text {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let mut text = div()
            .text_size(px(self.size.value()))
            .children(self.children);
        if self.tone == TextTone::Inherit {
            text = text.text_color(window.text_style().color);
        } else {
            text = text.text_color(rgba(self.tone.color(&palette)));
        }
        if let Some(line_height) = self.line_height {
            text = text.line_height(relative(line_height));
        }
        if let Some(weight) = self.weight {
            text = text.font_weight(weight);
        }
        text.refine_style(&self.style)
    }
}
