use super::*;

use crate::ui::components::color_picker::{
    COLOR_PICKER_DOT, COLOR_PICKER_DOT_CORE, COLOR_PICKER_HANDLE_W, COLOR_PICKER_POPUP_W,
    COLOR_PICKER_SV_H, COLOR_PICKER_SWATCH, COLOR_PICKER_TRACK_H,
};

impl Shell {
    pub(crate) fn paint_palette_popup(&self, cx: &mut Context<Self>) -> AnyElement {
        // ── 底栏卡 ──
        let (hue, saturation, value) = self.skin.paint_hsv;
        let pure_hue = hsla(hue, 1.0, 0.5, 1.0);
        let alpha_fraction = f32::from(self.skin.alpha) / 255.0;
        let rgb = self.skin.color & 0xFFFFFF00;
        let hex = format!(
            "#{:02X}{:02X}{:02X}",
            (self.skin.color >> 24) & 0xFF,
            (self.skin.color >> 16) & 0xFF,
            (self.skin.color >> 8) & 0xFF
        );
        let sv_bounds = self.skin.paint_sv_bounds.clone();
        let sv_canvas =
            canvas(move |bounds, _, _| sv_bounds.set(bounds), |_, _, _, _| {}).size_full();
        let hue_bounds = self.skin.paint_hue_bounds.clone();
        let hue_canvas =
            canvas(move |bounds, _, _| hue_bounds.set(bounds), |_, _, _, _| {}).size_full();
        let alpha_bounds = self.skin.paint_alpha_bounds.clone();
        let alpha_canvas = canvas(
            move |bounds, _, _| alpha_bounds.set(bounds),
            |_, _, _, _| {},
        )
        .size_full();
        let picker_move = |part: PaintPickerPart| {
            cx.listener(move |this, event: &MouseMoveEvent, window, cx| {
                if this.skin.paint_picker_drag == Some(part)
                    && event.pressed_button == Some(MouseButton::Left)
                {
                    this.paint_picker_apply(part, event.position, window, cx);
                }
            })
        };
        let sv_picker = div()
            .relative()
            .w_full()
            .h(px(COLOR_PICKER_SV_H))
            .rounded(px(radius::SM))
            .overflow_hidden()
            .cursor_pointer()
            .bg(linear_gradient(
                90.,
                linear_color_stop(hsla(0., 0., 1., 1.), 0.),
                linear_color_stop(pure_hue, 1.),
            ))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(hsla(0., 0., 0., 0.), 0.),
                        linear_color_stop(hsla(0., 0., 0., 1.), 1.),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(sv_canvas),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(saturation))
                    .top(relative(1.0 - value))
                    .ml(px(-(COLOR_PICKER_DOT / 2.0)))
                    .mt(px(-(COLOR_PICKER_DOT / 2.0)))
                    .size(px(COLOR_PICKER_DOT))
                    .rounded_full()
                    .border_2()
                    .border_color(rgba(0xFFFFFFFF))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(COLOR_PICKER_DOT_CORE))
                            .rounded_full()
                            .bg(rgba(0x000000FF)),
                    ),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.skin.paint_picker_drag = Some(PaintPickerPart::Sv);
                    this.paint_picker_apply(PaintPickerPart::Sv, event.position, window, cx);
                }),
            )
            .on_mouse_move(picker_move(PaintPickerPart::Sv))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.skin.paint_picker_drag = None;
                    cx.notify();
                }),
            );
        let hue_strip: Vec<AnyElement> = (0..48)
            .map(|index| {
                div()
                    .flex_1()
                    .h_full()
                    .bg(hsla(index as f32 / 47.0, 1., 0.5, 1.))
                    .into_any_element()
            })
            .collect();
        let hue_picker = div()
            .relative()
            .w_full()
            .h(px(COLOR_PICKER_TRACK_H))
            .rounded(px(radius::XS))
            .overflow_hidden()
            .cursor_pointer()
            .flex()
            .children(hue_strip)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(hue_canvas),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(hue))
                    .top_0()
                    .ml(px(-(COLOR_PICKER_HANDLE_W / 2.0)))
                    .w(px(COLOR_PICKER_HANDLE_W))
                    .h_full()
                    .bg(rgba(0xFFFFFFFF))
                    .border_1()
                    .border_color(rgba(0x00000080)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.skin.paint_picker_drag = Some(PaintPickerPart::Hue);
                    this.paint_picker_apply(PaintPickerPart::Hue, event.position, window, cx);
                }),
            )
            .on_mouse_move(picker_move(PaintPickerPart::Hue))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.skin.paint_picker_drag = None;
                    cx.notify();
                }),
            );
        let checker: Vec<AnyElement> = (0..24)
            .map(|index| {
                div()
                    .flex_1()
                    .h_full()
                    .bg(rgba(if index % 2 == 0 {
                        0x9A9A9AFF
                    } else {
                        0xC8C8C8FF
                    }))
                    .into_any_element()
            })
            .collect();
        let alpha_picker = div()
            .relative()
            .w_full()
            .h(px(COLOR_PICKER_TRACK_H))
            .rounded(px(radius::XS))
            .overflow_hidden()
            .cursor_pointer()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .children(checker),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(rgba(rgb), 0.),
                        linear_color_stop(rgba(rgb | 0xFF), 1.),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(alpha_canvas),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(alpha_fraction))
                    .top_0()
                    .ml(px(-(COLOR_PICKER_HANDLE_W / 2.0)))
                    .w(px(COLOR_PICKER_HANDLE_W))
                    .h_full()
                    .bg(rgba(0xFFFFFFFF))
                    .border_1()
                    .border_color(rgba(0x00000080)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.skin.paint_picker_drag = Some(PaintPickerPart::Alpha);
                    this.paint_picker_apply(PaintPickerPart::Alpha, event.position, window, cx);
                }),
            )
            .on_mouse_move(picker_move(PaintPickerPart::Alpha))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.skin.paint_picker_drag = None;
                    cx.notify();
                }),
            );
        let picker_popup = div()
            .id("paint-picker-popup")
            .occlude()
            .absolute()
            .bottom(px(74.))
            .left(px(spacing::N10))
            .w(px(COLOR_PICKER_POPUP_W))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_skin_palette(cx)))
            .child(
                Surface::card()
                    .w_full()
                    .p(px(spacing::N10))
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .shadow_md()
                    .child(sv_picker)
                    .child(hue_picker)
                    .child(alpha_picker)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(color_swatch(
                                rgb | u32::from(self.skin.alpha),
                                COLOR_PICKER_SWATCH,
                                cx,
                            ))
                            .child(Text::new(hex).tone(TextTone::Secondary).size(TextSize::Sm))
                            .child(div().flex_1())
                            .child(
                                Text::new(format!("A {}", self.skin.alpha))
                                    .tone(TextTone::Tertiary)
                                    .size(TextSize::Xs),
                            ),
                    ),
            );
        picker_popup.into_any_element()
    }

    pub(crate) fn paint_current_color(&self, cx: &mut Context<Self>) -> AnyElement {
        let current_color = div().relative().child(
            div()
                .id("paint-color-open")
                .cursor_pointer()
                .child(color_swatch(
                    (self.skin.color & 0xFFFFFF00) | u32::from(self.skin.alpha),
                    size::ICON_BOX_XL,
                    cx,
                ))
                .on_click(cx.listener(|this, _, _, cx| {
                    if this.tools.paint_palette_open {
                        this.close_skin_palette(cx);
                    } else if this.open_popup(PopupId::SkinPalette, cx) {
                        this.sync_paint_hsv();
                        this.tools.paint_palette_open = true;
                    }
                    cx.notify();
                })),
        );
        current_color.into_any_element()
    }
}
