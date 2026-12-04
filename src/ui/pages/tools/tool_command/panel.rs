use super::*;

const FIELD_LABEL_MIN_W: f32 = 72.0;

impl Shell {
    pub(crate) fn tool_command_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let def = &COMMANDS[self.tools.command_active];

        let picker = segmented(
            self,
            SegmentedControl {
                id: SharedString::from("command-pick"),
                items: COMMANDS
                    .iter()
                    .enumerate()
                    .map(|(index, command)| SegmentedItem {
                        label: command.name.to_string(),
                        active: index == self.tools.command_active,
                    })
                    .collect(),
                style: SegmentedStyle::Separate,
                fill: false,
            },
            |index, this, cx| {
                this.tools.command_active = index;
                cx.notify();
            },
            cx,
        );

        let mut fields: Vec<AnyElement> = Vec::new();
        for field in def.fields {
            let key = format!("{}:{}", def.id, field.key);
            let label_text = t!(field.label_key).to_string();
            let control: AnyElement = match field.kind {
                FieldKind::Text | FieldKind::Num => {
                    let input = self.tools.command_inputs.get(&key);
                    match input {
                        Some(input) if field.kind == FieldKind::Num => {
                            number_input(self, input, 96.)
                        }
                        Some(input) => div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Input::new(input).h(px(size::INPUT_H)))
                            .into_any_element(),
                        None => div().into_any_element(),
                    }
                }
                FieldKind::Item => {
                    let options = GIVE_ITEMS
                        .iter()
                        .map(|item| {
                            ComboboxOption::new(
                                item.id,
                                localized(item.name, item.name_en),
                                item.id,
                            )
                        })
                        .collect();
                    self.command_search_field(def, field, options, cx)
                }
                FieldKind::Textarea => {
                    let area = self.tools.command_areas.get(&key);
                    match area {
                        Some(area) => div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Textarea::new(area))
                            .into_any_element(),
                        None => div().into_any_element(),
                    }
                }
                FieldKind::Search => {
                    let options = field
                        .options
                        .map(|entries| {
                            entries
                                .iter()
                                .map(|entry| {
                                    ComboboxOption::new(
                                        entry.id,
                                        command::option_label(def.id, entry),
                                        if def.id == "gamerule" {
                                            String::new()
                                        } else {
                                            entry.id.to_string()
                                        },
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    self.command_search_field(def, field, options, cx)
                }
                FieldKind::EnchantSearch => {
                    let options = ENCHANTMENTS
                        .iter()
                        .map(|enchant| {
                            ComboboxOption::new(enchant.id, enchant_name(enchant.id), enchant.id)
                        })
                        .collect();
                    self.command_search_field(def, field, options, cx)
                }
                FieldKind::Target => self.command_target_field(def, field, cx),
                FieldKind::Check => {
                    let checked = self
                        .tools
                        .command_checks
                        .get(&key)
                        .copied()
                        .unwrap_or(false);
                    let command_id = def.id;
                    let field_key = field.key;
                    controls::check_toggle(
                        self,
                        SharedString::from(format!("command-check-{command_id}-{field_key}")),
                        checked,
                        String::new(),
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let entry = this
                            .tools
                            .command_checks
                            .entry(format!("{command_id}:{field_key}"))
                            .or_insert(false);
                        *entry = !*entry;
                        cx.notify();
                    }))
                    .into_any_element()
                }
            };
            fields.push(if field.kind == FieldKind::Textarea {
                div()
                    .flex()
                    .items_start()
                    .gap(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .child(
                        Text::new(label_text)
                            .tone(TextTone::Secondary)
                            .size(TextSize::Base)
                            .flex_none()
                            .min_w(px(FIELD_LABEL_MIN_W)),
                    )
                    .child(control)
                    .into_any_element()
            } else {
                field_row(self, FieldRow::tool(label_text, control).label_width(92.))
            });
        }

        let values = self.command_values(cx);
        let output = build(def, &values, &self.tools.command_checks);
        let output_block = output_block(
            self,
            OutputBlock::new(
                t!("tools.command.output").to_string(),
                output,
                t!("tools.command.outputEmpty").to_string(),
            )
            .copy("command-copy", Some(t!("tools.command.copied").to_string())),
            cx,
        );

        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(spacing::N6))
                    .mb(px(spacing::N10))
                    .child(picker),
            )
            .child(
                Text::new(t!(def.desc_key).to_string())
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Sm)
                    .mb(px(spacing::N10)),
            )
            .children(fields)
            .child(output_block)
            .into_any_element()
    }
}
