use super::*;

const PIXEL_PAD_Y: f32 = 1.0;

impl Shell {
    fn skin_apply_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let bounds = self.skin.bounds.get();
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let unit = if self.skin.auto_fit {
            (width.min(height) / 64.0).floor().clamp(2.0, 32.0)
        } else {
            self.skin.canvas_scale.max(2.0)
        };
        let side = 64.0 * unit;
        let origin_x = f32::from(bounds.origin.x) + (width - side) / 2.0;
        let origin_y = f32::from(bounds.origin.y) + (height - side) / 2.0;
        let rel_x = f32::from(position.x) - origin_x;
        let rel_y = f32::from(position.y) - origin_y;
        if rel_x < 0.0 || rel_y < 0.0 || rel_x >= side || rel_y >= side {
            return;
        }
        let px = (rel_x / unit) as i32;
        let py = (rel_y / unit) as i32;
        self.skin_edit_at(px, py, cx);
    }

    pub(crate) fn paint_canvas(&self, cx: &mut Context<Self>) -> AnyElement {
        let bounds = self.skin.bounds.clone();
        let scale = self.paint_scale();
        let image_side = 64.0 * scale;

        // ── 画布卡 ──
        let image = self.skin.image.clone();
        let canvas_bounds = canvas(
            move |element_bounds, _, _| {
                bounds.set(element_bounds);
            },
            |_, _, _, _| {},
        )
        .size_full();
        // 皮肤图与部位标注放在同一个尺寸固定的图层里,由外层画布居中;
        // 外层宽度由布局分配,坐标换算只看 bounds,不依赖固定 CANVAS_W。
        let mut art = div().relative().w(px(image_side)).h(px(image_side));
        if let Some(image) = image {
            art = art.child(
                img(ImageSource::Render(image))
                    .w(px(image_side))
                    .h(px(image_side))
                    .into_any_element(),
            );
        }
        if self.skin.show_regions {
            for (index, (x, y, w, h, color)) in REGIONS.iter().copied().enumerate() {
                art = art.child(
                    div()
                        .absolute()
                        .left(px(x as f32 * scale))
                        .top(px(y as f32 * scale))
                        .w(px(w as f32 * scale))
                        .h(px(h as f32 * scale))
                        .border_1()
                        .border_color(rgba(color))
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .px(px(spacing::N3))
                                .py(px(PIXEL_PAD_Y))
                                .rounded(px(radius::XXS))
                                .bg(rgba(color))
                                .text_size(px(font::XS))
                                .font_weight(FontWeight::MEDIUM)
                                .whitespace_nowrap()
                                .text_color(rgba(0xFFFFFFFF))
                                .child(t!(REGION_KEYS[index]).to_string()),
                        )
                        .into_any_element(),
                );
            }
        }
        let half_side = image_side / 2.0;
        let surface = div()
            .relative()
            .w_full()
            .h_full()
            .min_h(px(0.))
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(canvas_bounds),
            )
            // 绝对定位让放大后的图不参与父级 min-content 计算，否则会把预览栏挤出布局。
            .child(
                div()
                    .absolute()
                    .left(relative(0.5))
                    .top(relative(0.5))
                    .ml(px(-half_side))
                    .mt(px(-half_side))
                    .w(px(image_side))
                    .h(px(image_side))
                    .child(art),
            );
        let surface = surface
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.window.focus_handle, cx);
                    if this.skin.tool == SkinTool::Hand {
                        return;
                    }
                    this.begin_skin_stroke();
                    this.skin.painting = true;
                    this.skin_apply_at(event.position, cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.skin.painting && event.pressed_button == Some(MouseButton::Left) {
                    this.skin_apply_at(event.position, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.finish_skin_painting(cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.finish_skin_painting(cx)),
            );
        let weak_shell = cx.entity().downgrade();
        let surface = surface.on_scroll(move |event, _, cx| {
            let dy = match event.delta {
                ScrollDelta::Pixels(delta) => f32::from(delta.y),
                ScrollDelta::Lines(delta) => delta.y * 24.0,
            };
            if dy == 0.0 {
                return;
            }
            let factor = if dy > 0.0 { 1.15 } else { 1.0 / 1.15 };
            weak_shell
                .update(cx, |this, cx| {
                    this.skin.auto_fit = false;
                    this.skin.canvas_scale = (this.skin.canvas_scale * factor).clamp(2.0, 32.0);
                    this.rebuild_flat_image();
                    cx.stop_propagation();
                    cx.notify();
                })
                .ok();
        });
        let canvas_card = div()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .h_full()
            .overflow_hidden()
            .child(self.paint_fill_card(surface.into_any_element()));

        canvas_card.into_any_element()
    }
}
