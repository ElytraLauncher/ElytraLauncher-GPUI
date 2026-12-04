use super::*;

const STAGE_MIN_W: f32 = 360.0;
const STAGE_MAX_W: f32 = 520.0;
const FAB_SIZE: f32 = 30.0;

impl Shell {
    pub(crate) fn studio_stage(&self, cx: &mut Context<Self>) -> AnyElement {
        let studio = &self.skin.studio;
        let brand = Tone::Brand.color(cx);
        let content: AnyElement = if let Some(image) = studio.preview.clone() {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    img(ImageSource::Render(image))
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element()
        } else if studio.phase == StudioPhase::Loading {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spacing::N10))
                .child(Spinner::new())
                .child(
                    Text::new(t!("skin.studio.loadingPreview").to_string())
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Sm),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spacing::N6))
                .child(
                    Text::new(t!("skin.studio.emptyPreview").to_string())
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm),
                )
                .child(
                    Text::new(t!("skin.studio.emptyPreviewHint").to_string())
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs),
                )
                .into_any_element()
        };

        let slim = studio.current_slim();
        let model_label = t!(if slim {
            "skin.studio.model.slim"
        } else {
            "skin.studio.model.classic"
        })
        .to_string();
        let type_tag = div()
            .absolute()
            .top(px(spacing::N12))
            .left(px(spacing::N12))
            .child(if slim {
                Tag::brand(model_label)
            } else {
                Tag::tone(model_label, TagTone::Neutral)
            });

        let fab = |id: &'static str, icon: IconName, tooltip: String, on_click: Box<FabHandler>| {
            Surface::card()
                .flex_none()
                .size(px(FAB_SIZE))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .shadow_sm()
                .child(
                    IconButton::new(SharedString::from(format!("studio-fab-{id}")), icon)
                        .size(30.0)
                        .tone(IconButtonTone::Brand)
                        .tooltip(tooltip)
                        .on_click(on_click),
                )
        };
        let reset = fab(
            "reset",
            IconName::RotateCcw,
            t!("skin.studio.resetView").to_string(),
            Box::new(cx.listener(|this, _, _, cx| this.studio_reset_view(cx))),
        );
        let refresh = fab(
            "refresh",
            IconName::RefreshCw,
            t!("skin.studio.refreshTooltip").to_string(),
            Box::new(cx.listener(|this, _, _, cx| this.refresh_studio(cx))),
        );
        let export = fab(
            "export",
            IconName::Download,
            t!("skin.studio.exportTooltip").to_string(),
            Box::new(cx.listener(|this, _, _, cx| this.studio_export(cx))),
        );
        let mut actions = div()
            .absolute()
            .top(px(spacing::N12))
            .right(px(spacing::N12))
            .flex()
            .flex_col()
            .items_end()
            .gap(px(spacing::N6))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(reset)
            .child(refresh)
            .child(export);
        if studio.selected_local().is_some() {
            let busy = studio.apply_busy;
            let label = if busy {
                t!("skin.studio.applying").to_string()
            } else {
                t!("skin.studio.apply").to_string()
            };
            let can_apply = studio.can_apply();
            let mut apply = action_button(
                "studio-apply",
                Some(IconName::Check),
                label,
                ButtonTone::Primary,
                ButtonSize::Md,
                !can_apply,
                cx,
            );
            if can_apply {
                apply = apply
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.studio_apply_selected(cx)));
            }
            actions = actions.child(apply);
        }

        let anim_labels = [
            t!("skin.studio.anim.none").to_string(),
            t!("skin.studio.anim.idle").to_string(),
            t!("skin.studio.anim.walk").to_string(),
        ];
        let anim_items: Vec<SegmentedItem> = anim_labels
            .into_iter()
            .enumerate()
            .map(|(index, label)| SegmentedItem {
                label,
                active: studio.animation == index,
            })
            .collect();
        let anim_buttons = div()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(segmented(
                self,
                SegmentedControl {
                    id: SharedString::from("studio-anim"),
                    items: anim_items,
                    style: SegmentedStyle::Boxed,
                    fill: false,
                },
                |index, this, cx| this.set_studio_animation(index, cx),
                cx,
            ));
        let anim_layer = div()
            .absolute()
            .bottom(px(spacing::N14))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(anim_buttons);

        let stage = page_container("studio-stage-canvas", cx)
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(spacing::N16))
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .bg(rgba(brand))
                    .opacity(0.04),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(relative(0.46))
                    .bg(linear_gradient(
                        180.0,
                        LinearColorStop {
                            color: rgba(brand).into(),
                            percentage: 0.0,
                        },
                        LinearColorStop {
                            color: rgba(color::TRANSPARENT).into(),
                            percentage: 1.0,
                        },
                    ))
                    .opacity(0.08),
            )
            .capture_any_mouse_down(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                if event.button == MouseButton::Left {
                    this.studio_begin_drag(event.position, cx);
                }
            }))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .p(px(spacing::N16))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(content),
            )
            .child(type_tag)
            .child(actions)
            .child(anim_layer);

        let dragging = studio.dragging;
        let mut stage_interactive = stage
            .cursor_grab()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.skin.studio.dragging {
                    this.studio_drag(event.position, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.studio_end_drag(cx);
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                let delta = match event.delta {
                    ScrollDelta::Lines(point) => point.y,
                    ScrollDelta::Pixels(point) => f32::from(point.y) / 40.0,
                };
                if delta.abs() < f32::EPSILON {
                    return;
                }
                let factor = if delta > 0.0 { 1.1 } else { 1.0 / 1.1 };
                this.studio_zoom_by(factor, cx);
                cx.stop_propagation();
            }))
            .on_pinch(cx.listener(|this, event: &PinchEvent, _, cx| {
                this.studio_zoom_by((1.0 + event.delta).clamp(0.5, 2.0), cx);
            }));
        if dragging {
            stage_interactive = stage_interactive.cursor_grabbing();
        }

        page_container("studio-stage-pane", cx)
            .relative()
            .w(relative(0.38))
            .h_full()
            .min_h_0()
            .min_w(px(size::SKIN_STAGE_MIN_W))
            .max_w(px(size::SKIN_STAGE_MAX_W))
            .flex_none()
            .rounded_bl(self.theme.window_corners.bottom_left)
            .overflow_hidden()
            .child(stage_interactive)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .bottom_0()
                    .child(Divider::vertical()),
            )
            .into_any_element()
    }

    pub(crate) fn studio_model_dialog(
        &self,
        _window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let studio = &self.skin.studio;
        if !studio.model_dialog_open {
            return div().into_any_element();
        }
        let picked = studio.picked_model.clone();
        let options = [
            (
                "CLASSIC",
                t!("skin.studio.model.classicModel").to_string(),
                t!("skin.studio.model.classicSub").to_string(),
            ),
            (
                "SLIM",
                t!("skin.studio.model.slimModel").to_string(),
                t!("skin.studio.model.slimSub").to_string(),
            ),
        ];
        let mut choose = div().flex().gap(px(spacing::N8)).mt(px(spacing::N12));
        for (variant, label, sub) in options {
            let active = picked.as_deref() == Some(variant);
            choose = choose.child(
                selectable_card(format!("studio-model-{variant}"), active, cx)
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(spacing::N3))
                    .px(px(spacing::N10))
                    .py(px(spacing::N8))
                    .rounded(px(radius::MD))
                    .cursor_pointer()
                    .on_click({
                        let variant = variant.to_string();
                        cx.listener(move |this, _, _, cx| {
                            this.skin.studio.picked_model = Some(variant.clone());
                            cx.notify();
                        })
                    })
                    .child(
                        Text::new(label)
                            .tone(TextTone::Primary)
                            .size(TextSize::Base)
                            .weight(FontWeight::SEMIBOLD),
                    )
                    .child(Text::new(sub).tone(TextTone::Tertiary).size(TextSize::Xs)),
            );
        }
        let body = div()
            .flex()
            .flex_col()
            .child(
                Text::new(t!("skin.studio.modelDialogDesc").to_string())
                    .tone(TextTone::Secondary)
                    .size(TextSize::Base)
                    .line_height(font::LH_RELAXED),
            )
            .child(choose)
            .into_any_element();
        let footer = vec![
            action_button(
                "studio-model-cancel",
                None,
                t!("common.action.cancel").to_string(),
                ButtonTone::Secondary,
                ButtonSize::Md,
                false,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.studio_close_model_dialog(cx)))
            .into_any_element(),
            action_button(
                "studio-model-confirm",
                None,
                t!("common.action.confirm").to_string(),
                ButtonTone::Primary,
                ButtonSize::Sm,
                picked.is_none(),
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.studio_confirm_upload(cx)))
            .into_any_element(),
        ];
        let card = Surface::card()
            .w(relative(0.52))
            .min_w(px(STAGE_MIN_W))
            .max_w(px(STAGE_MAX_W))
            .rounded(px(radius::LG))
            .shadow_lg()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .px(px(spacing::N20))
                    .pt(px(spacing::N16))
                    .pb(px(spacing::N14))
                    .child(
                        Text::new(t!("skin.studio.modelDialogTitle").to_string())
                            .tone(TextTone::Brand)
                            .size(TextSize::Lg)
                            .weight(FontWeight::BOLD),
                    ),
            )
            .child(Divider::horizontal())
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_hidden()
                    .px(px(spacing::N20))
                    .py(px(spacing::N18))
                    .child(body),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .child(Divider::horizontal())
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .items_center()
                            .gap(px(spacing::N8))
                            .px(px(spacing::N20))
                            .py(px(spacing::N14))
                            .children(footer),
                    ),
            );
        deferred(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .child(
                    div()
                        .size_full()
                        .occlude()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .bg(rgba(color::OVERLAY_35))
                        .on_scroll(|_, _, cx| cx.stop_propagation())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.studio_close_model_dialog(cx);
                            }),
                        )
                        .child(
                            div()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .child(card),
                        ),
                ),
        )
        .into_any_element()
    }
}
