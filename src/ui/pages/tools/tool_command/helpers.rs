use super::*;

impl Shell {
    pub(super) fn command_values(
        &self,
        cx: &Context<Self>,
    ) -> std::collections::HashMap<String, String> {
        let mut values = std::collections::HashMap::new();
        let def = &COMMANDS[self.tools.command_active];
        for field in def.fields {
            let key = format!("{}:{}", def.id, field.key);
            let value = match field.kind {
                FieldKind::Text | FieldKind::Num => self
                    .tools
                    .command_inputs
                    .get(&key)
                    .map(|input| input.read(cx).value().to_string())
                    .unwrap_or_default(),
                FieldKind::Item => self
                    .tools
                    .command_selects
                    .get(&key)
                    .cloned()
                    .unwrap_or_default(),
                FieldKind::Textarea => self
                    .tools
                    .command_areas
                    .get(&key)
                    .map(|area| area.read(cx).value().to_string())
                    .unwrap_or_default(),
                FieldKind::Search => {
                    let input = self
                        .tools
                        .command_inputs
                        .get(&key)
                        .map(|input| input.read(cx).value().trim().to_string())
                        .unwrap_or_default();
                    let selected = self
                        .tools
                        .command_selects
                        .get(&key)
                        .cloned()
                        .unwrap_or_default();
                    let selected_label = field
                        .options
                        .and_then(|options| options.iter().find(|entry| entry.id == selected))
                        .map(|entry| command::option_label(def.id, entry))
                        .unwrap_or_default();
                    if input.is_empty() || input == selected_label {
                        selected
                    } else {
                        input
                    }
                }
                FieldKind::Target => self
                    .tools
                    .command_targets
                    .get(&key)
                    .map(crate::mc::target::serialize)
                    .unwrap_or_else(|| {
                        self.tools
                            .command_selects
                            .get(&key)
                            .cloned()
                            .unwrap_or_else(|| "@p".to_string())
                    }),
                _ => self
                    .tools
                    .command_selects
                    .get(&key)
                    .cloned()
                    .unwrap_or_default(),
            };
            values.insert(field.key.to_string(), value);
        }
        values
    }
}
