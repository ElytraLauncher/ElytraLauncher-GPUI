//! 工具箱：指令生成器面板（对照 Tauri CommandGeneratorTool）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::core::tools::command::{COMMANDS, CommandField, FieldKind, build};
use crate::core::tools::give::{enchant_name, localized};
use crate::core::tools::give_data::ENCHANTMENTS;
use crate::ui::components::controls;
use crate::ui::theme::*;

impl Shell {
    fn command_values(&self, cx: &Context<Self>) -> std::collections::HashMap<String, String> {
        let mut values = std::collections::HashMap::new();
        let def = &COMMANDS[self.tools.command_active];
        for field in def.fields {
            let key = format!("{}:{}", def.id, field.key);
            let value = match field.kind {
                FieldKind::Text | FieldKind::Num | FieldKind::Item => self
                    .tools
                    .command_inputs
                    .get(&key)
                    .map(|input| input.read(cx).value().to_string())
                    .unwrap_or_default(),
                FieldKind::Textarea => self
                    .tools
                    .command_areas
                    .get(&key)
                    .map(|area| area.read(cx).value().to_string())
                    .unwrap_or_default(),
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

    fn command_label(&self, field: &CommandField) -> String {
        match field.kind {
            FieldKind::Search => {
                let selected = self
                    .tools
                    .command_selects
                    .get(&format!(
                        "{}:{}",
                        COMMANDS[self.tools.command_active].id, field.key
                    ))
                    .cloned()
                    .unwrap_or_default();
                field
                    .options
                    .and_then(|options| options.iter().find(|entry| entry.id == selected))
                    .map(|entry| localized(entry.name, entry.name_en).to_string())
                    .unwrap_or_else(|| selected.clone())
            }
            FieldKind::EnchantSearch => {
                let selected = self
                    .tools
                    .command_selects
                    .get(&format!(
                        "{}:{}",
                        COMMANDS[self.tools.command_active].id, field.key
                    ))
                    .cloned()
                    .unwrap_or_default();
                if selected.is_empty() {
                    "—".to_string()
                } else {
                    enchant_name(&selected)
                }
            }
            _ => String::new(),
        }
    }

    pub(crate) fn tool_command_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let def = &COMMANDS[self.tools.command_active];

        let picker: Vec<AnyElement> = COMMANDS
            .iter()
            .enumerate()
            .map(|(index, command)| {
                let active = index == self.tools.command_active;
                div()
                    .id(SharedString::from(format!("command-pick-{index}")))
                    .px(px(spacing::N12))
                    .py(px(spacing::N5))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(if active {
                        rgba(palette.brand)
                    } else {
                        rgba(palette.border_default)
                    })
                    .bg(if active {
                        rgba(palette.brand_bg)
                    } else {
                        rgba(color::TRANSPARENT)
                    })
                    .cursor_pointer()
                    .text_size(px(font::SM))
                    .text_color(if active {
                        rgba(palette.brand)
                    } else {
                        rgba(palette.text_secondary)
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tools.command_active = index;
                        cx.notify();
                    }))
                    .child(command.name.to_string())
                    .into_any_element()
            })
            .collect();

        let mut fields: Vec<AnyElement> = Vec::new();
        for field in def.fields {
            let key = format!("{}:{}", def.id, field.key);
            let label = div()
                .w(px(96.))
                .flex_none()
                .text_size(px(font::BASE))
                .text_color(rgba(palette.text_secondary))
                .child(t!(field.label_key).to_string());
            let control: AnyElement = match field.kind {
                FieldKind::Text | FieldKind::Num | FieldKind::Item => {
                    let input = self.tools.command_inputs.get(&key);
                    match input {
                        Some(input) => div()
                            .w(px(240.))
                            .child(Input::new(input).h(px(30.)))
                            .into_any_element(),
                        None => div().into_any_element(),
                    }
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
                    let options: Vec<(String, String)> = field
                        .options
                        .map(|entries| {
                            entries
                                .iter()
                                .map(|entry| {
                                    (
                                        entry.id.to_string(),
                                        localized(entry.name, entry.name_en).to_string(),
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let current = self.command_label(field);
                    let command_id = def.id;
                    let field_key = field.key;
                    let select = controls::select_field(
                        self,
                        "command-search",
                        current,
                        options,
                        std::rc::Rc::new(move |index, this, cx| {
                            let options = COMMANDS
                                .iter()
                                .find(|command| command.id == command_id)
                                .and_then(|command| {
                                    command.fields.iter().find(|field| field.key == field_key)
                                })
                                .and_then(|field| field.options);
                            if let Some(entries) = options
                                && let Some(entry) = entries.get(index)
                            {
                                this.tools.command_selects.insert(
                                    format!("{command_id}:{field_key}"),
                                    entry.id.to_string(),
                                );
                            }
                            cx.notify();
                        }),
                        cx,
                    );
                    div().w(px(260.)).child(select).into_any_element()
                }
                FieldKind::EnchantSearch => {
                    let options: Vec<(String, String)> = ENCHANTMENTS
                        .iter()
                        .map(|enchant| (enchant.id.to_string(), enchant_name(enchant.id)))
                        .collect();
                    let current = self.command_label(field);
                    let command_id = def.id;
                    let field_key = field.key;
                    let select = controls::select_field(
                        self,
                        "command-enchant",
                        current,
                        options,
                        std::rc::Rc::new(move |index, this, cx| {
                            if let Some(enchant) = ENCHANTMENTS.get(index) {
                                this.tools.command_selects.insert(
                                    format!("{command_id}:{field_key}"),
                                    enchant.id.to_string(),
                                );
                            }
                            cx.notify();
                        }),
                        cx,
                    );
                    div().w(px(260.)).child(select).into_any_element()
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
            fields.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .child(label)
                    .child(control)
                    .into_any_element(),
            );
        }

        let values = self.command_values(cx);
        let output = build(def, &values, &self.tools.command_checks);
        let copy_output = output.clone();
        let output_block = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .pt(px(spacing::N10))
            .border_t_1()
            .border_color(rgba(palette.border_default))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(font::BASE))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(palette.text_primary))
                            .child(t!("tools.command.output").to_string()),
                    )
                    .child(
                        div()
                            .id("command-copy")
                            .flex()
                            .items_center()
                            .gap(px(spacing::N4))
                            .h(px(26.))
                            .px(px(spacing::N8))
                            .rounded(px(radius::SM))
                            .border_1()
                            .border_color(rgba(palette.border_default))
                            .cursor_pointer()
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.text_secondary))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if copy_output.is_empty() {
                                    return;
                                }
                                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                    copy_output.clone(),
                                ));
                                this.push_sys_log(t!("tools.command.copied").to_string());
                                cx.notify();
                            }))
                            .child(Icon::new(IconName::Copy).size(px(size::ICON_SM)))
                            .child(t!("common.action.copy").to_string()),
                    ),
            )
            .child(
                div()
                    .p(px(spacing::N8))
                    .rounded(px(radius::SM))
                    .bg(rgba(palette.surface_page))
                    .font_family("Consolas")
                    .text_size(px(font::SM))
                    .text_color(rgba(palette.text_secondary))
                    .child(if output.is_empty() {
                        t!("tools.command.outputEmpty").to_string()
                    } else {
                        output
                    }),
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
                    .children(picker),
            )
            .child(
                div()
                    .mb(px(spacing::N10))
                    .text_size(px(font::SM))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!(def.desc_key).to_string()),
            )
            .children(fields)
            .child(output_block)
            .into_any_element()
    }
}
