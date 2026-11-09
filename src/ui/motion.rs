//! 交互原语：hover 背景覆盖层 + 统一补间。
//! GPUI 没有 CSS transition，hover 过渡必须由状态 + 帧动画显式驱动。

use gpui_kit::*;

use crate::app::Shell;
use crate::theme::*;

#[derive(Clone, Copy, Default)]
pub(crate) struct HoverState {
    pub hovered: bool,
    pub key: u64,
}

impl Shell {
    /// 带 hover 背景过渡的容器；调用方在其后继续 `.child(...)` 与布局方法。
    /// `base` 是常态背景，`hover` 是 hover 覆盖层颜色；覆盖层透明度按状态补间。
    pub(crate) fn hover_layer(
        &self,
        id: impl Into<SharedString> + Clone,
        base: u32,
        hover: u32,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let id = id.into();
        let state = self.hover_states.get(&id).copied().unwrap_or_default();
        let hovered = state.hovered;
        let key = state.key;
        let event_id = id.clone();

        div()
            .relative()
            .overflow_hidden()
            .bg(rgba(base))
            .id(id)
            .on_hover(cx.listener(move |this, is_hovered: &bool, _, cx| {
                let entry = this.hover_states.entry(event_id.clone()).or_default();
                if entry.hovered != *is_hovered {
                    entry.hovered = *is_hovered;
                    entry.key += 1;
                    cx.notify();
                }
            }))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .bg(rgba(hover))
                    .with_animation(
                        SharedString::from(format!("hover-{key}")),
                        Animation::new(motion::NORMAL).with_easing(motion::ease),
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
            )
    }
}
