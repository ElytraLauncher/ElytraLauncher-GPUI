//! 工具箱：皮肤绘画器（对齐 Tauri SkinPainterTool 布局：工具栏 / 画布 / 预览 / 底栏四张卡）。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{PaintPickerPart, PopupId, Shell, SkinEditMode, SkinTool};
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::components::controls;
use crate::ui::theme::*;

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

type PaintAction = Rc<dyn Fn(&mut Shell, &mut Context<Shell>)>;

/// 与 `REGIONS` 一一对应的部位名。
const REGION_KEYS: [&str; 12] = [
    "tools.skinpainter.regions.head",
    "tools.skinpainter.regions.hat",
    "tools.skinpainter.regions.rightLeg",
    "tools.skinpainter.regions.body",
    "tools.skinpainter.regions.rightArm",
    "tools.skinpainter.regions.rightPants",
    "tools.skinpainter.regions.jacket",
    "tools.skinpainter.regions.rightSleeve",
    "tools.skinpainter.regions.leftPants",
    "tools.skinpainter.regions.leftLeg",
    "tools.skinpainter.regions.leftArm",
    "tools.skinpainter.regions.leftSleeve",
];

impl Shell {
    fn paint_card(&self, content: AnyElement) -> AnyElement {
        div()
            .rounded(px(radius::LG))
            .bg(rgba(self.palette.surface_card))
            .shadow_sm()
            .child(content)
            .into_any_element()
    }

    fn paint_fill_card(&self, content: AnyElement) -> AnyElement {
        div()
            .h_full()
            .min_h(px(0.))
            .rounded(px(radius::LG))
            .bg(rgba(self.palette.surface_card))
            .shadow_sm()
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
        .activate(cx, move |this, window, cx| {
            window.focus(&this.focus_handle, cx);
            this.skin.tool = tool;
            cx.notify();
        })
        .child(Icon::new(icon).size(px(size::ICON_ACTION)))
        .into_any_element()
    }

    pub(crate) fn tool_skinpaint_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let bounds = self.skin.bounds.clone();
        let canvas_size = bounds.get().size;
        let fit_scale = (f32::from(canvas_size.width).min(f32::from(canvas_size.height)) / 64.0)
            .floor()
            .clamp(2.0, 32.0);
        let scale = if self.skin.auto_fit && f32::from(canvas_size.width) > 0.0 {
            fit_scale
        } else {
            self.skin.canvas_scale.max(2.0)
        };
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
                    } else {
                        this.rebuild_flat_image();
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
            .w_full()
            .min_w(px(0.))
            .overflow_hidden()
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
                            .min_w(px(0.))
                            .overflow_hidden()
                            .truncate()
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.text_tertiary))
                            .child(t!("tools.skinpainter.hintLine").to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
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
            .gap(px(spacing::N4))
            .p(px(spacing::N4))
            .child(self.paint_tool("brush", IconName::Brush, SkinTool::Brush, cx))
            .child(self.paint_tool("eraser", IconName::Eraser, SkinTool::Eraser, cx))
            .child(self.paint_tool("fill", IconName::PaintBucket, SkinTool::Fill, cx))
            .child(self.paint_tool("picker", IconName::Pipette, SkinTool::Picker, cx))
            .child(self.paint_tool("hand", IconName::Hand, SkinTool::Hand, cx));
        let tools_card = self.paint_card(tools.into_any_element());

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
                                .px(px(3.))
                                .py(px(1.))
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
            .bg(rgba(palette.canvas_checker))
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
                    window.focus(&this.focus_handle, cx);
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

        // ── 右侧预览卡（3D 预览 + 动画按钮） ──
        let preview_bounds = self.skin.paint_bounds.clone();
        let preview_bounds_cell = self.skin.paint_bounds.clone();
        let preview_canvas = canvas(
            move |element_bounds, _, _| {
                preview_bounds_cell.set(element_bounds);
            },
            |_, _, _, _| {},
        )
        .size_full();
        let preview_size = preview_bounds.get().size;
        let preview_base = (f32::from(preview_size.width) / 160.0)
            .min(f32::from(preview_size.height) / 288.0)
            * self.skin.paint_zoom.max(0.1);
        let preview_image = self.skin.paint_preview.clone().map(|image| {
            let image = img(ImageSource::Render(image)).object_fit(ObjectFit::Contain);
            let image = if f32::from(preview_size.width) > 0.0 {
                image
                    .w(px(160.0 * preview_base))
                    .h(px(288.0 * preview_base))
            } else {
                image.w_full().h_full()
            };
            image.into_any_element()
        });
        let (pan_x, pan_y) = self.skin.paint_pan;
        let preview_area = div()
            .relative()
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .left(px(pan_x))
                    .top(px(pan_y))
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .child(preview_canvas),
                    )
                    .children(preview_image),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus_handle, cx);
                    let pos = (f32::from(event.position.x), f32::from(event.position.y));
                    // 3D 命中皮肤才落笔;空白处左键旋转。抓手工具改为平移。
                    if this.skin.edit_mode == SkinEditMode::Model
                        && this.skin.tool != SkinTool::Hand
                        && this.pick_paint3d(event.position, window, cx)
                    {
                        return;
                    }
                    if this.skin.tool == SkinTool::Hand {
                        this.skin.paint_pan_drag = Some(pos);
                    } else {
                        this.skin.preview_drag = Some(pos);
                    }
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.skin.preview_drag = None;
                    this.skin.paint_pan_drag =
                        Some((f32::from(event.position.x), f32::from(event.position.y)));
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.skin.paint_pan_drag =
                        Some((f32::from(event.position.x), f32::from(event.position.y)));
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                let pos = (f32::from(event.position.x), f32::from(event.position.y));
                // 3D 直绘按住左键连续落笔。
                if this.skin.edit_mode == SkinEditMode::Model
                    && this.skin.painting
                    && event.pressed_button == Some(MouseButton::Left)
                {
                    this.pick_paint3d(event.position, window, cx);
                    return;
                }
                if event.pressed_button == Some(MouseButton::Right)
                    || (event.pressed_button == Some(MouseButton::Left)
                        && this.skin.tool == SkinTool::Hand)
                {
                    let Some((last_x, last_y)) = this.skin.paint_pan_drag else {
                        this.skin.paint_pan_drag = Some(pos);
                        return;
                    };
                    let dx = f32::from(event.position.x) - last_x;
                    let dy = f32::from(event.position.y) - last_y;
                    this.skin.paint_pan.0 += dx;
                    this.skin.paint_pan.1 += dy;
                    this.skin.paint_pan_drag = Some(pos);
                    cx.notify();
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    this.skin.preview_drag = None;
                    return;
                }
                let Some((last_x, last_y)) = this.skin.preview_drag else {
                    this.skin.preview_drag = Some(pos);
                    return;
                };
                let dx = f32::from(event.position.x) - last_x;
                let dy = f32::from(event.position.y) - last_y;
                this.skin.paint_yaw -= dx * 0.008;
                this.skin.paint_pitch = (this.skin.paint_pitch + dy * 0.008).clamp(-1.45, 1.45);
                this.skin.preview_drag = Some(pos);
                if this.skin.last_render.elapsed().as_millis() >= 33 {
                    this.skin.last_render = std::time::Instant::now();
                    this.rerender_paint3d();
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Right,
                cx.listener(|this, _, _, cx| {
                    this.skin.paint_pan_drag = None;
                    this.rerender_paint3d();
                    cx.notify();
                }),
            )
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(|this, _, _, cx| {
                    this.skin.paint_pan_drag = None;
                    this.rerender_paint3d();
                    cx.notify();
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.skin.preview_drag = None;
                    this.skin.paint_pan_drag = None;
                    let was_painting = this.skin.painting;
                    this.finish_skin_painting(cx);
                    if !was_painting {
                        this.rerender_paint3d();
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.skin.preview_drag = None;
                    this.skin.paint_pan_drag = None;
                    let was_painting = this.skin.painting;
                    this.finish_skin_painting(cx);
                    if !was_painting {
                        this.rerender_paint3d();
                        cx.notify();
                    }
                }),
            );
        let wheel_shell = cx.entity().downgrade();
        let preview_area = preview_area.on_scroll(move |event, _, cx| {
            let dy = match event.delta {
                ScrollDelta::Pixels(delta) => f32::from(delta.y),
                ScrollDelta::Lines(delta) => delta.y * 24.0,
            };
            if dy == 0.0 {
                return;
            }
            let factor = if dy > 0.0 { 1.15 } else { 1.0 / 1.15 };
            wheel_shell
                .update(cx, |this, cx| {
                    this.skin.paint_zoom = (this.skin.paint_zoom * factor).clamp(0.4, 4.0);
                    cx.stop_propagation();
                    cx.notify();
                })
                .ok();
        });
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
                        this.set_skin_animation(index, cx);
                    }))
                    .child(label.clone())
                    .into_any_element()
            })
            .collect();
        let layer_bar: Vec<AnyElement> = [
            (0usize, t!("tools.skinpainter.layerInner").to_string()),
            (1usize, t!("tools.skinpainter.layerOuter").to_string()),
        ]
        .into_iter()
        .map(|(layer, label)| {
            let active = self.skin.layer == layer;
            div()
                .id(SharedString::from(format!("paint-layer-{layer}")))
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .h(px(26.))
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
                    this.skin.layer = layer;
                    cx.notify();
                }))
                .child(label)
                .into_any_element()
        })
        .collect();
        let mut preview_panel = div()
            .flex()
            .flex_col()
            .h_full()
            .min_h(px(0.))
            .p(px(spacing::N10))
            .gap(px(spacing::N8))
            .child(preview_area);
        if self.skin.edit_mode == SkinEditMode::Model {
            preview_panel = preview_panel.child(
                div()
                    .flex()
                    .gap(px(spacing::N2))
                    .p(px(spacing::N2))
                    .rounded(px(radius::MD))
                    .bg(rgba(palette.surface_hover))
                    .children(layer_bar),
            );
        }
        let preview_panel = preview_panel
            .child(
                div()
                    .flex()
                    .gap(px(spacing::N2))
                    .p(px(spacing::N2))
                    .rounded(px(radius::MD))
                    .bg(rgba(palette.surface_hover))
                    .children(anim_buttons),
            )
            .into_any_element();
        // 2D 时预览是窄栏;3D 直绘时画布隐藏,预览承接整块主体宽度。
        let preview_card = if self.skin.edit_mode == SkinEditMode::Model {
            div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .child(self.paint_fill_card(preview_panel))
        } else {
            div()
                .flex_none()
                .w(px(210.))
                .h_full()
                .child(self.paint_fill_card(preview_panel))
        };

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
            .h(px(142.))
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
                    .ml(px(-6.))
                    .mt(px(-6.))
                    .size(px(12.))
                    .rounded_full()
                    .border_2()
                    .border_color(rgba(0xFFFFFFFF))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().size(px(4.)).rounded_full().bg(rgba(0x000000FF))),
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
            .h(px(14.))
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
                    .ml(px(-1.5))
                    .w(px(3.))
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
            .h(px(14.))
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
                    .ml(px(-1.5))
                    .w(px(3.))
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
            .p(px(spacing::N10))
            .w(px(252.))
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .rounded(px(radius::MD))
            .bg(rgba(palette.surface_card))
            .border_1()
            .border_color(rgba(palette.border_default))
            .shadow_md()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_skin_palette(cx)))
            .child(sv_picker)
            .child(hue_picker)
            .child(alpha_picker)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .size(px(18.))
                            .rounded(px(radius::XXS))
                            .bg(rgba(rgb | u32::from(self.skin.alpha)))
                            .border_1()
                            .border_color(rgba(palette.border_default)),
                    )
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.text_secondary))
                            .child(hex),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(palette.text_tertiary))
                            .child(format!("A {}", self.skin.alpha)),
                    ),
            );
        let current_color = div().relative().child(
            div()
                .id("paint-color-open")
                .size(px(size::ICON_BOX_XL))
                .rounded(px(radius::SM))
                .bg(rgba(
                    (self.skin.color & 0xFFFFFF00) | u32::from(self.skin.alpha),
                ))
                .border_1()
                .border_color(rgba(palette.border_default))
                .cursor_pointer()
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
        let size_select = div()
            .w(px(88.))
            .ml(px(spacing::N16))
            .child(controls::select_field(
                self,
                "paint-size-select",
                format!("{} px", self.skin.brush_size),
                vec![
                    ("1".to_string(), "1 px".to_string()),
                    ("2".to_string(), "2 px".to_string()),
                    ("3".to_string(), "3 px".to_string()),
                ],
                Rc::new(|index, this, cx| {
                    this.skin.brush_size = index + 1;
                    cx.notify();
                }),
                cx,
            ));
        let toggle = |id: &'static str,
                      icon: IconName,
                      active: bool,
                      on_click: PaintAction,
                      cx: &mut Context<Shell>| {
            div()
                .id(id)
                .flex()
                .items_center()
                .justify_center()
                .size(px(size::INPUT_H))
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
                .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
                .child(Icon::new(icon).size(px(size::ICON_MD)))
        };
        let grid_toggle = toggle(
            "paint-grid-toggle",
            IconName::Grid3x3,
            self.skin.show_grid,
            Rc::new(|this, cx| {
                this.skin.show_grid = !this.skin.show_grid;
                this.rebuild_flat_image();
                cx.notify();
            }),
            cx,
        );
        let regions_toggle = toggle(
            "paint-regions-toggle",
            IconName::Frame,
            self.skin.show_regions,
            Rc::new(|this, cx| {
                this.skin.show_regions = !this.skin.show_regions;
                cx.notify();
            }),
            cx,
        );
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
        let zoom_out = flat("zoom-out", IconName::ZoomOut, cx).activate(cx, |this, _, cx| {
            if this.skin.edit_mode == SkinEditMode::Model {
                this.skin.paint_zoom = (this.skin.paint_zoom / 1.25).clamp(0.4, 4.0);
            } else {
                this.skin.auto_fit = false;
                this.skin.canvas_scale = (this.skin.canvas_scale / 1.25).clamp(2.0, 32.0);
                this.rebuild_flat_image();
            }
            cx.notify();
        });
        let zoom_in = flat("zoom-in", IconName::ZoomIn, cx).activate(cx, |this, _, cx| {
            if this.skin.edit_mode == SkinEditMode::Model {
                this.skin.paint_zoom = (this.skin.paint_zoom * 1.25).clamp(0.4, 4.0);
            } else {
                this.skin.auto_fit = false;
                this.skin.canvas_scale = (this.skin.canvas_scale * 1.25).clamp(2.0, 32.0);
                this.rebuild_flat_image();
            }
            cx.notify();
        });
        let fit = flat("fit", IconName::Maximize, cx).activate(cx, |this, _, cx| {
            if this.skin.edit_mode == SkinEditMode::Model {
                this.skin.paint_zoom = 1.0;
                this.skin.paint_pan = (0.0, 0.0);
            } else {
                this.skin.auto_fit = true;
                let size = this.skin.bounds.get().size;
                this.skin.canvas_scale = (f32::from(size.width).min(f32::from(size.height)) / 64.0)
                    .floor()
                    .clamp(2.0, 32.0);
                this.rebuild_flat_image();
            }
            cx.notify();
        });
        let zoom_label = div()
            .w(px(38.))
            .text_size(px(font::SM))
            .text_color(rgba(palette.text_secondary))
            .child(if self.skin.edit_mode == SkinEditMode::Model {
                format!("{:.1}×", self.skin.paint_zoom)
            } else {
                format!("{}×", (scale).round() as u32)
            });
        let sep = || {
            div()
                .flex_none()
                .w(px(1.))
                .h(px(20.))
                .bg(rgba(palette.border_default))
        };
        let reset = flat("reset", IconName::RotateCcw, cx).activate(cx, |this, _, cx| {
            this.skin.paint_yaw = 0.52;
            this.skin.paint_pitch = 0.26;
            this.skin.paint_pan = (0.0, 0.0);
            this.skin.paint_zoom = 1.0;
            this.skin.animation = 0;
            this.rerender_paint3d();
            cx.notify();
        });
        let alpha = div()
            .flex()
            .items_center()
            .gap(px(spacing::N6))
            .w(px(150.))
            .child(
                div()
                    .flex_none()
                    .text_size(px(font::SM))
                    .text_color(rgba(palette.text_secondary))
                    .child("A"),
            )
            .child(div().flex_1().min_w(px(0.)).child(controls::slider_compact(
                self,
                &self.skin.alpha_slider,
                false,
            )));
        let mut footer_bar = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .h(px(64.))
            .px(px(spacing::N8))
            .child(current_color)
            .child(alpha)
            .child(size_select)
            .child(sep());
        // 网格/标注只对展开图有意义，3D 直绘时隐藏。
        if self.skin.edit_mode == SkinEditMode::Flat {
            footer_bar = footer_bar
                .child(grid_toggle)
                .child(regions_toggle)
                .child(sep());
        }
        footer_bar = footer_bar
            .child(undo)
            .child(redo)
            .child(div().flex_1())
            .child(zoom_out)
            .child(zoom_label)
            .child(zoom_in);
        footer_bar = if self.skin.edit_mode == SkinEditMode::Flat {
            footer_bar.child(fit)
        } else {
            footer_bar.child(reset)
        };
        let footer = self.paint_card(footer_bar.into_any_element());

        let body = div()
            .flex()
            .flex_row()
            .flex_1()
            .w_full()
            .min_w(px(0.))
            .min_h(px(0.))
            .overflow_hidden()
            .gap(px(spacing::N10))
            .child(tools_card);
        // 3D 直绘时隐藏展开图,让模型预览占满主体;切回 2D 恢复三栏。
        let body = if self.skin.edit_mode == SkinEditMode::Model {
            body.child(preview_card)
        } else {
            body.child(canvas_card).child(preview_card)
        };

        let mut root = div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .min_w(px(0.))
            .min_h(px(0.))
            .gap(px(spacing::N10))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let key = event.keystroke.key.to_ascii_lowercase();
                if key == "space" {
                    if this.skin.paint_tool_before_space.is_none() {
                        this.skin.paint_tool_before_space = Some(this.skin.tool);
                        this.skin.tool = SkinTool::Hand;
                    }
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
                    cx.stop_propagation();
                    if key == "z" && !event.keystroke.modifiers.shift {
                        this.undo_skin();
                    } else if key == "y" || (key == "z" && event.keystroke.modifiers.shift) {
                        this.redo_skin();
                    }
                    cx.notify();
                    return;
                }
                if event.keystroke.modifiers.alt {
                    return;
                }
                let tool = match key.as_str() {
                    "b" => Some(SkinTool::Brush),
                    "e" => Some(SkinTool::Eraser),
                    "g" => Some(SkinTool::Fill),
                    "i" => Some(SkinTool::Picker),
                    "h" => Some(SkinTool::Hand),
                    _ => None,
                };
                if let Some(tool) = tool {
                    this.skin.tool = tool;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, _, cx| {
                if event.keystroke.key.eq_ignore_ascii_case("space")
                    && let Some(tool) = this.skin.paint_tool_before_space.take()
                {
                    this.skin.tool = tool;
                    cx.notify();
                }
            }))
            .child(header)
            .child(body);
        root = root.child(footer);
        if self.tools.paint_palette_open {
            root = root.child(picker_popup);
        }
        root.into_any_element()
    }
}
