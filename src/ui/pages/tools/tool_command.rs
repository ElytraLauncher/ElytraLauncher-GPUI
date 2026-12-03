//! 工具箱：指令生成器面板（对照 Tauri CommandGeneratorTool）。

use crate::ui::ds::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::mc::command::{self, COMMANDS, CommandDef, CommandField, FieldKind, build};
use crate::mc::give::{enchant_name, localized};
use crate::mc::give_data::{ENCHANTMENTS, GIVE_ITEMS};
use crate::mc::target;
use crate::ui::components::controls;
use crate::ui::components::output::{OutputBlock, output_block};
use crate::ui::ds::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::ds::combobox::{Combobox, ComboboxOption};
use crate::ui::ds::field::{FieldRow, field_row, number_input};
use crate::ui::ds::icon::IconName;
use crate::ui::ds::segmented::{SegmentedControl, SegmentedItem, SegmentedStyle, segmented};
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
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

    fn command_search_field(
        &self,
        def: &CommandDef,
        field: &CommandField,
        options: Vec<ComboboxOption>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = format!("{}:{}", def.id, field.key);
        let Some(input) = self.tools.command_inputs.get(&key) else {
            return div().into_any_element();
        };
        let id = format!("command-search-{key}");
        let selected = self.tools.command_selects.get(&key).cloned();
        let pick_key = key.clone();
        let shell = cx.entity();
        let select = Combobox::new(
            SharedString::from(id),
            input,
            options,
            selected.map(Into::into),
        )
        .allow_custom(field.kind == FieldKind::Search)
        .empty_label(t!("tools.search.empty").to_string())
        .on_pick(move |value, _window, cx| {
            shell.update(cx, |this, cx| {
                this.tools
                    .command_selects
                    .insert(pick_key.clone(), value.to_string());
                cx.notify();
            });
        });
        div()
            .flex_1()
            .min_w(px(0.))
            .max_w(px(360.))
            .child(select)
            .into_any_element()
    }

    fn command_target_field(
        &self,
        def: &CommandDef,
        field: &CommandField,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = format!("{}:{}", def.id, field.key);
        let selector = self
            .tools
            .command_targets
            .get(&key)
            .cloned()
            .unwrap_or_default();
        let expanded = self.tools.command_target_expanded.contains(&key);
        let base_options = vec![
            (
                "@e".to_string(),
                t!("tools.target.baseAllEntities").to_string(),
            ),
            (
                "@a".to_string(),
                t!("tools.target.baseAllPlayers").to_string(),
            ),
            (
                "@p".to_string(),
                t!("tools.target.baseNearestPlayer").to_string(),
            ),
            ("@s".to_string(), t!("tools.target.baseSelf").to_string()),
            (
                "@r".to_string(),
                t!("tools.target.baseRandomPlayer").to_string(),
            ),
        ];
        let base_label = base_options
            .iter()
            .find(|(value, _)| value == &selector.base)
            .map(|(_, label)| label.clone())
            .unwrap_or_else(|| selector.base.clone());
        let base_key = key.clone();
        let base_select = controls::select_field(
            self,
            "command-target-base",
            base_label,
            base_options,
            std::rc::Rc::new(move |index, this, cx| {
                let bases = ["@e", "@a", "@p", "@s", "@r"];
                if let Some(model) = this.tools.command_targets.get_mut(&base_key) {
                    model.base = bases[index.min(4)].to_string();
                }
                cx.notify();
            }),
            cx,
        );
        let toggle_key = key.clone();
        let toggle = action_button(
            SharedString::from(format!("command-target-expand-{key}")),
            Some(if expanded {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            }),
            t!("tools.target.conditions").to_string(),
            ButtonTone::Secondary,
            ButtonSize::Sm,
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            let expanded = this.tools.command_target_expanded.remove(&toggle_key);
            if !expanded {
                this.tools
                    .command_target_expanded
                    .insert(toggle_key.clone());
            }
            cx.notify();
        }));
        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N6))
            .w_full()
            .min_w(px(0.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .w(relative(0.16))
                            .min_w(px(110.))
                            .max_w(px(190.))
                            .child(base_select),
                    )
                    .child(toggle)
                    .child(
                        Text::new(target::serialize(&selector))
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Sm)
                            .font_family("Consolas")
                            .flex_1()
                            .min_w(px(0.))
                            .truncate(),
                    ),
            );
        if !expanded {
            return root.into_any_element();
        }
        let input = |part: &str, ratio: Option<f32>| -> AnyElement {
            self.tools
                .command_target_inputs
                .get(&format!("{key}:{part}"))
                .map(|entity| {
                    let wrapper = match ratio {
                        Some(ratio) => div().w(relative(ratio)).min_w(px(64.)),
                        None => div().flex_1().min_w(px(120.)),
                    };
                    wrapper
                        .child(Input::new(entity).h(px(size::INPUT_H)))
                        .into_any_element()
                })
                .unwrap_or_else(|| div().into_any_element())
        };
        let mut panel = Surface::page()
            .border_0()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.target.distance").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(input("distance_min", Some(0.14)))
                    .child(Text::new("..".to_string()).tone(TextTone::Tertiary))
                    .child(input("distance_max", Some(0.14)))
                    .child(
                        Text::new(t!("tools.target.openRangeHint").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs),
                    ),
            );
        if selector.base == "@e" {
            panel = panel.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.target.type").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(input("type", None)),
            );
        }
        let sort_options = vec![
            ("".to_string(), t!("tools.target.sortDefault").to_string()),
            (
                "nearest".to_string(),
                t!("tools.target.sortNearest").to_string(),
            ),
            (
                "furthest".to_string(),
                t!("tools.target.sortFurthest").to_string(),
            ),
            (
                "random".to_string(),
                t!("tools.target.sortRandom").to_string(),
            ),
            (
                "arbitrary".to_string(),
                t!("tools.target.sortArbitrary").to_string(),
            ),
        ];
        let sort_label = sort_options
            .iter()
            .find(|(value, _)| value == &selector.sort)
            .map(|(_, label)| label.clone())
            .unwrap_or_else(|| t!("tools.target.sortDefault").to_string());
        let sort_key = key.clone();
        let sort_select = controls::select_field(
            self,
            "command-target-sort",
            sort_label,
            sort_options,
            std::rc::Rc::new(move |index, this, cx| {
                let sorts = ["", "nearest", "furthest", "random", "arbitrary"];
                if let Some(model) = this.tools.command_targets.get_mut(&sort_key) {
                    model.sort = sorts[index.min(4)].to_string();
                }
                cx.notify();
            }),
            cx,
        );
        panel = panel.child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .child(
                    Text::new(t!("tools.target.count").to_string())
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm)
                        .flex_none()
                        .min_w(px(56.)),
                )
                .child(input("limit", Some(0.12)))
                .child(
                    Text::new(t!("tools.target.sort").to_string())
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(110.))
                        .max_w(px(190.))
                        .child(sort_select),
                ),
        );
        let name_key = key.clone();
        let exclude_name = controls::check_toggle(
            self,
            SharedString::from(format!("command-target-name-negate-{key}")),
            selector.name.negate,
            t!("tools.target.exclude").to_string(),
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(model) = this.tools.command_targets.get_mut(&name_key) {
                model.name.negate = !model.name.negate;
            }
            cx.notify();
        }));
        let tag_key = key.clone();
        let exclude_tag = controls::check_toggle(
            self,
            SharedString::from(format!("command-target-tag-negate-{key}")),
            selector.tag.negate,
            t!("tools.target.exclude").to_string(),
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(model) = this.tools.command_targets.get_mut(&tag_key) {
                model.tag.negate = !model.tag.negate;
            }
            cx.notify();
        }));
        panel = panel
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.target.name").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(input("name", None))
                    .child(exclude_name),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.target.tag").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(input("tag", None))
                    .child(exclude_tag),
            );
        if selector.base != "@e" {
            let gamemode_options = vec![
                ("".to_string(), t!("tools.target.gamemodeAny").to_string()),
                (
                    "survival".to_string(),
                    t!("tools.target.gamemodeSurvival").to_string(),
                ),
                (
                    "creative".to_string(),
                    t!("tools.target.gamemodeCreative").to_string(),
                ),
                (
                    "adventure".to_string(),
                    t!("tools.target.gamemodeAdventure").to_string(),
                ),
                (
                    "spectator".to_string(),
                    t!("tools.target.gamemodeSpectator").to_string(),
                ),
            ];
            let gamemode_label = gamemode_options
                .iter()
                .find(|(value, _)| value == &selector.gamemode.value)
                .map(|(_, label)| label.clone())
                .unwrap_or_else(|| t!("tools.target.gamemodeAny").to_string());
            let gamemode_key = key.clone();
            let gamemode_select = controls::select_field(
                self,
                "command-target-gamemode",
                gamemode_label,
                gamemode_options,
                std::rc::Rc::new(move |index, this, cx| {
                    let values = ["", "survival", "creative", "adventure", "spectator"];
                    if let Some(model) = this.tools.command_targets.get_mut(&gamemode_key) {
                        model.gamemode.value = values[index.min(4)].to_string();
                    }
                    cx.notify();
                }),
                cx,
            );
            let negate_key = key.clone();
            let exclude_gamemode = controls::check_toggle(
                self,
                SharedString::from(format!("command-target-gamemode-negate-{key}")),
                selector.gamemode.negate,
                t!("tools.target.exclude").to_string(),
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(model) = this.tools.command_targets.get_mut(&negate_key) {
                    model.gamemode.negate = !model.gamemode.negate;
                }
                cx.notify();
            }));
            panel = panel.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.target.gamemode").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(110.))
                            .max_w(px(190.))
                            .child(gamemode_select),
                    )
                    .child(exclude_gamemode),
            );
        }
        let extra_area = self.tools.command_target_areas.get(&key).map(|area| {
            div()
                .flex_1()
                .min_w(px(0.))
                .child(Textarea::new(area))
                .into_any_element()
        });
        panel = panel.child(
            div()
                .flex()
                .items_start()
                .gap(px(spacing::N8))
                .child(
                    Text::new(t!("tools.target.extra").to_string())
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm)
                        .flex_none()
                        .min_w(px(56.))
                        .flex_none(),
                )
                .children(extra_area),
        );
        root = root.child(panel);
        root.into_any_element()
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
                            .min_w(px(72.)),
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
