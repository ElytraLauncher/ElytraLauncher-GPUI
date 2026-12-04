use super::*;
use crate::ui::components::color::{hsv_to_rgb, picker_fraction, rgb_to_hsv};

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
        let scale = window.scale_factor();
        match part {
            PaintPickerPart::Sv => {
                let Some((x, y)) =
                    picker_fraction(self.skin.paint_sv_bounds.get(), position, scale)
                else {
                    return;
                };
                self.skin.paint_hsv.1 = x;
                self.skin.paint_hsv.2 = 1.0 - y;
            }
            PaintPickerPart::Hue => {
                let Some((x, _)) =
                    picker_fraction(self.skin.paint_hue_bounds.get(), position, scale)
                else {
                    return;
                };
                self.skin.paint_hsv.0 = x;
            }
            PaintPickerPart::Alpha => {
                let Some((x, _)) =
                    picker_fraction(self.skin.paint_alpha_bounds.get(), position, scale)
                else {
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
