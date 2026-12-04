use super::*;

impl Shell {
    pub(crate) fn set_skin_animation(&mut self, animation: usize, cx: &mut Context<Self>) {
        self.skin.animation = animation;
        self.skin.animation_generation = self.skin.animation_generation.wrapping_add(1);
        let generation = self.skin.animation_generation;
        self.rerender_paint3d();
        cx.notify();
        if animation == 0 {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(16))
                    .await;
                let alive = this.update(cx, |this, cx| {
                    if this.skin.animation_generation != generation || this.skin.animation == 0 {
                        return false;
                    }
                    this.skin.animation_phase = (this.skin.animation_phase
                        + skin3d::animation_phase_step(this.skin.animation))
                        % std::f32::consts::TAU;
                    this.rerender_paint3d();
                    cx.notify();
                    true
                });
                if !matches!(alive, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn rerender_paint3d(&mut self) {
        // 拖动/绘制期间降采样，松手后再用完整分辨率补一帧。
        // 动画时用 8× 保证流畅；旋转/平移与静止保持 12× 清晰。
        let unit = if self.skin.animation != 0 { 8.0 } else { 12.0 };
        self.skin.paint_preview = render_skin3d(
            &self.skin.pixels,
            self.skin.paint_yaw,
            self.skin.paint_pitch,
            self.skin.slim,
            skin3d::Pose {
                animation: self.skin.animation,
                phase: self.skin.animation_phase,
                hidden: self.skin.paint_hidden_parts,
            },
            unit,
        );
    }

    pub(crate) fn pick_paint3d(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let bounds = self.skin.paint_bounds.get();
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        if width <= 0.0 || height <= 0.0 {
            return false;
        }
        // 渲染分辨率 160x288（20x36 体素 × unit 8），按 contain + 预览缩放换算。
        let zoom = self.skin.paint_zoom.max(0.1);
        let display_w = 160.0 * (width / 160.0).min(height / 288.0) * zoom;
        let display_h = 288.0 * (width / 160.0).min(height / 288.0) * zoom;
        let origin_x = f32::from(bounds.origin.x) + (width - display_w) / 2.0;
        let origin_y = f32::from(bounds.origin.y) + (height - display_h) / 2.0;
        let x = f32::from(position.x);
        let y = f32::from(position.y);
        let scale = window.scale_factor();
        let candidates = [
            (origin_x, origin_y, display_w, display_h),
            (
                origin_x / scale,
                origin_y / scale,
                display_w / scale,
                display_h / scale,
            ),
            (
                (width - display_w) / 2.0,
                (height - display_h) / 2.0,
                display_w,
                display_h,
            ),
        ];
        let Some((ox, oy, dw, _dh)) = candidates
            .iter()
            .copied()
            .find(|(ox, oy, dw, dh)| x >= *ox && x <= *ox + *dw && y >= *oy && y <= *oy + *dh)
        else {
            return false;
        };
        let unit = dw / 160.0;
        let local_x = (x - ox) / unit;
        let local_y = (y - oy) / unit;
        if local_x < 0.0 || local_y < 0.0 || local_x >= 160.0 || local_y >= 288.0 {
            return false;
        }
        let Some(pick) = skin3d::pick_skin(
            &self.skin.pixels,
            self.skin.paint_yaw,
            self.skin.paint_pitch,
            8.0,
            self.skin.slim,
            skin3d::PickSpec {
                screen: (local_x, local_y),
                layer: self.skin.layer as u8,
                pose: skin3d::Pose {
                    animation: self.skin.animation,
                    phase: self.skin.animation_phase,
                    hidden: self.skin.paint_hidden_parts,
                },
            },
        ) else {
            return false;
        };
        if pick.layer as usize != self.skin.layer {
            return false;
        }
        if !self.skin.painting {
            self.begin_skin_stroke();
            self.skin.painting = true;
        }
        self.skin_edit_at(pick.x as i32, pick.y as i32, cx);
        true
    }
}
