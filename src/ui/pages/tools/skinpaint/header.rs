use super::*;

impl Shell {
    pub(crate) fn paint_header(&self, cx: &mut Context<Self>) -> AnyElement {
        // ── 顶栏 ──
        let mode_switch = segmented(
            self,
            SegmentedControl {
                id: SharedString::from("paint-mode"),
                items: vec![
                    SegmentedItem {
                        label: t!("tools.skinpainter.mode2d").to_string(),
                        active: self.skin.edit_mode == SkinEditMode::Flat,
                    },
                    SegmentedItem {
                        label: t!("tools.skinpainter.mode3d").to_string(),
                        active: self.skin.edit_mode == SkinEditMode::Model,
                    },
                ],
                style: SegmentedStyle::Boxed,
                fill: false,
            },
            |index, this, cx| {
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
            },
            cx,
        );
        let model_switch = segmented(
            self,
            SegmentedControl {
                id: SharedString::from("paint-model"),
                items: vec![
                    SegmentedItem {
                        label: t!("skin.studio.model.classic").to_string(),
                        active: !self.skin.slim,
                    },
                    SegmentedItem {
                        label: t!("skin.studio.model.slim").to_string(),
                        active: self.skin.slim,
                    },
                ],
                style: SegmentedStyle::Boxed,
                fill: false,
            },
            |index, this, cx| {
                this.skin.slim = index == 1;
                this.rerender_paint3d();
                cx.notify();
            },
            cx,
        );
        let import = ui_button("paint-import", ButtonTone::Secondary, false, cx)
            .gap(px(spacing::N6))
            .h(px(size::INPUT_H))
            .px(px(spacing::N14))
            .flex_none()
            .activate(cx, |this, _, cx| this.import_skin_editor(cx))
            .child(Icon::new(IconName::Upload).size(px(size::ICON_SM)))
            .child(t!("tools.skinpainter.import").to_string());
        let export = ui_button("paint-export", ButtonTone::Primary, false, cx)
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
                        Text::new(t!("tools.skinpainter.title").to_string())
                            .tone(TextTone::Primary)
                            .size(TextSize::Lg)
                            .weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        Text::new(t!("tools.skinpainter.hintLine").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Sm)
                            .min_w(px(0.))
                            .overflow_hidden()
                            .truncate(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(mode_switch)
                    .child(model_switch)
                    .child(import)
                    .child(export),
            );

        header.into_any_element()
    }
}
