//! 工具箱：指令生成器面板（对照 Tauri CommandGeneratorTool）。

use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::tools::command::{self, COMMANDS, CommandDef, CommandField, FieldKind, build};
use crate::tools::give::{enchant_name, localized};
use crate::tools::give_data::{ENCHANTMENTS, GIVE_ITEMS};
use crate::ui::components::combobox::{SearchOption, SearchSelect, search_select};
use crate::ui::components::controls;
use crate::ui::components::field::{FieldRow, field_row, number_input};
use crate::ui::components::output::{OutputBlock, output_block};
use crate::ui::components::tab::{SegmentedControl, SegmentedItem, SegmentedStyle, segmented};
use crate::ui::theme::*;

impl Shell {
    fn command_values(&self, cx: &Context<Self>) -> std::collections::HashMap<String, String> {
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

    fn command_search_field(
        &self,
        def: &CommandDef,
        field: &CommandField,
        options: Vec<SearchOption>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = format!("{}:{}", def.id, field.key);
        let Some(input) = self.tools.command_inputs.get(&key) else {
            return div().into_any_element();
        };
        let id = format!("command-search-{key}");
        let open = self.open_select.as_deref() == Some(id.as_str());
        let closing = self.select_closing.as_deref() == Some(id.as_str());
        let selected = self.tools.command_selects.get(&key).cloned();
        let pick_key = key.clone();
        let open_id = id.clone();
        let close_id = id.clone();
        let select = search_select(
            self,
            SearchSelect {
                id: SharedString::from(id),
                input: input.clone(),
                open,
                closing,
                options,
                selected,
                allow_custom: field.kind == FieldKind::Search,
                on_open: std::rc::Rc::new(move |this, cx| {
                    this.toggle_select(SharedString::from(open_id.clone()), cx);
                }),
                on_close: std::rc::Rc::new(move |this, cx| {
                    if this.open_select.as_deref() == Some(close_id.as_str()) {
                        this.close_select(cx);
                    }
                }),
                on_pick: std::rc::Rc::new(move |value, this, cx| {
                    this.tools.command_selects.insert(pick_key.clone(), value);
                    this.close_select(cx);
                }),
            },
            cx,
        );
        div()
            .flex_1()
            .min_w(px(0.))
            .max_w(px(360.))
            .child(select)
            .into_any_element()
    }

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
                            .child(Input::new(input).h(px(30.)))
                            .into_any_element(),
                        None => div().into_any_element(),
                    }
                }
                FieldKind::Item => {
                    let options = GIVE_ITEMS
                        .iter()
                        .map(|item| SearchOption {
                            value: item.id.to_string(),
                            label: localized(item.name, item.name_en).to_string(),
                            desc: item.id.to_string(),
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
                            .child(Textarea::new(area).h(px(52.)))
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
                                .map(|entry| SearchOption {
                                    value: entry.id.to_string(),
                                    label: command::option_label(def.id, entry),
                                    desc: if def.id == "gamerule" {
                                        String::new()
                                    } else {
                                        entry.id.to_string()
                                    },
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    self.command_search_field(def, field, options, cx)
                }
                FieldKind::EnchantSearch => {
                    let options = ENCHANTMENTS
                        .iter()
                        .map(|enchant| SearchOption {
                            value: enchant.id.to_string(),
                            label: enchant_name(enchant.id),
                            desc: enchant.id.to_string(),
                        })
                        .collect();
                    self.command_search_field(def, field, options, cx)
                }
                FieldKind::Target => {
                    let targets = ["@p", "@a", "@s", "@r", "@e"];
                    let selected = self
                        .tools
                        .command_selects
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(|| "@p".to_string());
                    let command_id = def.id;
                    let field_key = field.key;
                    let select = controls::select_field(
                        self,
                        "command-target",
                        selected,
                        targets
                            .iter()
                            .map(|target| (target.to_string(), target.to_string()))
                            .collect(),
                        std::rc::Rc::new(move |index, this, cx| {
                            this.tools.command_selects.insert(
                                format!("{command_id}:{field_key}"),
                                targets[index].to_string(),
                            );
                            cx.notify();
                        }),
                        cx,
                    );
                    div().w(px(140.)).child(select).into_any_element()
                }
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
                        div()
                            .w(px(92.))
                            .flex_none()
                            .text_size(px(font::BASE))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(label_text),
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
                div()
                    .mb(px(spacing::N10))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!(def.desc_key).to_string()),
            )
            .children(fields)
            .child(output_block)
            .into_any_element()
    }
}
