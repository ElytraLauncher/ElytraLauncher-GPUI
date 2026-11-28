//! 锚定浮层面板：统一按触发器窗口坐标定位，滚动时跟随触发器并阻挡下层滚动。

use gpui_kit::base::{Align, POPUP_PRIORITY, Placement, Positioner};
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

/// 记录触发器在窗口坐标中的位置与可见性。打开期间位置/可见性变化会补一帧，
/// 让浮层跟随滚动；触发器滚出可视区时只隐藏面板，打开状态保留，滚回来会恢复。
pub(crate) fn track_popup_anchor(
    id: SharedString,
    open: bool,
    cx: &Context<Shell>,
) -> impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static {
    let weak = cx.entity().downgrade();
    move |bounds, window, cx| {
        let visible = anchor_fully_visible(bounds, window.viewport_size(), px(size::TITLEBAR));
        let id = id.clone();
        weak.update(cx, |this, cx| {
            let anchor_changed = this.popup_anchor.get(&id).copied() != Some(bounds);
            let visible_changed = this.popup_anchor_visible.get(&id).copied() != Some(visible);
            if !anchor_changed && !visible_changed {
                return;
            }
            this.popup_anchor.insert(id.clone(), bounds);
            this.popup_anchor_visible.insert(id, visible);
            if open {
                cx.notify();
            }
        })
        .ok();
    }
}

pub(crate) fn anchor_fully_visible(
    bounds: Bounds<Pixels>,
    viewport: Size<Pixels>,
    top_inset: Pixels,
) -> bool {
    bounds.top() >= top_inset
        && bounds.bottom() <= viewport.height
        && bounds.left() >= px(0.)
        && bounds.right() <= viewport.width
}

/// 浮层触发器的最近一次可见性；未测量前默认可见。
pub(crate) fn popup_anchor_visible(shell: &Shell, id: &SharedString) -> bool {
    shell.popup_anchor_visible.get(id).copied().unwrap_or(true)
}

/// 浮层相对触发器的水平对齐方式。
#[derive(Clone, Copy)]
pub(crate) enum PanelAlign {
    Start,
    End,
}

/// 用触发器窗口坐标锚定浮层：优先向下展开，空间不足翻到上方，
/// 并夹在视口内；打开的浮层会阻挡下层命中（滚轮只作用于浮层本身）。
pub(crate) struct AnchoredPanel {
    pub anchor: Bounds<Pixels>,
    pub align: PanelAlign,
    pub body: AnyElement,
    pub priority: usize,
}

pub(crate) fn anchored_panel(spec: AnchoredPanel) -> AnyElement {
    let align = match spec.align {
        PanelAlign::Start => Align::Start,
        PanelAlign::End => Align::End,
    };
    let panel = Positioner::side(spec.anchor)
        .placement(Placement::Bottom)
        .align(align)
        .offset(px(spacing::N4))
        .margin(px(spacing::N4))
        .occlude()
        .child(spec.body);
    deferred(panel)
        .with_priority(spec.priority)
        .into_any_element()
}

/// 与触发器同宽的下拉面板最小宽度：短触发器也保证可读。
pub(crate) fn panel_min_width(anchor: Bounds<Pixels>, floor: f32) -> f32 {
    f32::from(anchor.size.width).max(floor)
}

/// 浮层表面样式：统一卡片背景、边框、圆角、阴影、滚动与鼠标隔离。
/// 具体宽度/最大高度/内边距由调用方按控件类型传入。
pub(crate) struct PanelSurface {
    pub id: SharedString,
    pub width: Option<f32>,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub max_height: f32,
    pub padding: f32,
    pub radius: f32,
    pub gap: f32,
}

pub(crate) fn panel_surface(shell: &Shell, spec: PanelSurface) -> Stateful<Div> {
    let mut panel = div()
        .id(spec.id)
        .max_h(px(spec.max_height))
        .overflow_y_scroll()
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .p(px(spec.padding))
        .rounded(px(spec.radius))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(spec.gap));
    if let Some(width) = spec.width {
        panel = panel.w(px(width));
    }
    if let Some(min_width) = spec.min_width {
        panel = panel.min_w(px(min_width));
    }
    if let Some(max_width) = spec.max_width {
        panel = panel.max_w(px(max_width));
    }
    panel
}

/// 浮层默认绘制层级：位于普通内容之上、tooltip 之下。
pub(crate) const PANEL_PRIORITY: usize = POPUP_PRIORITY;

pub(crate) struct Popover {
    pub id: SharedString,
    pub open: bool,
    pub closing: bool,
    pub width: Option<f32>,
    pub max_height: Option<f32>,
    pub body: AnyElement,
}

pub(crate) fn popover(shell: &Shell, spec: Popover) -> AnyElement {
    if !spec.open && !spec.closing {
        return div().into_any_element();
    }
    if !popup_anchor_visible(shell, &spec.id) {
        return div().into_any_element();
    }
    let anchor = shell
        .popup_anchor
        .get(&spec.id)
        .copied()
        .unwrap_or_default();
    let width = spec.width.unwrap_or_else(|| panel_min_width(anchor, 160.));
    let panel = panel_surface(
        shell,
        PanelSurface {
            id: spec.id.clone(),
            width: Some(width),
            min_width: None,
            max_width: None,
            max_height: spec.max_height.unwrap_or(320.),
            padding: spacing::N4,
            radius: radius::MD,
            gap: spacing::N2,
        },
    )
    .child(spec.body)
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
    );
    anchored_panel(AnchoredPanel {
        anchor,
        align: PanelAlign::Start,
        body: panel.into_any_element(),
        priority: PANEL_PRIORITY,
    })
}

#[cfg(test)]
mod tests {
    use super::{anchor_fully_visible, panel_min_width};
    use gpui_kit::{Bounds, point, px, size};

    fn bounds(x: f32, y: f32, w: f32, h: f32) -> Bounds<gpui_kit::Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    #[test]
    fn anchor_requires_full_visibility_below_titlebar() {
        let viewport = size(px(1000.), px(700.));
        assert!(anchor_fully_visible(
            bounds(10., 60., 120., 30.),
            viewport,
            px(48.)
        ));
        assert!(!anchor_fully_visible(
            bounds(10., 40., 120., 30.),
            viewport,
            px(48.)
        ));
        assert!(!anchor_fully_visible(
            bounds(10., 680., 120., 30.),
            viewport,
            px(48.)
        ));
    }

    #[test]
    fn anchor_requires_horizontal_visibility() {
        let viewport = size(px(1000.), px(700.));
        assert!(!anchor_fully_visible(
            bounds(-1., 100., 120., 30.),
            viewport,
            px(48.)
        ));
        assert!(!anchor_fully_visible(
            bounds(900., 100., 120., 30.),
            viewport,
            px(48.)
        ));
    }

    #[test]
    fn panel_min_width_keeps_trigger_width() {
        assert_eq!(panel_min_width(bounds(0., 0., 220., 30.), 180.), 220.);
        assert_eq!(panel_min_width(bounds(0., 0., 120., 30.), 180.), 180.);
    }
}
