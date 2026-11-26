//! 进度条：单段与分段叠加两种形态。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

pub(crate) struct ProgressBar {
    pub percent: f32,
    pub height: f32,
    pub fill: u32,
    pub track: Option<u32>,
}

pub(crate) fn progress_bar(shell: &Shell, spec: ProgressBar) -> AnyElement {
    div()
        .flex_1()
        .min_w(px(0.))
        .h(px(spec.height))
        .rounded(px(radius::XS))
        .bg(rgba(spec.track.unwrap_or(shell.palette.surface_hover)))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative((spec.percent / 100.0).clamp(0.0, 1.0)))
                .rounded(px(radius::XS))
                .bg(rgba(spec.fill)),
        )
        .into_any_element()
}

pub(crate) struct ProgressSegment {
    pub percent: f32,
    pub color: u32,
}

pub(crate) fn stacked_progress_bar(
    segments: Vec<ProgressSegment>,
    height: f32,
    track: u32,
) -> AnyElement {
    let mut bar = div()
        .relative()
        .h(px(height))
        .w_full()
        .rounded(px(radius::XS))
        .overflow_hidden()
        .bg(rgba(track));
    let count = segments.len();
    let mut left = 0.0_f32;
    for (index, segment) in segments.into_iter().enumerate() {
        let percent = segment.percent.clamp(0.0, 1.0);
        let mut fill = div()
            .absolute()
            .top_0()
            .left(relative(left))
            .h_full()
            .w(relative(percent))
            .bg(rgba(segment.color));
        if index == 0 {
            fill = fill.rounded_l(px(radius::XS));
        }
        if index + 1 == count {
            fill = fill.rounded_r(px(radius::XS));
        }
        bar = bar.child(fill);
        left += percent;
    }
    bar.into_any_element()
}
