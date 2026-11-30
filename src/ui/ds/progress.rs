//! 进度条：Base Progress 提供语义与可访问性，这里组合主题色段。

use gpui_kit::base::Progress as BaseProgress;
use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, Palette, radius};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProgressTone {
    Brand,
    Danger,
    Success,
}

#[derive(Clone, Copy)]
pub(crate) struct ProgressSegment {
    pub percent: f32,
    pub tone: ProgressTone,
}

impl ProgressTone {
    fn color(self, palette: &Palette) -> u32 {
        match self {
            ProgressTone::Brand => palette.brand,
            ProgressTone::Danger => palette.danger,
            ProgressTone::Success => palette.success,
        }
    }
}

#[derive(IntoElement)]
pub(crate) struct ProgressBar {
    id: ElementId,
    percent: f32,
    height: f32,
    tone: ProgressTone,
}

impl ProgressBar {
    pub(crate) fn new(id: impl Into<ElementId>, percent: f32, height: f32) -> Self {
        Self {
            id: id.into(),
            percent,
            height,
            tone: ProgressTone::Brand,
        }
    }

    pub(crate) fn tone(mut self, tone: ProgressTone) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let percent = self.percent.clamp(0.0, 100.0);
        BaseProgress::new(self.id)
            .value(percent)
            .w_full()
            .h(px(self.height))
            .rounded(px(radius::XS))
            .overflow_hidden()
            .bg(rgba(palette.surface_hover))
            .child(
                div()
                    .h_full()
                    .w(relative(percent / 100.0))
                    .rounded(px(radius::XS))
                    .bg(rgba(self.tone.color(&palette))),
            )
    }
}

#[derive(IntoElement)]
pub(crate) struct StackedProgress {
    id: ElementId,
    height: f32,
    segments: Vec<ProgressSegment>,
}

impl StackedProgress {
    pub(crate) fn new(
        id: impl Into<ElementId>,
        height: f32,
        segments: Vec<ProgressSegment>,
    ) -> Self {
        Self {
            id: id.into(),
            height,
            segments,
        }
    }
}

impl RenderOnce for StackedProgress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let total: f32 = self.segments.iter().map(|segment| segment.percent).sum();
        let mut bar = div()
            .relative()
            .h(px(self.height))
            .w_full()
            .rounded(px(radius::XS))
            .overflow_hidden()
            .bg(rgba(palette.border_default));
        let count = self.segments.len();
        let mut left = 0.0_f32;
        for (index, segment) in self.segments.iter().enumerate() {
            let percent = segment.percent.clamp(0.0, 1.0);
            let mut fill = div()
                .absolute()
                .top_0()
                .left(relative(left))
                .h_full()
                .w(relative(percent))
                .bg(rgba(segment.tone.color(&palette)));
            if index == 0 {
                fill = fill.rounded_l(px(radius::XS));
            }
            if index + 1 == count {
                fill = fill.rounded_r(px(radius::XS));
            }
            bar = bar.child(fill);
            left += percent;
        }
        BaseProgress::new(self.id)
            .value(total.clamp(0.0, 1.0) * 100.0)
            .w_full()
            .child(bar)
    }
}
