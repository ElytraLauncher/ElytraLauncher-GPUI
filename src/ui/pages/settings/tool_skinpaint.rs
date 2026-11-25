//! 工具箱：皮肤绘画器（对齐 Tauri SkinPainterTool 布局：工具栏 / 画布 / 预览 / 底栏四张卡）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{Shell, SkinEditMode, SkinTool};
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::components::controls;
use crate::ui::theme::*;

/// 皮肤调色板（RGBA）。
const SKIN_COLORS: [u32; 16] = [
    0x000000FF, 0xFFFFFFFF, 0x808080FF, 0xC0C0C0FF, 0xFF5555FF, 0xFFAA00FF, 0xFFFF55FF, 0x55FF55FF,
    0x00AAAAFF, 0x5555FFFF, 0xAA00AAFF, 0xFF55FFFF, 0x8B5A2BFF, 0xC68642FF, 0xE0AC69FF, 0x3E7A3EFF,
];

/// 部位标注（对齐 Tauri EDITOR_REGIONS：x/y/w/h 为 64 皮肤像素坐标）。
const REGIONS: [(u32, u32, u32, u32, u32); 12] = [
    (0, 0, 32, 16, 0xF59E0BFF),
    (32, 0, 32, 16, 0xFCD34DFF),
    (0, 16, 16, 16, 0xEF4444FF),
    (16, 16, 24, 16, 0x4F8EF7FF),
    (40, 16, 16, 16, 0x10B981FF),
    (0, 32, 16, 16, 0xFCA5A5FF),
    (16, 32, 24, 16, 0x93C5FDFF),
    (40, 32, 16, 16, 0x6EE7B7FF),
    (0, 48, 16, 16, 0xF9A8D4FF),
    (16, 48, 16, 16, 0xEC4899FF),
    (32, 48, 16, 16, 0x8B5CF6FF),
    (48, 48, 16, 16, 0xC4B5FDFF),
];

const CANVAS_W: f32 = 400.0;
const CANVAS_H: f32 = 340.0;

impl Shell {
    fn paint_card(&self, content: AnyElement) -> AnyElement {
        div()
            .rounded(px(radius::LG))
            .bg(rgba(self.palette.surface_card))
            .shadow_sm()
            .overflow_hidden()
            .child(content)
            .into_any_element()
    }

    fn skin_apply_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let bounds = self.skin.bounds.get();
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let unit = self.skin.canvas_scale.max(2.0);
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

    fn paint_tool(
        &self,
        id: &'static str,
        icon: IconName,
        tool: SkinTool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active = self.skin.tool == tool;
        ui_button(
            self,
            SharedString::from(format!("paint-tool-{id}")),
            if active {
                ButtonTone::Primary
            } else {
                ButtonTone::Ghost
            },
            false,
            cx,
        )
        .size(px(size::PAINT_TOOL))
        .px(px(0.))
        .rounded(px(radius::MD))
        .activate(cx, move |this, _, cx| {
            this.skin.tool = tool;
            cx.notify();
        })
        .child(Icon::new(icon).size(px(size::ICON_ACTION)))
        .into_any_element()
    }

    pub(crate) fn tool_skinpaint_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let bounds = self.skin.bounds.clone();
        let scale = self.skin.canvas_scale.max(2.0);
        let image_side = 64.0 * scale;

        // ── 顶栏 ──
        let mode = |index: usize, label: String, selected: bool| -> Stateful<Div> {
            div()
                .id(SharedString::from(format!("paint-mode-{index}")))
                .h(px(30.))
                .px(px(spacing::N10))
                .flex()
                .items_center()
                .rounded(px(radius::SM))
                .cursor_pointer()
                .text_size(px(font::BASE))
                .text_color(rgba(if selected {
                    palette.text_primary
                } else {
                    palette.text_secondary
                }))
                .bg(rgba(if selected {
                    palette.surface_page
                } else {
                    color::TRANSPARENT
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.skin.edit_mode = if index == 0 {
                        SkinEditMode::Flat
                    } else {
                        SkinEditMode::Model
                    };
                    if index == 1 {
                        this.rerender_paint3d();
                    }
                    cx.notify();
                }))
                .child(label)
        };
        let model = |slim: bool, label: String, selected: bool| -> Stateful<Div> {
            div()
                .id(SharedString::from(format!("paint-model-{slim}")))
                .h(px(30.))
                .px(px(spacing::N10))
                .flex()
                .items_center()
                .rounded(px(radius::SM))
                .cursor_pointer()
                .text_size(px(font::BASE))
                .text_color(rgba(if selected {
                    palette.text_primary
                } else {
                    palette.text_secondary
                }))
                .bg(rgba(if selected {
                    palette.surface_page
                } else {
                    color::TRANSPARENT
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.skin.slim = slim;
                    this.rerender_paint3d();
                    cx.notify();
                }))
                .child(label)
        };
        let import = ui_button(self, "paint-import", ButtonTone::Secondary, false, cx)
            .gap(px(spacing::N6))
            .h(px(size::INPUT_H))
            .px(px(spacing::N14))
            .flex_none()
            .activate(cx, |this, _, cx| this.import_skin_editor(cx))
            .child(Icon::new(IconName::Upload).size(px(size::ICON_SM)))
            .child(t!("tools.skinpainter.import").to_string());
        let export = ui_button(self, "paint-export", ButtonTone::Primary, false, cx)
            .gap(px(spacing::N6))
            .h(px(size::INPUT_H))
            .px(px(spacing::N14))
            .flex_none()
            .activate(cx, |this, _, cx| this.export_skin_editor(cx))
            .child(Icon::new(IconName::Download).size(px(size::ICON_SM)))
            .child(t!("tools.skinpainter.export").to_string());
        let header = div()
            .flex()
            .items_start()
            .gap(px(spacing::N8))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N3))
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .text_size(px(font::LG))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(palette.text_primary))
                            .child(t!("tools.skinpainter.title").to_string()),
                    )
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.text_tertiary))
                            .child(t!("tools.skinpainter.hintLine").to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(
                        div()
                            .flex()
                            .gap(px(spacing::N2))
                            .p(px(spacing::N2))
                            .rounded(px(radius::MD))
                            .bg(rgba(palette.surface_hover))
                            .child(mode(
                                0,
                                t!("tools.skinpainter.mode2d").to_string(),
                                self.skin.edit_mode == SkinEditMode::Flat,
                            ))
                            .child(mode(
                                1,
                                t!("tools.skinpainter.mode3d").to_string(),
                                self.skin.edit_mode == SkinEditMode::Model,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(spacing::N2))
                            .p(px(spacing::N2))
                            .rounded(px(radius::MD))
                            .bg(rgba(palette.surface_hover))
                            .child(model(
                                false,
                                t!("skin.studio.model.classic").to_string(),
                                !self.skin.slim,
                            ))
                            .child(model(
                                true,
                                t!("skin.studio.model.slim").to_string(),
                                self.skin.slim,
                            )),
                    )
                    .child(import)
                    .child(export),
            );

        // ── 左工具栏 ──
        let tools = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N6))
            .p(px(spacing::N6))
            .child(self.paint_tool("brush", IconName::Palette, SkinTool::Brush, cx))
            .child(self.paint_tool("eraser", IconName::Delete, SkinTool::Eraser, cx))
            .child(self.paint_tool("fill", IconName::Square, SkinTool::Fill, cx))
            .child(self.paint_tool("picker", IconName::Eye, SkinTool::Picker, cx))
            .child(self.paint_tool("hand", IconName::Maximize, SkinTool::Hand, cx));
        let tools_card = self.paint_card(tools.into_any_element());

        // ── 画布卡 ──
        let image = self.skin.image.clone();
        let canvas_bounds = canvas(
            move |element_bounds, _, _| {
                bounds.set(element_bounds);
            },
            |_, _, _, _| {},
        );
        let mut surface = div()
            .relative()
            .w(px(CANVAS_W))
            .h(px(CANVAS_H))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(palette.canvas_checker))
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(canvas_bounds),
            );
        if let Some(image) = image {
            surface = surface.child(
                img(ImageSource::Render(image))
                    .w(px(image_side))
                    .h(px(image_side))
                    .into_any_element(),
            );
        }
        // 部位标注：图像居中偏移后按 64 坐标铺彩色框
        let offset_x = (CANVAS_W - image_side) / 2.0;
        let offset_y = (CANVAS_H - image_side) / 2.0;
        if self.skin.show_grid {
            for (x, y, w, h, color) in REGIONS {
                surface = surface.child(
                    div()
                        .absolute()
                        .left(px(offset_x + x as f32 * scale))
                        .top(px(offset_y + y as f32 * scale))
                        .w(px(w as f32 * scale))
                        .h(px(h as f32 * scale))
                        .border_1()
                        .border_color(rgba(color))
                        .into_any_element(),
                );
            }
        }
        let surface = surface
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if this.skin.tool == SkinTool::Hand {
                        return;
                    }
                    this.begin_skin_stroke();
                    this.skin.painting = true;
                    this.skin_apply_at(event.position, cx);
                    this.push_sys_log(format!(
                        "paint click at ({:.0},{:.0}) bounds=({:.0},{:.0},{:.0},{:.0})",
                        f32::from(event.position.x),
                        f32::from(event.position.y),
                        f32::from(this.skin.bounds.get().origin.x),
                        f32::from(this.skin.bounds.get().origin.y),
                        f32::from(this.skin.bounds.get().size.width),
                        f32::from(this.skin.bounds.get().size.height),
                    ));
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.skin.painting && event.pressed_button == Some(MouseButton::Left) {
                    this.skin_apply_at(event.position, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.skin.painting {
                        this.skin.painting = false;
                        cx.notify();
                    }
                }),
            );
        let canvas_card = self.paint_card(surface.into_any_element());

        // ── 右侧预览卡（3D 预览 + 动画按钮） ──
        let preview_bounds = self.skin.paint_bounds.clone();
        let preview_canvas = canvas(
            move |element_bounds, _, _| {
                preview_bounds.set(element_bounds);
            },
            |_, _, _, _| {},
        );
        let preview_image = self.skin.paint_preview.clone().map(|image| {
            img(ImageSource::Render(image))
                .object_fit(ObjectFit::Contain)
                .w_full()
                .h_full()
                .into_any_element()
        });
        let preview_area = div()
            .relative()
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(preview_canvas),
            )
            .children(preview_image)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if this.skin.edit_mode == SkinEditMode::Model {
                        this.pick_paint3d(event.position, cx);
                    } else {
                        this.skin.preview_drag =
                            Some((f32::from(event.position.x), f32::from(event.position.y)));
                        cx.notify();
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.skin.preview_drag =
                        Some((f32::from(event.position.x), f32::from(event.position.y)));
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let dragging = event.pressed_button == Some(MouseButton::Right)
                    || (this.skin.edit_mode == SkinEditMode::Flat
                        && event.pressed_button == Some(MouseButton::Left));
                if !dragging {
                    this.skin.preview_drag = None;
                    return;
                }
                let Some((last_x, last_y)) = this.skin.preview_drag else {
                    this.skin.preview_drag =
                        Some((f32::from(event.position.x), f32::from(event.position.y)));
                    return;
                };
                let dx = f32::from(event.position.x) - last_x;
                let dy = f32::from(event.position.y) - last_y;
                this.skin.paint_yaw -= dx * 0.008;
                this.skin.paint_pitch = (this.skin.paint_pitch + dy * 0.008).clamp(-1.45, 1.45);
                this.skin.preview_drag =
                    Some((f32::from(event.position.x), f32::from(event.position.y)));
                if this.skin.last_render.elapsed().as_millis() >= 45 {
                    this.skin.last_render = std::time::Instant::now();
                    this.rerender_paint3d();
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Right,
                cx.listener(|this, _, _, cx| {
                    this.skin.preview_drag = None;
                    cx.notify();
                }),
            );
        let anim_labels = [
            t!("skin.studio.anim.none").to_string(),
            t!("skin.studio.anim.idle").to_string(),
            t!("skin.studio.anim.walk").to_string(),
        ];
        let anim_buttons: Vec<AnyElement> = anim_labels
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let active = self.skin.animation == index;
                div()
                    .id(SharedString::from(format!("paint-anim-{index}")))
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .py(px(spacing::N5))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .text_size(px(font::SM))
                    .text_color(rgba(if active {
                        palette.text_primary
                    } else {
                        palette.text_secondary
                    }))
                    .bg(rgba(if active {
                        palette.surface_card
                    } else {
                        color::TRANSPARENT
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.skin.animation = index;
                        cx.notify();
                    }))
                    .child(label.clone())
                    .into_any_element()
            })
            .collect();
        let preview_card = self.paint_card(
            div()
                .flex()
                .flex_col()
                .h(px(CANVAS_H))
                .w(px(200.))
                .p(px(spacing::N10))
                .gap(px(spacing::N8))
                .child(preview_area)
                .child(
                    div()
                        .flex()
                        .gap(px(spacing::N2))
                        .p(px(spacing::N2))
                        .rounded(px(radius::MD))
                        .bg(rgba(palette.surface_hover))
                        .children(anim_buttons),
                )
                .into_any_element(),
        );

        // ── 底栏卡 ──
        let swatches: Vec<AnyElement> = SKIN_COLORS
            .iter()
            .map(|color| {
                let active = self.skin.color == *color && self.skin.tool != SkinTool::Eraser;
                div()
                    .id(SharedString::from(format!("paint-color-{color:08x}")))
                    .size(px(size::ICON_MD))
                    .rounded(px(radius::XXS))
                    .bg(rgba(*color))
                    .border_1()
                    .border_color(if active {
                        rgba(palette.brand)
                    } else {
                        rgba(palette.border_default)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.skin.color = *color;
                        this.skin.tool = SkinTool::Brush;
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        let current_color = div()
            .size(px(size::ICON_BOX_XL))
            .rounded(px(radius::SM))
            .bg(rgba(self.skin.color))
            .border_1()
            .border_color(rgba(palette.border_default));
        let size_label = format!("{} px", self.skin.brush_size);
        let size_buttons: Vec<AnyElement> = [1usize, 2, 3]
            .iter()
            .map(|size| {
                let active = self.skin.brush_size == *size;
                let value = *size;
                div()
                    .id(SharedString::from(format!("paint-size-{value}")))
                    .px(px(spacing::N7))
                    .py(px(spacing::N2))
                    .rounded(px(radius::XS))
                    .border_1()
                    .border_color(rgba(if active {
                        palette.brand
                    } else {
                        palette.border_default
                    }))
                    .bg(rgba(if active {
                        palette.brand_bg
                    } else {
                        color::TRANSPARENT
                    }))
                    .cursor_pointer()
                    .text_size(px(font::XS))
                    .text_color(rgba(if active {
                        palette.brand
                    } else {
                        palette.text_secondary
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.skin.brush_size = value;
                        cx.notify();
                    }))
                    .child(format!("{value}px"))
                    .into_any_element()
            })
            .collect();
        let grid_toggle = {
            let active = self.skin.show_grid;
            div()
                .id("paint-grid-toggle")
                .flex()
                .items_center()
                .justify_center()
                .size(px(size::ICON_BOX_XL))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .bg(rgba(if active {
                    palette.brand
                } else {
                    color::TRANSPARENT
                }))
                .text_color(rgba(if active {
                    palette.text_inverse
                } else {
                    palette.text_secondary
                }))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.skin.show_grid = !this.skin.show_grid;
                    this.rebuild_flat_image();
                    cx.notify();
                }))
                .child(Icon::new(IconName::LayoutGrid).size(px(size::ICON_MD)))
        };
        let flat = |id: &'static str, icon: IconName, cx: &Context<Shell>| -> Stateful<Div> {
            ui_button(
                self,
                SharedString::from(format!("paint-flat-{id}")),
                ButtonTone::Ghost,
                false,
                cx,
            )
            .size(px(size::INPUT_H))
            .px(px(0.))
            .child(Icon::new(icon).size(px(size::ICON_SM)))
        };
        let undo = flat("undo", IconName::Undo, cx).activate(cx, |this, _, cx| {
            this.undo_skin();
            cx.notify();
        });
        let redo = flat("redo", IconName::Redo, cx).activate(cx, |this, _, cx| {
            this.redo_skin();
            cx.notify();
        });
        let zoom_out = flat("zoom-out", IconName::Minus, cx).activate(cx, |this, _, cx| {
            this.skin.canvas_scale = (this.skin.canvas_scale / 1.25).clamp(2.0, 32.0);
            this.rebuild_flat_image();
            cx.notify();
        });
        let zoom_in = flat("zoom-in", IconName::Plus, cx).activate(cx, |this, _, cx| {
            this.skin.canvas_scale = (this.skin.canvas_scale * 1.25).clamp(2.0, 32.0);
            this.rebuild_flat_image();
            cx.notify();
        });
        let fit = flat("fit", IconName::Maximize, cx).activate(cx, |this, _, cx| {
            this.skin.canvas_scale = 6.0;
            this.rebuild_flat_image();
            cx.notify();
        });
        let zoom_label = div()
            .w(px(34.))
            .text_size(px(font::SM))
            .text_color(rgba(palette.text_secondary))
            .child(format!("{}×", (scale).round() as u32));
        let footer = self.paint_card(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .h(px(64.))
                .px(px(spacing::N12))
                .child(current_color)
                .child(div().w(px(90.)).child(controls::slider(
                    self,
                    &self.skin.alpha_slider,
                    false,
                )))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N2))
                        .children(size_buttons)
                        .child(
                            div()
                                .ml(px(spacing::N4))
                                .text_size(px(font::SM))
                                .text_color(rgba(palette.text_tertiary))
                                .child(size_label),
                        ),
                )
                .child(grid_toggle)
                .child(undo)
                .child(redo)
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .w(px(148.))
                        .gap(px(spacing::N2))
                        .children(swatches),
                )
                .child(zoom_out)
                .child(zoom_label)
                .child(zoom_in)
                .child(fit)
                .into_any_element(),
        );

        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(spacing::N10))
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .w_full()
                    .gap(px(spacing::N10))
                    .child(tools_card)
                    .child(canvas_card)
                    .child(preview_card),
            )
            .child(footer)
            .into_any_element()
    }
}
