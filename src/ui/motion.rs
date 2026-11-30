//! 页面/标签过渡原语：opacity / offset 由状态表 + 帧动画显式驱动。

use std::time::Duration;

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

impl Shell {
    /// 页面/标签切换：淡入并上移 6px，避免内容硬切。
    /// 动画直接作用在被传入元素上，不额外插入布局节点。
    pub(crate) fn switch_in(
        &self,
        id: impl Into<SharedString>,
        element: impl Styled + IntoElement + 'static,
    ) -> impl IntoElement {
        self.switch_in_axis(id, element, 0.0, 6.0)
    }

    fn switch_in_axis(
        &self,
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

    /// 通用淡入过渡（首次挂载播放 0→1）。
    pub(crate) fn transition(
        &self,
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
}
