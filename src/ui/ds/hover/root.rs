use std::time::Instant;

use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::theme::{lerp_color, motion};

use super::state::{element_key, status, update};
use super::style::HoverStyle;

/// 绘制背景过渡层；调用方负责底色的 base/hover 边框与文字色。
pub(crate) fn fx(id: impl Into<ElementId>, style: HoverStyle, cx: &App) -> AnyElement {
    let id = id.into();
    let element = element_key(&id);
    let (hovered, key) = status(id, cx);
    let Some((_, hover)) = style.bg else {
        return div().into_any_element();
    };
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .rounded(px(style.radius))
        .bg(rgba(hover))
        .with_animation(
            SharedString::from(format!("hover-{element}-{key}")),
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
        )
        .into_any_element()
}

/// 生成带主题 hover 动画的容器；调用方继续 `.child(...)`、`.on_click(...)`。
#[derive(IntoElement)]
pub(crate) struct HoverRoot {
    id: ElementId,
    style: HoverStyle,
    visual: StyleRefinement,
    children: Vec<AnyElement>,
    interactivity: Interactivity,
    animated: bool,
}

impl Styled for HoverRoot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.visual
    }
}

impl ParentElement for HoverRoot {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl InteractiveElement for HoverRoot {
    fn interactivity(&mut self) -> &mut Interactivity {
        &mut self.interactivity
    }
}

impl StatefulInteractiveElement for HoverRoot {}

impl RenderOnce for HoverRoot {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let element = element_key(&id);
        let event_id = id.clone();
        let (hovered, key) = status(id.clone(), cx);
        let mut root = div().relative().id(id.clone());
        let mut interactivity = std::mem::take(&mut self.interactivity);
        interactivity.element_id = Some(id.clone());
        *root.interactivity() = interactivity;
        root = root.on_hover(move |is_hovered: &bool, _, cx| {
            update(event_id.clone(), *is_hovered, cx);
        });

        if !self.animated {
            if let Some((base, hover)) = self.style.bg {
                root = root.bg(rgba(if hovered { hover } else { base }));
            }
            if let Some((base, hover)) = self.style.border {
                let color = if hovered { hover } else { base };
                root = root.border_1().border_color(rgba(color));
            }
            if let Some((base, hover)) = self.style.fg {
                root = root.text_color(rgba(if hovered { hover } else { base }));
            }
            return root
                .rounded(px(self.style.radius))
                .children(std::mem::take(&mut self.children))
                .refine_style(&self.visual)
                .into_any_element();
        }

        if let Some((base, _)) = self.style.bg {
            root = root.bg(rgba(base));
        }
        if let Some((base, _)) = self.style.border {
            root = root.border_1().border_color(rgba(base));
        }
        if let Some((base, _)) = self.style.fg {
            root = root.text_color(rgba(base));
        }

        root = root
            .rounded(px(self.style.radius))
            .child(fx(id, self.style, cx))
            .children(std::mem::take(&mut self.children))
            .refine_style(&self.visual);

        HoverColors {
            id: ElementId::from(format!("hover-colors-{element}")),
            key,
            hovered,
            style: self.style,
            element: Some(root),
        }
        .into_any_element()
    }
}

/// 颜色过渡包装层：动画代际存进元素状态，而不是写进元素 ID。
///
/// 代际进 ID 会改变整棵子树的 global id，重建子元素状态；
/// 可展开卡片的箭头动画会在 hover 时被重置成收起方向。
struct HoverColors<E> {
    id: ElementId,
    key: u64,
    hovered: bool,
    style: HoverStyle,
    element: Option<E>,
}

struct HoverColorsState {
    key: u64,
    start: Instant,
}

impl<E: Styled + IntoElement + 'static> Element for HoverColors<E> {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        window.with_element_state(
            global_id.unwrap(),
            |state: Option<HoverColorsState>, window| {
                let now = cx.background_executor().now();
                let mut state = state.unwrap_or(HoverColorsState {
                    key: self.key,
                    start: now,
                });
                if state.key != self.key {
                    state.key = self.key;
                    state.start = now;
                }
                let (delta, done) = if cx.reduce_motion() {
                    (1.0, true)
                } else {
                    let elapsed = now.saturating_duration_since(state.start);
                    let delta = elapsed.as_secs_f32() / motion::FAST.as_secs_f32();
                    (delta, delta >= 1.0)
                };
                if !done {
                    window.request_animation_frame();
                }
                let delta = motion::ease(delta.min(1.0));
                let progress = if self.key == 0 {
                    0.0
                } else if self.hovered {
                    delta
                } else {
                    1.0 - delta
                };
                let mut element = self.element.take().expect("should only be called once");
                if let Some((base, hover)) = self.style.fg {
                    element = element.text_color(rgba(lerp_color(base, hover, progress)));
                }
                if let Some((base, hover)) = self.style.border {
                    element = element.border_color(rgba(lerp_color(base, hover, progress)));
                }
                let mut element = element.into_any_element();
                ((element.request_layout(window, cx), element), state)
            },
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

pub(crate) fn root(id: impl Into<ElementId>, style: HoverStyle, cx: &App) -> HoverRoot {
    let _ = cx;
    HoverRoot {
        id: id.into(),
        style,
        visual: StyleRefinement::default(),
        children: Vec::new(),
        interactivity: Interactivity::default(),
        animated: true,
    }
}

impl HoverRoot {
    /// 关闭颜色过渡；用于延迟绘制的内容，避免每帧重启动画。
    pub(crate) fn flat(mut self) -> Self {
        self.animated = false;
        self
    }
}

pub(crate) fn animate<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
    style: HoverStyle,
    cx: &App,
) -> AnimationElement<E> {
    let id = id.into();
    let element_key = element_key(&id);
    let (hovered, key) = status(id, cx);
    element.with_animation(
        SharedString::from(format!("hover-fg-{element_key}-{key}")),
        Animation::new(motion::FAST).with_easing(motion::ease),
        move |el, delta| {
            let progress = if key == 0 {
                0.0
            } else if hovered {
                delta
            } else {
                1.0 - delta
            };
            let mut el = el;
            if let Some((base, hover)) = style.fg {
                el = el.text_color(rgba(lerp_color(base, hover, progress)));
            }
            if let Some((base, hover)) = style.border {
                el = el.border_color(rgba(lerp_color(base, hover, progress)));
            }
            el
        },
    )
}
