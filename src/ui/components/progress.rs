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
