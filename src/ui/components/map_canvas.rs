//! 可平移/缩放的地图瓦片画布；存档地图与种子地图共用。

use std::rc::Rc;

use gpui_kit::*;

use crate::app::Shell;
use crate::app::maps::{MapPaintOverlay, MapView, TileSource};

/// 地图悬停回调：方块坐标（离开地图时为 None）。
pub(crate) type MapHoverHandler = Rc<dyn Fn(&mut Shell, Option<(i32, i32)>, &mut Context<Shell>)>;

/// 创建地图画布；悬停回调给出鼠标下的方块坐标（离开/拖拽时为 None）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn map_canvas(
    id: SharedString,
    view: &MapView,
    source: TileSource,
    regions: Option<Vec<(i32, i32)>>,
    overlay: MapPaintOverlay,
    background: Background,
    on_hover: MapHoverHandler,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let prepaint_view = view.clone();
    let prepaint_regions = regions.clone();
    let seed_tiles = matches!(&source, TileSource::Seed { .. });
    let paint_view = view.clone();
    let paint_canvas = canvas(
        move |bounds, _, _| {
            prepaint_view.prepare_frame(bounds, &source, prepaint_regions.as_deref());
            bounds
        },
        move |bounds, _, window, _| {
            paint_view.paint_frame(window, bounds, background, overlay, seed_tiles);
        },
    )
    .size_full();

    let view_down = view.clone();
    let hover_down = on_hover.clone();
    let view_move = view.clone();
    let hover_move = on_hover.clone();
    let view_up = view.clone();
    let hover_up = on_hover.clone();
    let view_leave = view.clone();
    let hover_leave = on_hover.clone();
    let view_exit = view.clone();
    let hover_exit = on_hover.clone();
    let view_scroll = view.clone();
    let cursor = if view.drag_position().is_some() {
        CursorStyle::ClosedHand
    } else {
        CursorStyle::OpenHand
    };

    div()
        .id(id)
        .relative()
        .size_full()
        .overflow_hidden()
        .cursor(cursor)
        .child(paint_canvas)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                window.focus(&this.window.focus_handle, cx);
                view_down.set_drag_position(Some(event.position));
                hover_down(this, None, cx);
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
            if let Some(last) = view_move.drag_position() {
                let camera = view_move.camera();
                let scale = camera.scale.max(0.0001);
                view_move.set_camera(crate::app::maps::MapCamera {
                    x: camera.x - f32::from(event.position.x - last.x) / scale,
                    z: camera.z - f32::from(event.position.y - last.y) / scale,
                    ..camera
                });
                view_move.set_drag_position(Some(event.position));
                hover_move(this, None, cx);
                cx.notify();
            } else if let Some(block) = view_move.block_at(event.position) {
                hover_move(this, Some(block), cx);
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                if view_up.end_drag() {
                    hover_up(this, None, cx);
                    cx.notify();
                }
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                if view_leave.end_drag() {
                    hover_leave(this, None, cx);
                    cx.notify();
                }
            }),
        )
        .on_mouse_exit(cx.listener(move |this, _, _, cx| {
            if view_exit.drag_position().is_none() {
                hover_exit(this, None, cx);
            }
        }))
        .on_scroll(cx.listener(move |_, event: &ScrollEvent, _, cx| {
            let dy = match event.delta {
                ScrollDelta::Pixels(delta) => f32::from(delta.y),
                ScrollDelta::Lines(delta) => delta.y * 24.0,
            };
            if dy == 0.0 {
                return;
            }
            let factor = if dy > 0.0 { 1.15 } else { 1.0 / 1.15 };
            view_scroll.zoom_at(event.position, factor);
            cx.stop_propagation();
            cx.notify();
        }))
        .into_any_element()
}
