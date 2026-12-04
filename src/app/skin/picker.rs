use super::*;

impl Shell {
    pub(crate) fn sync_paint_hsv(&mut self) {
        let color = self.skin.color;
        self.skin.paint_hsv = rgb_to_hsv(
            ((color >> 24) & 0xFF) as u8,
            ((color >> 16) & 0xFF) as u8,
            ((color >> 8) & 0xFF) as u8,
        );
    }

    pub(crate) fn paint_picker_apply(
        &mut self,
        part: PaintPickerPart,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let normalized = |bounds: Bounds<Pixels>| -> Option<(f32, f32)> {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            if width <= 0.0 || height <= 0.0 {
                // 弹层刚挂载时 bounds 可能还是零；此时绝不能把颜色钳到左上角。
                return None;
            }
            let origin_x = f32::from(bounds.origin.x);
            let origin_y = f32::from(bounds.origin.y);
            let x = f32::from(position.x);
            let y = f32::from(position.y);
            // 兼容三种坐标来源：窗口逻辑坐标、高 DPI 下的物理 bounds、以及部分
            // 平台把事件位置转成元素局部坐标的情况。命中哪一种就用哪一种。
            let scale = window.scale_factor();
            let candidates = [
                (origin_x, origin_y, width, height),
                (
                    origin_x / scale,
                    origin_y / scale,
                    width / scale,
                    height / scale,
                ),
                (0.0, 0.0, width, height),
            ];
            let (ox, oy, w, h) = candidates
                .iter()
                .copied()
                .find(|(ox, oy, w, h)| x >= *ox && x <= *ox + *w && y >= *oy && y <= *oy + *h)
                .unwrap_or(candidates[0]);
            Some((
                ((x - ox) / w).clamp(0.0, 1.0),
                ((y - oy) / h).clamp(0.0, 1.0),
            ))
        };
        match part {
            PaintPickerPart::Sv => {
                let Some((x, y)) = normalized(self.skin.paint_sv_bounds.get()) else {
                    return;
                };
                self.skin.paint_hsv.1 = x;
                self.skin.paint_hsv.2 = 1.0 - y;
            }
            PaintPickerPart::Hue => {
                let Some((x, _)) = normalized(self.skin.paint_hue_bounds.get()) else {
                    return;
                };
                self.skin.paint_hsv.0 = x;
            }
            PaintPickerPart::Alpha => {
                let Some((x, _)) = normalized(self.skin.paint_alpha_bounds.get()) else {
                    return;
                };
                self.skin.alpha = (x * 255.0).round().clamp(0.0, 255.0) as u8;
                let alpha = self.skin.alpha;
                self.skin
                    .alpha_slider
                    .update(cx, |state, cx| state.set_value(alpha as f32, window, cx));
            }
        }
        let (r, g, b) = hsv_to_rgb(
            self.skin.paint_hsv.0,
            self.skin.paint_hsv.1,
            self.skin.paint_hsv.2,
        );
        self.skin.color = (u32::from(r) << 24) | (u32::from(g) << 16) | (u32::from(b) << 8) | 0xFF;
        cx.notify();
    }
}
