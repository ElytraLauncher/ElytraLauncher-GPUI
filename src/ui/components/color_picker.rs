//! 复用皮肤绘画器样式的轻量 HSV 调色器（无 alpha），供 MOTD/物品颜色使用。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::color::{hsv_to_rgb, picker_fraction, rgb_to_hsv};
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

/// 取色器 SV 区底板；调用方负责叠加 canvas 与指针。
pub fn color_picker_sv_surface(hue: f32) -> Div {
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
            linear_color_stop(hsla(hue, 1., 0.5, 1.), 1.),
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
}

pub fn color_picker_sv_marker(saturation: f32, value: f32) -> Div {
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
        )
}

/// 色相/透明度滑轨底板；调用方叠加渐变、canvas 与指针。
pub fn color_picker_track_surface() -> Div {
    div()
        .relative()
        .w_full()
        .h(px(COLOR_PICKER_TRACK_H))
        .rounded(px(radius::XS))
        .overflow_hidden()
        .cursor_pointer()
}

pub fn color_picker_track_handle(fraction: f32) -> Div {
    div()
        .absolute()
        .left(relative(fraction))
        .top_0()
        .ml(px(-(COLOR_PICKER_HANDLE_W / 2.0)))
        .w(px(COLOR_PICKER_HANDLE_W))
        .h_full()
        .bg(rgba(0xFFFFFFFF))
        .border_1()
        .border_color(rgba(0x00000080))
}

pub fn color_picker_hue_segments() -> Vec<AnyElement> {
    (0..48)
        .map(|index| {
            div()
                .flex_1()
                .h_full()
                .bg(hsla(index as f32 / 47.0, 1., 0.5, 1.))
                .into_any_element()
        })
        .collect()
}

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
        let Some((nx, ny)) = picker_fraction(bounds, position, window.scale_factor()) else {
            return;
        };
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
                    color_picker_sv_surface(hue)
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full()
                                .child(sv_canvas),
                        )
                        .child(color_picker_sv_marker(saturation, value))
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
                    color_picker_track_surface()
                        .flex()
                        .children(color_picker_hue_segments())
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full()
                                .child(hue_canvas),
                        )
                        .child(color_picker_track_handle(hue))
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

