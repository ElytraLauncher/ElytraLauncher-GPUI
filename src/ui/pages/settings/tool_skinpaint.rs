//! 工具箱：皮肤绘画（展开图逐像素编辑）。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::{Shell, build_skin_image};
use crate::ui::theme::*;

/// 皮肤调色板（RGBA）。
const SKIN_COLORS: [u32; 16] = [
    0x000000FF, 0xFFFFFFFF, 0x808080FF, 0xC0C0C0FF, 0xFF5555FF, 0xFFAA00FF, 0xFFFF55FF, 0x55FF55FF,
    0x00AAAAFF, 0x5555FFFF, 0xAA00AAFF, 0xFF55FFFF, 0x8B5A2BFF, 0xC68642FF, 0xE0AC69FF, 0x3E7A3EFF,
];

fn to_bgra(color: u32) -> [u8; 4] {
    let r = (color >> 24) as u8;
    let g = (color >> 16) as u8;
    let b = (color >> 8) as u8;
    let a = color as u8;
    [b, g, r, a]
}

impl Shell {
    fn skin_apply(&mut self, position: Point<Pixels>, erase: bool, cx: &mut Context<Self>) {
        let bounds = self.skin_bounds.get();
        let rel_x = f32::from(position.x) - f32::from(bounds.origin.x);
        let rel_y = f32::from(position.y) - f32::from(bounds.origin.y);
        if rel_x < 0.0 || rel_y < 0.0 || rel_x >= 512.0 || rel_y >= 512.0 {
            return;
        }
        let px = (rel_x / 8.0) as usize;
        let py = (rel_y / 8.0) as usize;
        if px >= 64 || py >= 64 {
            return;
        }
        let offset = (py * 64 + px) * 4;
        let color = if erase {
            [0u8, 0, 0, 0]
        } else {
            to_bgra(self.skin_color)
        };
        if self.skin_pixels[offset..offset + 4] == color {
            return;
        }
        self.skin_pixels[offset..offset + 4].copy_from_slice(&color);
        self.skin_image = build_skin_image(&self.skin_pixels);
        cx.notify();
    }

    fn skin_push_undo(&mut self) {
        if self.skin_undo.len() >= 30 {
            self.skin_undo.remove(0);
        }
        self.skin_undo.push(self.skin_pixels.clone());
    }

    pub(crate) fn tool_skinpaint_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let bounds = self.skin_bounds.clone();

        let tool_button = |id: &'static str,
                           label: String,
                           active: bool,
                           _cx: &mut Context<Self>|
         -> Stateful<Div> {
            div()
                .id(SharedString::from(format!("skin-tool-{id}")))
                .px(px(10.))
                .py(px(4.))
                .rounded(px(radius::SM))
                .border_1()
                .border_color(if active {
                    rgba(palette.brand)
                } else {
                    rgba(palette.border_default)
                })
                .bg(if active {
                    rgba(palette.brand_bg)
                } else {
                    rgba(0x00000000)
                })
                .cursor_pointer()
                .text_size(px(12.))
                .text_color(if active {
                    rgba(palette.brand)
                } else {
                    rgba(palette.text_secondary)
                })
                .child(label)
        };

        let brush = tool_button(
            "brush",
            t!("tools.skinpainter.brush").to_string(),
            !self.skin_eraser,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.skin_eraser = false;
            cx.notify();
        }));
        let eraser = tool_button(
            "eraser",
            t!("tools.skinpainter.eraser").to_string(),
            self.skin_eraser,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.skin_eraser = true;
            cx.notify();
        }));
        let undo = tool_button("undo", t!("tools.skinpainter.undo").to_string(), false, cx)
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(pixels) = this.skin_undo.pop() {
                    this.skin_pixels = pixels;
                    this.skin_image = build_skin_image(&this.skin_pixels);
                }
                cx.notify();
            }));
        let clear = tool_button(
            "clear",
            t!("tools.skinpainter.clear").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.skin_push_undo();
            this.skin_pixels = vec![0u8; 64 * 64 * 4];
            this.skin_image = build_skin_image(&this.skin_pixels);
            cx.notify();
        }));

        let swatches: Vec<AnyElement> = SKIN_COLORS
            .iter()
            .map(|color| {
                let active = self.skin_color == *color && !self.skin_eraser;
                div()
                    .id(SharedString::from(format!("skin-color-{color:08x}")))
                    .size(px(22.))
                    .rounded(px(4.))
                    .bg(rgba(*color))
                    .border_1()
                    .border_color(if active {
                        rgba(palette.brand)
                    } else {
                        rgba(palette.border_default)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.skin_color = *color;
                        this.skin_eraser = false;
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();

        let image = self.skin_image.clone();
        let canvas_layer = canvas(
            move |element_bounds, _, _| {
                bounds.set(element_bounds);
            },
            |_, _, _, _| {},
        );

        let draw_surface = div()
            .relative()
            .w(px(512.))
            .h(px(512.))
            .border_1()
            .border_color(rgba(palette.border_default))
            .rounded(px(4.))
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(canvas_layer),
            )
            .child(match image {
                Some(image) => img(ImageSource::Render(image))
                    .size(px(512.))
                    .into_any_element(),
                None => div().size(px(512.)).into_any_element(),
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.skin_push_undo();
                    this.skin_drag = true;
                    this.skin_apply(event.position, this.skin_eraser, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.skin_push_undo();
                    this.skin_apply(event.position, true, cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.skin_drag {
                    this.skin_apply(event.position, this.skin_eraser, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.skin_drag = false;
                    cx.notify();
                }),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(brush)
                    .child(eraser)
                    .child(undo)
                    .child(clear)
                    .child(div().flex_1())
                    .child(
                        div()
                            .size(px(20.))
                            .rounded(px(4.))
                            .bg(if self.skin_eraser {
                                rgba(0x00000000)
                            } else {
                                rgba(self.skin_color)
                            })
                            .border_1()
                            .border_color(rgba(palette.border_default)),
                    ),
            )
            .child(div().flex().flex_wrap().gap(px(6.)).children(swatches))
            .child(draw_surface)
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("tools.skinpainter.hint").to_string()),
            )
            .into_any_element()
    }
}
