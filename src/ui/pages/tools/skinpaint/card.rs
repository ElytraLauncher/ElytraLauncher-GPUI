use super::*;

impl Shell {
    pub(crate) fn paint_card(&self, content: AnyElement) -> AnyElement {
        Surface::card()
            .rounded(px(radius::LG))
            .shadow_sm()
            .child(content)
            .into_any_element()
    }

    pub(crate) fn paint_fill_card(&self, content: AnyElement) -> AnyElement {
        Surface::card()
            .h_full()
            .min_h(px(0.))
            .rounded(px(radius::LG))
            .shadow_sm()
            .child(content)
            .into_any_element()
    }
}

impl Shell {
    pub(crate) fn paint_scale(&self) -> f32 {
        let bounds = self.skin.bounds.clone();
        let canvas_size = bounds.get().size;
        let fit_scale = (f32::from(canvas_size.width).min(f32::from(canvas_size.height)) / 64.0)
            .floor()
            .clamp(2.0, 32.0);
        if self.skin.auto_fit && f32::from(canvas_size.width) > 0.0 {
            fit_scale
        } else {
            self.skin.canvas_scale.max(2.0)
        }
    }
}
