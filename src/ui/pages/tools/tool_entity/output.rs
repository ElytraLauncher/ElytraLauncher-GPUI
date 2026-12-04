use super::*;

impl Shell {
    pub(crate) fn entity_output_section(
        &self,
        version: &str,
        entry: &NamedEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut sections: Vec<AnyElement> = Vec::new();
        let flags = self.entity_flag_values();
        let villager = self.entity_villager_options(cx);
        let custom_name = self.tools.entity_name.read(cx).value().to_string();
        let health = self
            .tools
            .entity_health
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(0);
        let extra = self.tools.entity_extra.read(cx).value().to_string();
        let fragment = build_entity_fragment(
            version,
            entry.id,
            flags,
            &custom_name,
            health,
            villager.as_ref(),
            &extra,
        );
        let command = build_entity_command(
            version,
            entry.id,
            flags,
            &custom_name,
            health,
            villager.as_ref(),
            &extra,
        );
        let raw_error = if extra.trim().is_empty() {
            None
        } else {
            check_fragment(&extra)
        };
        sections.push(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .child(output_block(
                    self,
                    OutputBlock::new(
                        t!("tools.entity.nbtFragment").to_string(),
                        fragment,
                        t!("tools.entity.emptyFragment").to_string(),
                    )
                    .copy(
                        "entity-copy-fragment",
                        Some(t!("tools.entity.nbtCopied").to_string()),
                    )
                    .overlay(),
                    cx,
                ))
                .child(if let Some(error) = raw_error {
                    Text::new(error)
                        .size(TextSize::Sm)
                        .tone(TextTone::Danger)
                        .into_any_element()
                } else {
                    div().into_any_element()
                })
                .child(output_block(
                    self,
                    OutputBlock::new(
                        t!("tools.entity.fullCommand").to_string(),
                        command,
                        t!("tools.entity.outputEmpty").to_string(),
                    )
                    .copy(
                        "entity-copy-command",
                        Some(t!("tools.entity.commandCopied").to_string()),
                    )
                    .overlay()
                    .no_separator(),
                    cx,
                ))
                .into_any_element(),
        );
        sections.pop().unwrap_or_else(|| div().into_any_element())
    }
}
