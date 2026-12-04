//! 复用皮肤绘画器样式的轻量 HSV 调色器（无 alpha），供 MOTD/物品颜色使用。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::ds::button::{ButtonSize, ButtonTone, button_sized};
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickerPart {
    Sv,
    Hue,
}

/// 取色器尺寸：皮肤调色盘与通用取色器共用。
pub const COLOR_PICKER_POPUP_W: f32 = 252.0;
pub const COLOR_PICKER_POPUP_H: f32 = 320.0;
pub const COLOR_PICKER_SV_H: f32 = 142.0;
pub const COLOR_PICKER_TRACK_H: f32 = 14.0;
pub const COLOR_PICKER_HANDLE_W: f32 = 3.0;
pub const COLOR_PICKER_DOT: f32 = 12.0;
pub const COLOR_PICKER_DOT_CORE: f32 = 4.0;
pub const COLOR_PICKER_SWATCH: f32 = 18.0;
pub const COLOR_PICKER_PREVIEW_H: f32 = 30.0;

pub struct AuxColorPicker {
    hsv: (f32, f32, f32),
    pub sv_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub hue_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub drag: Option<PickerPart>,
}

impl AuxColorPicker {
    pub fn new(color: u32) -> Self {
        Self {
            hsv: rgb_to_hsv(
                ((color >> 24) & 0xFF) as u8,
                ((color >> 16) & 0xFF) as u8,
                ((color >> 8) & 0xFF) as u8,
            ),
            sv_bounds: Rc::new(Cell::new(Bounds::default())),
            hue_bounds: Rc::new(Cell::new(Bounds::default())),
            drag: None,
        }
    }

    pub fn set_color(&mut self, color: u32) {
        self.hsv = rgb_to_hsv(
            ((color >> 24) & 0xFF) as u8,
            ((color >> 16) & 0xFF) as u8,
            ((color >> 8) & 0xFF) as u8,
        );
    }

    pub fn hsv(&self) -> (f32, f32, f32) {
        self.hsv
    }

    pub fn color(&self) -> u32 {
        let (r, g, b) = hsv_to_rgb(self.hsv.0, self.hsv.1, self.hsv.2);
        (u32::from(r) << 24) | (u32::from(g) << 16) | (u32::from(b) << 8) | 0xFF
    }

    pub fn apply(&mut self, part: PickerPart, position: Point<Pixels>, window: &Window) {
        let bounds = match part {
            PickerPart::Sv => self.sv_bounds.get(),
            PickerPart::Hue => self.hue_bounds.get(),
        };
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let x = f32::from(position.x);
        let y = f32::from(position.y);
        let origin_x = f32::from(bounds.origin.x);
        let origin_y = f32::from(bounds.origin.y);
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
        let nx = ((x - ox) / w).clamp(0.0, 1.0);
        let ny = ((y - oy) / h).clamp(0.0, 1.0);
        match part {
            PickerPart::Sv => {
                self.hsv.1 = nx;
                self.hsv.2 = 1.0 - ny;
            }
            PickerPart::Hue => self.hsv.0 = nx,
        }
    }
}

pub type ColorApply = Rc<dyn Fn(&mut Shell, &mut Window, &mut Context<Shell>, u32)>;
pub type ColorClose = Rc<dyn Fn(&mut Shell, &mut Context<Shell>)>;

/// 弹层内容；调用方负责 absolute 定位和开关状态。
pub fn color_picker_popup(
    _shell: &Shell,
    picker: &Entity<AuxColorPicker>,
    on_apply: ColorApply,
    on_close: ColorClose,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let (hue, saturation, value) = picker.read(cx).hsv();
    let color = picker.read(cx).color();
    let pure_hue = hsla(hue, 1.0, 0.5, 1.0);
    let hex = format!(
        "#{:02X}{:02X}{:02X}",
        (color >> 24) & 0xFF,
        (color >> 16) & 0xFF,
        (color >> 8) & 0xFF
    );
    let sv_bounds = picker.read(cx).sv_bounds.clone();
    let sv_canvas = canvas(move |bounds, _, _| sv_bounds.set(bounds), |_, _, _, _| {}).size_full();
    let hue_bounds = picker.read(cx).hue_bounds.clone();
    let hue_canvas =
        canvas(move |bounds, _, _| hue_bounds.set(bounds), |_, _, _, _| {}).size_full();
    let move_picker = {
        let picker = picker.clone();
        cx.listener(move |_, event: &MouseMoveEvent, window, cx| {
            if event.pressed_button == Some(MouseButton::Left)
                && picker.read(cx).drag == Some(PickerPart::Sv)
            {
                picker.update(cx, |state, cx| {
                    state.apply(PickerPart::Sv, event.position, window);
                    cx.notify();
                });
                cx.notify();
            }
        })
    };
    let close = on_close.clone();
    let picker_for_apply = picker.clone();
    let apply = {
        let on_apply = on_apply.clone();
        let on_close = on_close.clone();
        move |this: &mut Shell, window: &mut Window, cx: &mut Context<Shell>| {
            let color = picker_for_apply.read(cx).color();
            on_apply(this, window, cx, color);
            on_close(this, cx);
        }
    };
    div()
        .id("aux-color-picker")
        .occlude()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        )
        .child(
            Surface::card()
                .p(px(spacing::N10))
                .w(px(COLOR_PICKER_POPUP_W))
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .shadow_md()
                .child(
                    div()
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
                        .child(div().absolute().top_0().left_0().right_0().bottom_0().bg(
                            linear_gradient(
                                180.,
                                linear_color_stop(hsla(0., 0., 0., 0.), 0.),
                                linear_color_stop(hsla(0., 0., 0., 1.), 1.),
                            ),
                        ))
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
                            cx.listener({
                                let picker = picker.clone();
                                move |_, event: &MouseDownEvent, window, cx| {
                                    picker.update(cx, |state, cx| {
                                        state.drag = Some(PickerPart::Sv);
                                        state.apply(PickerPart::Sv, event.position, window);
                                        cx.notify();
                                    });
                                    cx.notify();
                                }
                            }),
                        )
                        .on_mouse_move(move_picker)
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener({
                                let picker = picker.clone();
                                move |_, _, _, cx| {
                                    picker.update(cx, |state, cx| {
                                        state.drag = None;
                                        cx.notify();
                                    });
                                }
                            }),
                        ),
                )
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(COLOR_PICKER_TRACK_H))
                        .rounded(px(radius::XS))
                        .overflow_hidden()
                        .cursor_pointer()
                        .flex()
                        .children((0..48).map(|index| {
                            div()
                                .flex_1()
                                .h_full()
                                .bg(hsla(index as f32 / 47.0, 1., 0.5, 1.))
                                .into_any_element()
                        }))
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
                            cx.listener({
                                let picker = picker.clone();
                                move |_, event: &MouseDownEvent, window, cx| {
                                    picker.update(cx, |state, cx| {
                                        state.drag = Some(PickerPart::Hue);
                                        state.apply(PickerPart::Hue, event.position, window);
                                        cx.notify();
                                    });
                                    cx.notify();
                                }
                            }),
                        )
                        .on_mouse_move({
                            let picker = picker.clone();
                            cx.listener(move |_, event: &MouseMoveEvent, window, cx| {
                                if event.pressed_button == Some(MouseButton::Left)
                                    && picker.read(cx).drag == Some(PickerPart::Hue)
                                {
                                    picker.update(cx, |state, cx| {
                                        state.apply(PickerPart::Hue, event.position, window);
                                        cx.notify();
                                    });
                                    cx.notify();
                                }
                            })
                        })
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener({
                                let picker = picker.clone();
                                move |_, _, _, cx| {
                                    picker.update(cx, |state, cx| {
                                        state.drag = None;
                                        cx.notify();
                                    });
                                }
                            }),
                        ),
                )
                .child(
                    Surface::outline()
                        .w_full()
                        .h(px(COLOR_PICKER_PREVIEW_H))
                        .rounded(px(radius::XS))
                        .bg(rgba(color)),
                )
                .child(
                    Surface::page()
                        .w_full()
                        .px(px(spacing::N8))
                        .py(px(spacing::N4))
                        .rounded(px(radius::XS))
                        .border_0()
                        .child(
                            div()
                                .text_size(px(font::MD))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba(color))
                                .child(t!("common.action.textPreview").to_string()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .child(
                            Surface::outline()
                                .size(px(COLOR_PICKER_SWATCH))
                                .rounded(px(radius::XXS))
                                .bg(rgba(color)),
                        )
                        .child(Text::new(hex).size(TextSize::Sm).tone(TextTone::Secondary))
                        .child(div().flex_1())
                        .child(
                            button_sized(
                                "aux-color-apply",
                                ButtonTone::Primary,
                                ButtonSize::Sm,
                                false,
                                cx,
                            )
                            .on_click(cx.listener(move |this, _, window, cx| {
                                apply(this, window, cx);
                            }))
                            .child(t!("common.action.apply").to_string()),
                        )
                        .child(
                            button_sized(
                                "aux-color-cancel",
                                ButtonTone::Secondary,
                                ButtonSize::Sm,
                                false,
                                cx,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| close(this, cx)))
                            .child(t!("common.action.cancel").to_string()),
                        ),
                ),
        )
        .into_any_element()
}

pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= f32::EPSILON {
        0.0
    } else if max == r {
        (((g - b) / delta).rem_euclid(6.0)) / 6.0
    } else if max == g {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    let saturation = if max <= f32::EPSILON {
        0.0
    } else {
        delta / max
    };
    (hue.clamp(0.0, 1.0), saturation, max)
}

pub fn hsv_to_rgb(hue: f32, saturation: f32, value: f32) -> (u8, u8, u8) {
    let hue = hue.rem_euclid(1.0) * 6.0;
    let sector = hue.floor() as i32;
    let fraction = hue - hue.floor();
    let p = value * (1.0 - saturation);
    let q = value * (1.0 - saturation * fraction);
    let t = value * (1.0 - saturation * (1.0 - fraction));
    let (r, g, b) = match sector {
        0 => (value, t, p),
        1 => (q, value, p),
        2 => (p, value, t),
        3 => (p, q, value),
        4 => (t, p, value),
        _ => (value, p, q),
    };
    (
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    )
}
