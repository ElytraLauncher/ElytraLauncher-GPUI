//! 锚定浮层面板：只负责卡片样式、滚动隔离和淡入淡出，定位由调用方容器决定。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

pub(crate) struct Popover {
    pub id: SharedString,
    pub open: bool,
    pub closing: bool,
    pub above: bool,
    pub width: Option<f32>,
    pub left: Option<f32>,
    pub right: Option<f32>,
    pub max_height: Option<f32>,
    pub offset: f32,
    pub body: AnyElement,
}

pub(crate) fn popover(shell: &Shell, spec: Popover) -> AnyElement {
    if !spec.open && !spec.closing {
        return div().into_any_element();
    }
    let mut panel = div().absolute().id(spec.id.clone());
    panel = if spec.above {
        panel.bottom_full().mb(px(spec.offset))
    } else {
        panel.top_full().mt(px(spec.offset))
    };
    panel = panel
        .max_h(px(spec.max_height.unwrap_or(320.)))
        .overflow_y_scroll()
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .p(px(spacing::N4))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .rounded(px(radius::MD))
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(spacing::N2))
        .child(spec.body);
    if let Some(width) = spec.width {
        panel = panel.w(px(width));
    } else {
        panel = panel
            .left(px(spec.left.unwrap_or(0.)))
            .right(px(spec.right.unwrap_or(0.)));
    }
    if let (Some(left), None) = (spec.left, spec.width) {
        panel = panel.left(px(left));
    }
    if let (Some(right), None) = (spec.right, spec.width) {
        panel = panel.right(px(right));
    }
    panel
        .with_animation(
            SharedString::from(format!("popover-{}-{}", spec.id, spec.open)),
            Animation::new(motion::FAST).with_easing(motion::ease),
            move |el, delta| {
                if spec.open {
                    el.opacity(delta)
                } else {
                    el.opacity(1.0 - delta)
                }
            },
        )
        .into_any_element()
}
