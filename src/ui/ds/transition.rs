//! 页面/标签过渡：淡入 + 位移；状态 ID 由调用方保证稳定。

use std::time::Duration;

use gpui_kit::*;

use crate::ui::theme::motion;

pub(crate) fn switch_in(
    id: impl Into<SharedString>,
    element: impl Styled + IntoElement + 'static,
) -> impl IntoElement {
    switch_in_axis(id, element, 0.0, 6.0)
}

pub(crate) fn switch_in_axis(
    id: impl Into<SharedString>,
    element: impl Styled + IntoElement + 'static,
    dx: f32,
    dy: f32,
) -> impl IntoElement {
    element.with_animation(
        id.into(),
        Animation::new(motion::NORMAL).with_easing(motion::ease),
        move |el, delta| {
            el.opacity(delta)
                .relative()
                .left(px(dx * (1.0 - delta)))
                .top(px(dy * (1.0 - delta)))
        },
    )
}

pub(crate) fn fade(
    id: impl Into<SharedString>,
    duration: Duration,
    element: impl IntoElement + 'static,
) -> impl IntoElement {
    let id = id.into();
    div().child(element).with_animation(
        id,
        Animation::new(duration).with_easing(motion::ease),
        |el, delta| el.opacity(delta),
    )
}
