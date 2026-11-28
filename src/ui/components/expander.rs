//! 可展开/收起卡片：统一标题、箭头、分隔线、展开动画与可选内部滚动。
//! 展开状态由页面持有（便于多组独立控制），组件只负责呈现与交互。

use gpui_kit::assets::IconName;
use gpui_kit::base::{Scrollbar, ScrollbarAxis};
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

/// 内层列表滚动条与外层页面滚动条之间的间距：两条轨道同列会让滚动条看起来重叠。
const NESTED_SCROLLBAR_INSET: f32 = 12.0;

pub(crate) struct ExpandableCard {
    pub id: SharedString,
    pub title: String,
    pub title_size: f32,
    pub subtitle: Option<AnyElement>,
    pub count: Option<String>,
    pub leading: Option<AnyElement>,
    pub actions: Option<AnyElement>,
    pub expanded: bool,
    pub closing: bool,
    pub show_chevron: bool,
    /// 展开后的内容；只在 expanded || closing 时渲染。
    pub body: AnyElement,
    pub body_id: SharedString,
    pub max_body_height: Option<f32>,
    pub body_scrollable: bool,
    /// 外层页面滚动容器：内层列表到界后把滚轮交给它，并在卡片底部不可见时优先露出底部。
    pub outer_scroll: Option<ScrollHandle>,
}

pub(crate) fn expandable_card(
    shell: &Shell,
    spec: ExpandableCard,
    on_toggle: impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let expanded = spec.expanded;
    let closing = spec.closing;
    let mut header = div()
        .id(spec.id)
        .flex()
        .items_center()
        .gap(px(spacing::N12))
        .px(px(spacing::N16))
        .py(px(spacing::N10))
        .cursor_pointer()
        .hover(|style| style.bg(rgba(shell.palette.surface_hover)))
        .on_click(cx.listener(move |this, _, window, cx| on_toggle(this, window, cx)))
        .children(spec.leading)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(spec.title_size))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(shell.palette.text_primary))
                        .child(spec.title),
                )
                .children(spec.subtitle),
        )
        .children(spec.count.map(|count| {
            div()
                .flex_none()
                .text_size(px(font::SM))
                .text_color(rgba(shell.palette.text_tertiary))
                .child(count)
        }))
        .children(spec.actions);
    if spec.show_chevron {
        header = header.child(
            Icon::new(IconName::ChevronDown)
                .size(px(size::ICON_SM))
                .text_color(rgba(shell.palette.text_tertiary))
                .with_animation(
                    SharedString::from(format!("expand-chevron-{}-{expanded}", spec.body_id)),
                    Animation::new(motion::FAST).with_easing(motion::ease),
                    move |icon, delta| {
                        let angle = if expanded {
                            std::f32::consts::PI * delta
                        } else {
                            std::f32::consts::PI * (1.0 - delta)
                        };
                        icon.rotate(radians(angle))
                    },
                ),
        );
    }

    let mut card = div()
        .flex()
        .flex_col()
        .w_full()
        .rounded(px(radius::MD))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .overflow_hidden()
        .child(header);

    if expanded || closing {
        let body = div()
            .flex()
            .flex_col()
            .w_full()
            .border_t_1()
            .border_color(rgba(shell.palette.border_default))
            .child(spec.body);
        let body: AnyElement = if spec.body_scrollable {
            nested_scroll_body(
                body.into_any_element(),
                spec.body_id.clone(),
                spec.max_body_height,
                spec.outer_scroll.clone(),
                window,
                cx,
            )
        } else {
            body.into_any_element()
        };
        card = card.child(div().child(body).with_animation(
            SharedString::from(format!("expand-body-{}-{expanded}", spec.body_id)),
            Animation::new(motion::FAST).with_easing(motion::ease),
            move |el, delta| {
                if expanded {
                    el.opacity(delta).mt(px(6.0 * (1.0 - delta)))
                } else {
                    el.opacity(1.0 - delta).mt(px(6.0 * delta))
                }
            },
        ));
    }
    card.into_any_element()
}

/// 卡片内层列表：滚轮先露出卡片底部，再滚列表，列表到界后交给外层页面。
///
/// 滚动条相对卡片右缘内缩，避免与外层页面的滚动条叠在同一列。
fn nested_scroll_body(
    body: AnyElement,
    body_id: SharedString,
    max_height: Option<f32>,
    outer_scroll: Option<ScrollHandle>,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let handle = window
        .use_keyed_state(body_id.clone(), cx, |_, _| ScrollHandle::default())
        .read(cx)
        .clone();
    let inner_handle = handle.clone();
    let listener_outer = outer_scroll.clone();
    let mut area = div()
        .id(body_id.clone())
        .track_scroll(&handle)
        .flex()
        .flex_col()
        .w_full()
        .overflow_y_scroll()
        .on_scroll(cx.listener(move |_, event: &ScrollEvent, window, cx| {
            let delta = match event.delta {
                ScrollDelta::Pixels(delta) => f32::from(delta.y),
                ScrollDelta::Lines(delta) => delta.y * f32::from(window.line_height()),
            };
            // 滚动区自身的默认处理先于本监听器执行，先撤销本次滚动再统一分配。
            let inner_offset = f32::from(inner_handle.offset().y) - delta;
            let inner_max = f32::from(inner_handle.max_offset().y);
            let (outer_offset, outer_max, hidden_below) = match &listener_outer {
                Some(outer) => {
                    let inner_bounds = inner_handle.bounds();
                    let outer_bounds = outer.bounds();
                    let hidden_below =
                        if inner_bounds.size.height > px(0.) && outer_bounds.size.height > px(0.) {
                            f32::from(inner_bounds.bottom() - outer_bounds.bottom())
                        } else {
                            0.0
                        };
                    (
                        f32::from(outer.offset().y),
                        f32::from(outer.max_offset().y),
                        hidden_below,
                    )
                }
                None => (0.0, 0.0, 0.0),
            };
            let (inner_delta, outer_delta) = plan_nested_scroll(
                delta,
                inner_offset,
                inner_max,
                hidden_below,
                outer_offset,
                outer_max,
            );
            inner_handle.set_offset(point(
                inner_handle.offset().x,
                px(inner_offset + inner_delta),
            ));
            let mut outer_moved = false;
            if let Some(outer) = &listener_outer
                && outer_delta != 0.0
            {
                let target = (outer_offset + outer_delta).clamp(-outer_max.max(0.0), 0.0);
                if target != outer_offset {
                    outer.set_offset(point(outer.offset().x, px(target)));
                    outer_moved = true;
                }
            }
            if inner_delta != 0.0 || outer_moved {
                cx.notify();
            }
            cx.stop_propagation();
        }))
        .child(div().flex_none().w_full().child(body));
    if let Some(height) = max_height {
        area = area.max_h(px(height));
    }

    let scrollbar = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .right(px(NESTED_SCROLLBAR_INSET))
        .child(
            Scrollbar::new(&handle)
                .id(SharedString::from(format!("{body_id}-bar")))
                .axis(ScrollbarAxis::Vertical)
                .viewport_from_layout(),
        );

    div()
        .relative()
        .flex()
        .flex_col()
        .w_full()
        .child(area)
        .child(scrollbar)
        .into_any_element()
}

/// 分配一次内层列表滚轮位移（像素，负值向下），返回 `(内层, 外层)`。
///
/// 向下滚动时先把卡片底部完整滚进外层视野，再滚内层；内层到界后的剩余量交给外层。
/// 外层已到界时未用掉的露出量继续给内层，避免卡片底部始终露不全时内层被卡死。
fn plan_nested_scroll(
    delta: f32,
    inner_offset: f32,
    inner_max: f32,
    hidden_below: f32,
    outer_offset: f32,
    outer_max: f32,
) -> (f32, f32) {
    if delta == 0.0 {
        return (0.0, 0.0);
    }
    let mut remaining = delta;
    let mut outer_delta = 0.0;
    if delta < 0.0 && hidden_below > 0.0 {
        let reveal = (-hidden_below).max(delta);
        let target = (outer_offset + reveal).clamp(-outer_max.max(0.0), 0.0);
        let applied = target - outer_offset;
        outer_delta += applied;
        remaining -= applied;
    }
    let target = (inner_offset + remaining).clamp(-inner_max.max(0.0), 0.0);
    let inner_delta = target - inner_offset;
    remaining -= inner_delta;
    (inner_delta, outer_delta + remaining)
}

#[cfg(test)]
mod tests {
    use super::plan_nested_scroll;

    #[test]
    fn scroll_down_reveals_card_bottom_before_inner_list() {
        // 卡片底部还差 30px 进入视野：滚轮只移动外层，内层保持不动。
        assert_eq!(
            plan_nested_scroll(-10.0, -50.0, 200.0, 30.0, 0.0, 500.0),
            (0.0, -10.0)
        );
        // 一次滚动足以露出底部时，剩余量继续给内层。
        assert_eq!(
            plan_nested_scroll(-50.0, -50.0, 200.0, 30.0, 0.0, 500.0),
            (-20.0, -30.0)
        );
    }

    #[test]
    fn inner_list_overflow_goes_to_outer() {
        // 内层只差 10px 到界，向下的剩余 40px 交给外层。
        assert_eq!(
            plan_nested_scroll(-50.0, -190.0, 200.0, 0.0, 0.0, 500.0),
            (-10.0, -40.0)
        );
        // 向上滚动到顶后同样交给外层。
        assert_eq!(
            plan_nested_scroll(20.0, -5.0, 200.0, 0.0, 0.0, 500.0),
            (5.0, 15.0)
        );
    }

    #[test]
    fn outer_at_edge_lets_inner_scroll() {
        // 外层已到界，卡片底部无法再露出：露出量退回内层，避免内层被卡死。
        assert_eq!(
            plan_nested_scroll(-50.0, 0.0, 200.0, 30.0, -500.0, 500.0),
            (-50.0, 0.0)
        );
    }

    #[test]
    fn non_scrollable_inner_moves_outer() {
        assert_eq!(
            plan_nested_scroll(-30.0, 0.0, 0.0, 0.0, 0.0, 500.0),
            (0.0, -30.0)
        );
        assert_eq!(
            plan_nested_scroll(0.0, -10.0, 200.0, 40.0, 0.0, 500.0),
            (0.0, 0.0)
        );
    }
}
