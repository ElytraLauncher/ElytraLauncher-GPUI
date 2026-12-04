use super::*;

impl Shell {
    pub(crate) fn give_output_section(
        &self,
        item: &GiveItem,
        version: &str,
        modern: bool,
        max: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // 输出
        let mods = self.give_mods(cx);
        let fragment = build_trade_item(item.id, 1, &mods, version, "");
        let command = build_give_command(item.id, 1, &mods, version);
        let raw_value = if modern {
            self.tools.give_raw_modern.read(cx).value().to_string()
        } else {
            self.tools.give_raw_legacy.read(cx).value().to_string()
        };
        let raw_error = if raw_value.trim().is_empty() {
            None
        } else {
            check_fragment(&raw_value)
        };
        let raw_area = if modern {
            Textarea::new(&self.tools.give_raw_modern)
        } else {
            Textarea::new(&self.tools.give_raw_legacy)
        };
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .pt(px(spacing::N10))
            .child(Divider::horizontal().absolute().top_0().left_0())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        Text::new(
                            t!(
                                "tools.give.stackFragment",
                                range = VERSION_OPTIONS[self.tools.give_version].range
                            )
                            .to_string(),
                        )
                        .tone(TextTone::Primary)
                        .size(TextSize::Base)
                        .weight(FontWeight::SEMIBOLD),
                    )
                    .child(copy_button(
                        self,
                        "give-copy-fragment",
                        t!("common.action.copy").to_string(),
                        fragment.clone(),
                        Some(t!("tools.give.stackCopied").to_string()),
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.give.rawNbt").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Base)
                            .w(px(80.))
                            .flex_none()
                            .pt(px(spacing::N4)),
                    )
                    .child(div().flex_1().min_w(px(0.)).child(raw_area)),
            )
            .child(if let Some(error) = raw_error {
                Text::new(error)
                    .tone(TextTone::Danger)
                    .size(TextSize::Sm)
                    .into_any_element()
            } else {
                div().into_any_element()
            })
            .child(
                Text::new(fragment)
                    .tone(TextTone::Primary)
                    .size(TextSize::Sm)
                    .line_height(font::LH_RELAXED)
                    .px(px(spacing::N12))
                    .py(px(spacing::N10))
                    .rounded(px(radius::SM))
                    .bg(rgba(color::OVERLAY_35))
                    .font_family("Consolas"),
            )
            .child(
                div().mt(px(spacing::N4)).child(output_block(
                    self,
                    OutputBlock::new(
                        t!(
                            "tools.give.fullCommand",
                            range = VERSION_OPTIONS[self.tools.give_version].range
                        )
                        .to_string(),
                        command,
                        t!("tools.give.outputEmpty").to_string(),
                    )
                    .copy(
                        "give-copy-command",
                        Some(t!("tools.give.commandCopied").to_string()),
                    )
                    .overlay()
                    .no_separator(),
                    cx,
                )),
            )
            .child(empty_hint(self, t!("tools.give.pasteHint").to_string()))
            .child(if !modern {
                empty_hint(self, t!("tools.give.legacyTagHint").to_string())
            } else {
                div().into_any_element()
            })
            .child(if max < 13.0 {
                empty_hint(self, t!("tools.give.legacyItemHint").to_string())
            } else {
                div().into_any_element()
            })
            .child(if !self.tools.give_attributes.is_empty() {
                empty_hint(self, t!("tools.give.attributeHint").to_string())
            } else {
                div().into_any_element()
            })
            .into_any_element()
    }
}
