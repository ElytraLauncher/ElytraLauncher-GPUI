use super::*;

const PREVIEW_MAX_W: f32 = 320.0;
const SKIN_BASE_W: f32 = 160.0;
const SKIN_BASE_H: f32 = 288.0;

impl Shell {
    pub(crate) fn paint_preview(&self, cx: &mut Context<Self>) -> AnyElement {
        // ── 右侧预览卡（3D 预览 + 动画按钮） ──
        let preview_bounds = self.skin.paint_bounds.clone();
        let preview_bounds_cell = self.skin.paint_bounds.clone();
        let preview_canvas = canvas(
            move |element_bounds, _, _| {
                preview_bounds_cell.set(element_bounds);
            },
            |_, _, _, _| {},
        )
        .size_full();
        let preview_size = preview_bounds.get().size;
        let preview_base = (f32::from(preview_size.width) / SKIN_BASE_W)
            .min(f32::from(preview_size.height) / SKIN_BASE_H)
            * self.skin.paint_zoom.max(0.1);
        let preview_image = self.skin.paint_preview.clone().map(|image| {
            let image = img(ImageSource::Render(image)).object_fit(ObjectFit::Contain);
            let image = if f32::from(preview_size.width) > 0.0 {
                image
                    .w(px(SKIN_BASE_W * preview_base))
                    .h(px(SKIN_BASE_H * preview_base))
            } else {
                image.w_full().h_full()
            };
            image.into_any_element()
        });
        let (pan_x, pan_y) = self.skin.paint_pan;
        let preview_area = div()
            .relative()
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .left(px(pan_x))
                    .top(px(pan_y))
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .child(preview_canvas),
                    )
                    .children(preview_image),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.window.focus_handle, cx);
                    let pos = (f32::from(event.position.x), f32::from(event.position.y));
                    // 3D 命中皮肤才落笔;空白处左键旋转。抓手工具改为平移。
                    if this.skin.edit_mode == SkinEditMode::Model
                        && this.skin.tool != SkinTool::Hand
                        && this.pick_paint3d(event.position, window, cx)
                    {
                        return;
                    }
                    if this.skin.tool == SkinTool::Hand {
                        this.skin.paint_pan_drag = Some(pos);
                    } else {
                        this.skin.preview_drag = Some(pos);
                    }
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.skin.preview_drag = None;
                    this.skin.paint_pan_drag =
                        Some((f32::from(event.position.x), f32::from(event.position.y)));
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.skin.paint_pan_drag =
                        Some((f32::from(event.position.x), f32::from(event.position.y)));
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                let pos = (f32::from(event.position.x), f32::from(event.position.y));
                // 3D 直绘按住左键连续落笔。
                if this.skin.edit_mode == SkinEditMode::Model
                    && this.skin.painting
                    && event.pressed_button == Some(MouseButton::Left)
                {
                    this.pick_paint3d(event.position, window, cx);
                    return;
                }
                if event.pressed_button == Some(MouseButton::Right)
                    || (event.pressed_button == Some(MouseButton::Left)
                        && this.skin.tool == SkinTool::Hand)
                {
                    let Some((last_x, last_y)) = this.skin.paint_pan_drag else {
                        this.skin.paint_pan_drag = Some(pos);
                        return;
                    };
                    let dx = f32::from(event.position.x) - last_x;
                    let dy = f32::from(event.position.y) - last_y;
                    this.skin.paint_pan.0 += dx;
                    this.skin.paint_pan.1 += dy;
                    this.skin.paint_pan_drag = Some(pos);
                    cx.notify();
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    this.skin.preview_drag = None;
                    return;
                }
                let Some((last_x, last_y)) = this.skin.preview_drag else {
                    this.skin.preview_drag = Some(pos);
                    return;
                };
                let dx = f32::from(event.position.x) - last_x;
                let dy = f32::from(event.position.y) - last_y;
                this.skin.paint_yaw -= dx * 0.008;
                this.skin.paint_pitch = (this.skin.paint_pitch + dy * 0.008).clamp(-1.45, 1.45);
                this.skin.preview_drag = Some(pos);
                if this.skin.last_render.elapsed().as_millis() >= 16 {
                    this.skin.last_render = std::time::Instant::now();
                    this.rerender_paint3d();
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Right,
                cx.listener(|this, _, _, cx| {
                    this.skin.paint_pan_drag = None;
                    this.rerender_paint3d();
                    cx.notify();
                }),
            )
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(|this, _, _, cx| {
                    this.skin.paint_pan_drag = None;
                    this.rerender_paint3d();
                    cx.notify();
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.skin.preview_drag = None;
                    this.skin.paint_pan_drag = None;
                    let was_painting = this.skin.painting;
                    this.finish_skin_painting(cx);
                    if !was_painting {
                        this.rerender_paint3d();
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.skin.preview_drag = None;
                    this.skin.paint_pan_drag = None;
                    let was_painting = this.skin.painting;
                    this.finish_skin_painting(cx);
                    if !was_painting {
                        this.rerender_paint3d();
                        cx.notify();
                    }
                }),
            );
        let wheel_shell = cx.entity().downgrade();
        let preview_area = preview_area.on_scroll(move |event, _, cx| {
            let dy = match event.delta {
                ScrollDelta::Pixels(delta) => f32::from(delta.y),
                ScrollDelta::Lines(delta) => delta.y * 24.0,
            };
            if dy == 0.0 {
                return;
            }
            let factor = if dy > 0.0 { 1.15 } else { 1.0 / 1.15 };
            wheel_shell
                .update(cx, |this, cx| {
                    this.skin.paint_zoom = (this.skin.paint_zoom * factor).clamp(0.4, 4.0);
                    cx.stop_propagation();
                    cx.notify();
                })
                .ok();
        });
        let anim_switch = segmented(
            self,
            SegmentedControl {
                id: SharedString::from("paint-anim"),
                items: [
                    t!("skin.studio.anim.none").to_string(),
                    t!("skin.studio.anim.idle").to_string(),
                    t!("skin.studio.anim.walk").to_string(),
                ]
                .into_iter()
                .enumerate()
                .map(|(index, label)| SegmentedItem {
                    label,
                    active: self.skin.animation == index,
                })
                .collect(),
                style: SegmentedStyle::Boxed,
                fill: true,
            },
            |index, this, cx| {
                this.set_skin_animation(index, cx);
            },
            cx,
        );
        let layer_switch = segmented(
            self,
            SegmentedControl {
                id: SharedString::from("paint-layer"),
                items: vec![
                    SegmentedItem {
                        label: t!("tools.skinpainter.layerInner").to_string(),
                        active: self.skin.layer == 0,
                    },
                    SegmentedItem {
                        label: t!("tools.skinpainter.layerOuter").to_string(),
                        active: self.skin.layer == 1,
                    },
                ],
                style: SegmentedStyle::Boxed,
                fill: true,
            },
            |index, this, cx| {
                this.skin.layer = index;
                cx.notify();
            },
            cx,
        );
        let mut preview_panel = div()
            .flex()
            .flex_col()
            .h_full()
            .min_h(px(0.))
            .p(px(spacing::N10))
            .gap(px(spacing::N8))
            .child(preview_area);
        if self.skin.edit_mode == SkinEditMode::Model {
            preview_panel = preview_panel.child(layer_switch);
        }
        let preview_panel = preview_panel.child(anim_switch).into_any_element();
        // 2D 时预览是窄栏;3D 直绘时画布隐藏,预览承接整块主体宽度。
        let preview_card = if self.skin.edit_mode == SkinEditMode::Model {
            div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .child(self.paint_fill_card(preview_panel))
        } else {
            div()
                .flex_none()
                .w(relative(0.24))
                .min_w(px(size::FIELD_MIN_W_MD))
                .max_w(px(PREVIEW_MAX_W))
                .h_full()
                .child(self.paint_fill_card(preview_panel))
        };

        preview_card.into_any_element()
    }
}
