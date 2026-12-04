use super::*;

const COLOR_CHIP_H: f32 = 22.0;

impl Shell {
    pub(super) fn give_color_section(&self, max: f32, cx: &mut Context<Self>) -> AnyElement {
        let no_color_active = self.tools.give_color.is_empty();
        let mut color_chips: Vec<AnyElement> = vec![
            selectable_card("give-color-none", no_color_active, cx)
                .h(px(COLOR_CHIP_H))
                .px(px(spacing::N8))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.tools.give_color.clear();
                    cx.notify();
                }))
                .child(
                    Text::new(t!("tools.give.noColor").to_string())
                        .tone(if no_color_active {
                            TextTone::Brand
                        } else {
                            TextTone::Secondary
                        })
                        .size(TextSize::Xs),
                )
                .into_any_element(),
        ];
        for (code, color) in MC_COLORS {
            let active = self.tools.give_color == format!("§{code}");
            color_chips.push(
                color_swatch(
                    SharedString::from(format!("give-color-{code}")),
                    color,
                    active,
                    size::ICON_XL,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.tools.give_color = format!("§{code}");
                    cx.notify();
                }))
                .into_any_element(),
            );
        }
        let hex_apply = selectable_card("give-hex-apply", false, cx)
            .px(px(spacing::N8))
            .py(px(spacing::N3))
            .rounded(px(radius::SM))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                let hex = this.tools.give_hex.read(cx).value().to_string();
                if let Some(code) = hex_to_section_x(&hex) {
                    this.tools.give_color = code;
                }
                cx.notify();
            }))
            .child(
                Text::new(t!("tools.give.applyColor").to_string())
                    .tone(TextTone::Secondary)
                    .size(TextSize::Sm),
            );
        if max >= 16.0 {
            field_row(
                self,
                FieldRow::tool(
                    t!("tools.give.nameColor").to_string(),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N6))
                        .flex_wrap()
                        .children(color_chips)
                        .child({
                            let anchor = std::rc::Rc::new(std::cell::Cell::new(Bounds::default()));
                            let anchor_canvas = canvas(
                                {
                                    let anchor = anchor.clone();
                                    move |bounds, _, _| anchor.set(bounds)
                                },
                                |_, _, _, _| {},
                            )
                            .size_full();
                            let trigger = selectable_card("give-color-picker", false, cx)
                                .relative()
                                .size(px(size::ICON_XL))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(radius::XS))
                                .cursor_pointer()
                                .child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .size_full()
                                        .child(anchor_canvas),
                                )
                                .on_click(cx.listener({
                                    let anchor = anchor.clone();
                                    move |this, _, window, cx| {
                                        let raw = this.tools.give_hex.read(cx).value().to_string();
                                        let hex = raw.trim().trim_start_matches('#');
                                        let current = u32::from_str_radix(hex, 16)
                                            .ok()
                                            .filter(|_| hex.len() == 6)
                                            .map(|rgb| (rgb << 8) | 0xFF)
                                            .unwrap_or(0xFFAA00FF);
                                        if this.tools.aux_picker_target
                                            == Some(AuxColorTarget::GiveColor)
                                        {
                                            this.close_aux_color_picker(cx);
                                        } else {
                                            this.open_aux_color_picker(
                                                AuxColorTarget::GiveColor,
                                                current,
                                                anchor.get(),
                                                window,
                                                cx,
                                            );
                                        }
                                    }
                                }))
                                .child(Icon::new(IconName::Palette).size(px(size::ICON_SM)))
                                .into_any_element();
                            div().relative().child(trigger)
                        })
                        .child(hex_apply)
                        .into_any_element(),
                ),
            )
        } else {
            field_row(
                self,
                FieldRow::tool(
                    t!("tools.give.nameColor").to_string(),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N6))
                        .flex_wrap()
                        .children(color_chips)
                        .into_any_element(),
                ),
            )
        }
    }
}
