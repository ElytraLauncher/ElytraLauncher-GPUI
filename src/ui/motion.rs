//! 交互原语：hover / focus / 过渡的统一封装。
//! GPUI 没有 CSS transition，所有补间都由状态表 + 帧动画显式驱动。

use std::time::Duration;

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

#[derive(Clone, Copy, Default)]
pub(crate) struct HoverState {
    pub hovered: bool,
    pub key: u64,
}

/// hover 外观配置：背景与边框各自支持常态/hover 两组颜色。
pub(crate) struct HoverConfig {
    pub bg: Option<(u32, u32)>,
    pub border: Option<(u32, u32)>,
    pub fg: Option<(u32, u32)>,
    pub radius: f32,
}

impl HoverConfig {
    pub fn new() -> Self {
        Self {
            bg: None,
            border: None,
            fg: None,
            radius: 0.0,
        }
    }

    pub fn bg(mut self, base: u32, hover: u32) -> Self {
        self.bg = Some((base, hover));
        self
    }

    pub fn border(mut self, base: u32, hover: u32) -> Self {
        self.border = Some((base, hover));
        self
    }

    pub fn fg(mut self, base: u32, hover: u32) -> Self {
        self.fg = Some((base, hover));
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl Default for HoverConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl Shell {
    /// 带 hover 背景/边框过渡的容器；调用方在其后继续 `.child(...)`。
    pub(crate) fn hoverable(
        &self,
        id: impl Into<SharedString>,
        config: HoverConfig,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let id = id.into();
        let state = self.hover_states.get(&id).copied().unwrap_or_default();
        let hovered = state.hovered;
        let key = state.key;
        let event_id = id.clone();

        let mut root =
            div()
                .relative()
                .id(id)
                .on_hover(cx.listener(move |this, is_hovered: &bool, _, cx| {
                    let entry = this.hover_states.entry(event_id.clone()).or_default();
                    if entry.hovered != *is_hovered {
                        entry.hovered = *is_hovered;
                        entry.key += 1;
                        cx.notify();
                    }
                }));

        if let Some((base, hover)) = config.fg {
            root = root.text_color(rgba(if hovered { hover } else { base }));
        }

        if let Some((base, hover)) = config.bg {
            root = root.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .rounded(px(config.radius))
                    .cursor_pointer()
                    .bg(rgba(base))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .rounded(px(config.radius))
                            .bg(rgba(hover))
                            .with_animation(
                                SharedString::from(format!("hover-bg-{key}")),
                                Animation::new(motion::FAST).with_easing(motion::ease),
                                move |el, delta| {
                                    let opacity = if key == 0 {
                                        0.0
                                    } else if hovered {
                                        delta
                                    } else {
                                        1.0 - delta
                                    };
                                    el.opacity(opacity)
                                },
                            ),
                    ),
            );
        }

        if let Some((base, hover)) = config.border {
            root = root.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .rounded(px(config.radius))
                    .border_1()
                    .border_color(rgba(base))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .rounded(px(config.radius))
                            .border_1()
                            .border_color(rgba(hover))
                            .with_animation(
                                SharedString::from(format!("hover-border-{key}")),
                                Animation::new(motion::FAST).with_easing(motion::ease),
                                move |el, delta| {
                                    let opacity = if key == 0 {
                                        0.0
                                    } else if hovered {
                                        delta
                                    } else {
                                        1.0 - delta
                                    };
                                    el.opacity(opacity)
                                },
                            ),
                    ),
            );
        }

        root
    }

    /// 下划线焦点态：灰色底线 + 品牌色覆盖层透明度过渡。
    pub(crate) fn focus_line(
        &self,
        focused: bool,
        key: u64,
        idle: u32,
        active: u32,
    ) -> impl IntoElement {
        div()
            .relative()
            .h(px(2.))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .bg(rgba(idle)),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .bg(rgba(active))
                    .with_animation(
                        SharedString::from(format!("focus-line-{key}")),
                        Animation::new(motion::NORMAL).with_easing(motion::ease),
                        move |el, delta| {
                            let opacity = if key == 0 {
                                0.0
                            } else if focused {
                                delta
                            } else {
                                1.0 - delta
                            };
                            el.opacity(opacity)
                        },
                    ),
            )
    }

    /// 页面/标签切换：淡入并上移 6px，避免内容硬切。
    /// 动画直接作用在被传入元素上，不额外插入布局节点。
    pub(crate) fn switch_in(
        &self,
        id: impl Into<SharedString>,
        element: impl Styled + IntoElement + 'static,
    ) -> impl IntoElement {
        self.switch_in_axis(id, element, 0.0, 6.0)
    }

    /// 左右切换：from_left=true 时新内容从左侧滑入，否则从右侧滑入。
    pub(crate) fn switch_in_horizontal(
        &self,
        id: impl Into<SharedString>,
        element: impl Styled + IntoElement + 'static,
        from_left: bool,
    ) -> impl IntoElement {
        self.switch_in_axis(id, element, if from_left { -12.0 } else { 12.0 }, 0.0)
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
