//! 滑条：Base 负责键盘、拖拽与取值，这里负责轨道、填充和滑块外观。

use gpui_kit::base::StyledExt as _;
use gpui_kit::base::slider::{Slider as BaseSlider, SliderIndicator, SliderThumb, SliderTrack};
use gpui_kit::*;

pub(crate) use gpui_kit::base::slider::{SliderEvent, SliderState, SliderValue};

const TRACK_H: f32 = 18.0;
const BAR_H: f32 = 4.0;
const THUMB: f32 = 14.0;

#[derive(IntoElement)]
pub(crate) struct Slider {
    state: Entity<SliderState>,
    disabled: bool,
    style: StyleRefinement,
}

impl Slider {
    pub(crate) fn new(state: &Entity<SliderState>) -> Self {
        Self {
            state: state.clone(),
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = gpui_kit::base::Theme::global(cx);
        let colors = theme.tokens.colors;
        let ratio = self.state.read(cx).percentage().end.clamp(0.0, 1.0);
        let focus = window
            .use_keyed_state(("ds-slider-focus", self.state.entity_id()), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone()
            .tab_stop(!self.disabled);
        let disabled = self.disabled;

        BaseSlider::new(&self.state)
            .disabled(disabled)
            .track_focus(&focus)
            .w_full()
            .flex()
            .items_center()
            .child(
                SliderTrack::new(&self.state)
                    .disabled(disabled)
                    .w_full()
                    .h(px(TRACK_H))
                    .flex()
                    .items_center()
                    .child(
                        SliderIndicator::new(&self.state)
                            .relative()
                            .w_full()
                            .h(px(BAR_H))
                            .rounded_full()
                            .bg(colors.border)
                            .child(
                                div()
                                    .absolute()
                                    .h_full()
                                    .left(px(0.0))
                                    .right(relative(1.0 - ratio))
                                    .rounded_full()
                                    .bg(colors.primary),
                            )
                            .child(
                                SliderThumb::new(&self.state)
                                    .disabled(disabled)
                                    .absolute()
                                    .top(px(-(THUMB - BAR_H) / 2.0))
                                    .left(relative(ratio))
                                    .ml(px(-(THUMB / 2.0)))
                                    .size(px(THUMB))
                                    .rounded_full()
                                    .bg(colors.surface)
                                    .border_1()
                                    .border_color(colors.primary),
                            ),
                    ),
            )
            .refine_style(&self.style)
    }
}
