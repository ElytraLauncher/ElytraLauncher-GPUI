use super::*;

const ZOOM_LABEL_W: f32 = 38.0;
const SEPARATOR_H: f32 = 20.0;
const SIZE_SELECT_MIN_W: f32 = 80.0;
const SIZE_SELECT_MAX_W: f32 = 100.0;
const ALPHA_MAX_W: f32 = 200.0;

impl Shell {
    pub(crate) fn paint_footer(&self, cx: &mut Context<Self>) -> AnyElement {
        let current_color = self.paint_current_color(cx);
        let scale = self.paint_scale();
        let size_select = div()
            .w(relative(0.08))
            .min_w(px(SIZE_SELECT_MIN_W))
            .max_w(px(SIZE_SELECT_MAX_W))
            .ml(px(spacing::N8))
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
            let tip = if id == "paint-grid-toggle" {
                t!("tools.skinpainter.pixelGrid")
            } else {
                t!("tools.skinpainter.partLabels")
            };
            IconButton::new(id, icon)
                .size(size::INPUT_H)
                .active(active)
                .tooltip(tip)
                .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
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
        let flat = |id: &'static str,
                    icon: IconName,
                    tip: &'static str,
                    cx: &Context<Shell>|
         -> HoverRoot {
            ui_button(
                SharedString::from(format!("paint-flat-{id}")),
                ButtonTone::Ghost,
                false,
                cx,
            )
            .tip(t!(tip))
            .size(px(size::INPUT_H))
            .px(px(0.))
            .child(Icon::new(icon).size(px(size::ICON_SM)))
        };
        let undo = flat("undo", IconName::Undo, "tools.skinpainter.undo", cx).activate(
            cx,
            |this, _, cx| {
                this.undo_skin();
                cx.notify();
            },
        );
        let redo = flat("redo", IconName::Redo, "tools.skinpainter.redo", cx).activate(
            cx,
            |this, _, cx| {
                this.redo_skin();
                cx.notify();
            },
        );
        let zoom_out = flat(
            "zoom-out",
            IconName::ZoomOut,
            "tools.skinpainter.zoomOut",
            cx,
        )
        .activate(cx, |this, _, cx| {
            if this.skin.edit_mode == SkinEditMode::Model {
                this.skin.paint_zoom = (this.skin.paint_zoom / 1.25).clamp(0.4, 4.0);
            } else {
                this.skin.auto_fit = false;
                this.skin.canvas_scale = (this.skin.canvas_scale / 1.25).clamp(2.0, 32.0);
                this.rebuild_flat_image();
            }
            cx.notify();
        });
        let zoom_in = flat("zoom-in", IconName::ZoomIn, "tools.skinpainter.zoomIn", cx).activate(
            cx,
            |this, _, cx| {
                if this.skin.edit_mode == SkinEditMode::Model {
                    this.skin.paint_zoom = (this.skin.paint_zoom * 1.25).clamp(0.4, 4.0);
                } else {
                    this.skin.auto_fit = false;
                    this.skin.canvas_scale = (this.skin.canvas_scale * 1.25).clamp(2.0, 32.0);
                    this.rebuild_flat_image();
                }
                cx.notify();
            },
        );
        let fit = flat("fit", IconName::Maximize, "tools.skinpainter.fit", cx).activate(
            cx,
            |this, _, cx| {
                if this.skin.edit_mode == SkinEditMode::Model {
                    this.skin.paint_zoom = 1.0;
                    this.skin.paint_pan = (0.0, 0.0);
                } else {
                    this.skin.auto_fit = true;
                    let size = this.skin.bounds.get().size;
                    this.skin.canvas_scale = (f32::from(size.width).min(f32::from(size.height))
                        / 64.0)
                        .floor()
                        .clamp(2.0, 32.0);
                    this.rebuild_flat_image();
                }
                cx.notify();
            },
        );
        let zoom_label = Text::new(if self.skin.edit_mode == SkinEditMode::Model {
            format!("{:.1}×", self.skin.paint_zoom)
        } else {
            format!("{}×", (scale).round() as u32)
        })
        .tone(TextTone::Secondary)
        .size(TextSize::Sm)
        .w(px(ZOOM_LABEL_W));
        let sep = || Divider::vertical().h(px(SEPARATOR_H)).self_center();
        let reset = flat(
            "reset",
            IconName::RotateCcw,
            "tools.skinpainter.resetView",
            cx,
        )
        .activate(cx, |this, _, cx| {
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
            .w(relative(0.16))
            .min_w(px(size::FIELD_MIN_W_SM))
            .max_w(px(ALPHA_MAX_W))
            .child(
                Text::new("A")
                    .tone(TextTone::Secondary)
                    .size(TextSize::Sm)
                    .flex_none(),
            )
            .child(div().flex_1().min_w(px(0.)).child(controls::slider_compact(
                self,
                &self.skin.alpha_slider,
                false,
            )));
        let part_buttons: Vec<AnyElement> = [
            (1u8, "tools.skinpainter.parts.head"),
            (2, "tools.skinpainter.parts.body"),
            (4, "tools.skinpainter.parts.rightArm"),
            (8, "tools.skinpainter.parts.leftArm"),
            (16, "tools.skinpainter.parts.rightLeg"),
            (32, "tools.skinpainter.parts.leftLeg"),
        ]
        .into_iter()
        .map(|(bit, label_key)| {
            let visible = self.skin.paint_hidden_parts & bit == 0;
            selectable_card(SharedString::from(format!("paint-part-{bit}")), visible, cx)
                .px(px(spacing::N8))
                .py(px(spacing::N4))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .tip(t!("tools.skinpainter.altSolo"))
                .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                    let others = 0x3f & !bit;
                    this.skin.paint_hidden_parts = if event.modifiers().alt {
                        if this.skin.paint_hidden_parts == others {
                            0
                        } else {
                            others
                        }
                    } else {
                        this.skin.paint_hidden_parts ^ bit
                    };
                    this.rerender_paint3d();
                    cx.notify();
                }))
                .child(
                    Text::new(t!(label_key).to_string())
                        .tone(if visible {
                            TextTone::Brand
                        } else {
                            TextTone::Tertiary
                        })
                        .size(TextSize::Xs),
                )
                .into_any_element()
        })
        .collect();
        let show_all = selectable_card("paint-parts-all", self.skin.paint_hidden_parts == 0, cx)
            .px(px(spacing::N8))
            .py(px(spacing::N4))
            .rounded(px(radius::SM))
            .cursor_pointer()
            .tip(t!("tools.skinpainter.allParts"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.skin.paint_hidden_parts = 0;
                this.rerender_paint3d();
                cx.notify();
            }))
            .child(
                Text::new(t!("tools.skinpainter.allParts").to_string())
                    .tone(if self.skin.paint_hidden_parts == 0 {
                        TextTone::Brand
                    } else {
                        TextTone::Tertiary
                    })
                    .size(TextSize::Xs),
            );
        let mut primary = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .h(px(if self.skin.edit_mode == SkinEditMode::Flat {
                64.
            } else {
                56.
            }))
            .px(px(spacing::N8))
            .child(current_color)
            .child(alpha)
            .child(size_select)
            .child(sep());
        // 网格/标注只对展开图有意义，3D 直绘时隐藏。
        if self.skin.edit_mode == SkinEditMode::Flat {
            primary = primary
                .child(grid_toggle)
                .child(regions_toggle)
                .child(sep())
                .child(undo)
                .child(redo)
                .child(div().flex_1())
                .child(zoom_out)
                .child(zoom_label)
                .child(zoom_in)
                .child(fit);
            return self.paint_card(primary.into_any_element());
        }
        primary = primary
            .child(undo)
            .child(redo)
            .child(div().flex_1())
            .child(zoom_out)
            .child(zoom_label)
            .child(zoom_in)
            .child(reset);
        // 3D 部位较多，单独占一行，避免主控制栏被挤到换行。
        let parts_row = div()
            .flex()
            .items_center()
            .gap(px(spacing::N4))
            .w_full()
            .min_w(px(0.))
            .px(px(spacing::N8))
            .pt(px(spacing::N6))
            .pb(px(spacing::N6))
            .child(
                Text::new(t!("tools.skinpainter.showParts").to_string())
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs)
                    .flex_none()
                    .mr(px(spacing::N4)),
            )
            .children(part_buttons)
            .child(div().flex_1())
            .child(show_all);
        self.paint_card(
            div()
                .flex()
                .flex_col()
                .child(primary)
                .child(div().px(px(spacing::N8)).child(Divider::horizontal()))
                .child(parts_row)
                .into_any_element(),
        )
    }
}
