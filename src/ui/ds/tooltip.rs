//! 原生 GPUI tooltip：Base 只负责语义，气泡外观由这里统一。

use gpui_kit::base::Tooltip as BaseTooltip;
use gpui_kit::*;

use crate::ui::theme::spacing;

pub(crate) trait TooltipExt: StatefulInteractiveElement + Sized {
    fn tip(self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.tooltip(move |_, cx| cx.new(|_| Tooltip::new(text.clone())).into())
    }
}

impl<T: StatefulInteractiveElement + Sized> TooltipExt for T {}

pub(crate) struct Tooltip {
    text: SharedString,
}

impl Tooltip {
    pub(crate) fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = gpui_kit::base::Theme::global(cx);
        let colors = theme.tokens.colors;

        BaseTooltip::new("ds-tooltip")
            .px(px(spacing::N8))
            .py(px(spacing::N4))
            .rounded(theme.tokens.radius.sm)
            .bg(colors.surface)
            .border_1()
            .border_color(colors.border)
            .text_size(theme.tokens.typography.sm.size)
            .text_color(colors.surface_foreground)
            .child(self.text.clone())
    }
}
