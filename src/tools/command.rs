//! 指令生成器：schema 数据 + 构建函数（对照 Tauri 版 commands.ts）。

use std::collections::HashMap;

use crate::tools::command_data::{GAMERULES, NamedEntry, POTION_EFFECTS};
use crate::tools::gamerule_data;
use crate::tools::give::{components_to_command, localized, normalize_fragment, parse_item_stack};
use crate::tools::nbt_data::SUMMON_ENTITIES;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Item,
    Target,
    Search,
    EnchantSearch,
    Text,
    Textarea,
    Num,
    Check,
}

pub struct CommandField {
    pub key: &'static str,
    pub kind: FieldKind,
    pub label_key: &'static str,
    pub default: &'static str,
    pub options: Option<&'static [NamedEntry]>,
    #[allow(dead_code)]
    pub min: f32,
    #[allow(dead_code)]
    pub max: f32,
}

pub struct CommandDef {
    pub id: &'static str,
    pub name: &'static str,
    pub desc_key: &'static str,
    pub fields: &'static [CommandField],
}

/// `/gamerule` 选项显示为 `中文名（规则 ID）`；其他指令保留原标签。
pub fn option_label(def_id: &str, entry: &NamedEntry) -> String {
    let name = if def_id == "gamerule" {
        gamerule_data::label(entry.id)
            .map(|(zh, en)| localized(zh, en))
            .unwrap_or_else(|| localized(entry.name, entry.name_en))
    } else {
        localized(entry.name, entry.name_en)
    };
    if def_id == "gamerule" {
        format!("{name}（{}）", entry.id)
    } else {
        name.to_string()
    }
}

/// 指令参数字段的默认占位文案（对齐 Tauri 的 placeholders）。
pub fn field_placeholder(def_id: &str, field_key: &str) -> Option<&'static str> {
    match (def_id, field_key) {
        ("give", "item") => Some("tools.command.defs.give.placeholders.item"),
        ("give", "nbt") => Some("tools.command.defs.give.placeholders.nbt"),
        ("summon", "nbt") => Some("tools.command.defs.summon.placeholders.nbt"),
        ("gamerule", "value") => Some("tools.command.defs.gamerule.placeholders.value"),
        _ => None,
    }
}

const GIVE_FIELDS: &[CommandField] = &[
    CommandField {
        key: "item",
        kind: FieldKind::Item,
        label_key: "tools.command.defs.give.fields.item",
        default: "",
        options: None,
        min: 0.0,
        max: 0.0,
    },
    CommandField {
        key: "count",
        kind: FieldKind::Num,
        label_key: "tools.command.defs.give.fields.count",
        default: "1",
        options: None,
        min: 1.0,
        max: 99.0,
    },
    CommandField {
        key: "nbt",
        kind: FieldKind::Textarea,
        label_key: "tools.command.defs.give.fields.nbt",
        default: "",
        options: None,
        min: 0.0,
        max: 0.0,
    },
];

const SUMMON_FIELDS: &[CommandField] = &[
    CommandField {
        key: "entity",
        kind: FieldKind::Search,
        label_key: "tools.command.defs.summon.fields.entity",
        default: "zombie",
        options: Some(SUMMON_ENTITIES),
        min: 0.0,
        max: 0.0,
    },
    CommandField {
        key: "pos",
        kind: FieldKind::Text,
        label_key: "tools.command.defs.summon.fields.pos",
        default: "~ ~ ~",
        options: None,
        min: 0.0,
        max: 0.0,
    },
    CommandField {
        key: "nbt",
        kind: FieldKind::Textarea,
        label_key: "tools.command.defs.summon.fields.nbt",
        default: "",
        options: None,
        min: 0.0,
        max: 0.0,
    },
];

const EFFECT_FIELDS: &[CommandField] = &[
    CommandField {
        key: "target",
        kind: FieldKind::Target,
        label_key: "tools.command.defs.effect.fields.target",
        default: "@p",
        options: None,
        min: 0.0,
        max: 0.0,
    },
    CommandField {
        key: "effect",
        kind: FieldKind::Search,
        label_key: "tools.command.defs.effect.fields.effect",
        default: "speed",
        options: Some(POTION_EFFECTS),
        min: 0.0,
        max: 0.0,
    },
    CommandField {
        key: "duration",
        kind: FieldKind::Num,
        label_key: "tools.command.defs.effect.fields.duration",
        default: "30",
        options: None,
        min: 1.0,
        max: 1_000_000.0,
    },
    CommandField {
        key: "amplifier",
        kind: FieldKind::Num,
        label_key: "tools.command.defs.effect.fields.amplifier",
        default: "0",
        options: None,
        min: 0.0,
        max: 255.0,
    },
    CommandField {
        key: "hide",
        kind: FieldKind::Check,
        label_key: "tools.command.defs.effect.fields.hide",
        default: "false",
        options: None,
        min: 0.0,
        max: 0.0,
    },
];

const ENCHANT_FIELDS: &[CommandField] = &[
    CommandField {
        key: "target",
        kind: FieldKind::Target,
        label_key: "tools.command.defs.enchant.fields.target",
        default: "@p",
        options: None,
        min: 0.0,
        max: 0.0,
    },
    CommandField {
        key: "enchantment",
        kind: FieldKind::EnchantSearch,
        label_key: "tools.command.defs.enchant.fields.enchantment",
        default: "sharpness",
        options: None,
        min: 0.0,
        max: 0.0,
    },
    CommandField {
        key: "level",
        kind: FieldKind::Num,
        label_key: "tools.command.defs.enchant.fields.level",
        default: "1",
        options: None,
        min: 1.0,
        max: 255.0,
    },
];

const GAMERULE_FIELDS: &[CommandField] = &[
    CommandField {
        key: "rule",
        kind: FieldKind::Search,
        label_key: "tools.command.defs.gamerule.fields.rule",
        default: "keepInventory",
        options: Some(GAMERULES),
        min: 0.0,
        max: 0.0,
    },
    CommandField {
        key: "value",
        kind: FieldKind::Text,
        label_key: "tools.command.defs.gamerule.fields.value",
        default: "",
        options: None,
        min: 0.0,
        max: 0.0,
    },
];

pub const COMMANDS: &[CommandDef] = &[
    CommandDef {
        id: "give",
        name: "/give",
        desc_key: "tools.command.defs.give.desc",
        fields: GIVE_FIELDS,
    },
    CommandDef {
        id: "summon",
        name: "/summon",
        desc_key: "tools.command.defs.summon.desc",
        fields: SUMMON_FIELDS,
    },
    CommandDef {
        id: "effect",
        name: "/effect",
        desc_key: "tools.command.defs.effect.desc",
        fields: EFFECT_FIELDS,
    },
    CommandDef {
        id: "enchant",
        name: "/enchant",
        desc_key: "tools.command.defs.enchant.desc",
        fields: ENCHANT_FIELDS,
    },
    CommandDef {
        id: "gamerule",
        name: "/gamerule",
        desc_key: "tools.command.defs.gamerule.desc",
        fields: GAMERULE_FIELDS,
    },
];

/// 命名空间化（无前缀时补 minecraft:）。
fn ns(id: &str) -> String {
    if id.contains(':') {
        id.to_string()
    } else {
        format!("minecraft:{id}")
    }
}

fn text<'a>(values: &'a HashMap<String, String>, key: &str) -> &'a str {
    values.get(key).map(String::as_str).unwrap_or("")
}

fn number(values: &HashMap<String, String>, key: &str, fallback: f32) -> f32 {
    values
        .get(key)
        .and_then(|raw| raw.trim().parse::<f32>().ok())
        .unwrap_or(fallback)
}

fn clamp_num(value: f32, min: f32, max: f32) -> i64 {
    value.round().clamp(min, max) as i64
}

/// 顶层是否存在未包裹的 `=`（组件内文判定）。
fn has_top_level_equals(text: &str) -> bool {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in text.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            '=' if depth == 0 => return true,
            _ => {}
        }
    }
    false
}

pub fn build(
    command: &CommandDef,
    values: &HashMap<String, String>,
    checks: &HashMap<String, bool>,
) -> String {
    match command.id {
        "give" => {
            let count = clamp_num(number(values, "count", 1.0), 1.0, 99.0);
            let extra = normalize_fragment(text(values, "nbt"));
            // 粘贴完整物品栈时以栈内 id/数量为准，直接生成可执行指令。
            if let Some(stack) = parse_item_stack(&extra) {
                let stack_count = stack
                    .count
                    .map(|value| i64::from(value).clamp(1, 99))
                    .unwrap_or(count);
                let item = ns(&stack.id);
                if let Some(components) = stack.components {
                    return format!("/give @p {item}[{components}] {stack_count}");
                }
                if stack.legacy_tags.is_some() {
                    return format!("/summon item ~ ~ ~ {{Item:{{{extra}}}}}");
                }
                return format!("/give @p {item} {stack_count}");
            }
            let item = text(values, "item").trim();
            if item.is_empty() {
                return String::new();
            }
            let head = format!("/give @p {}", ns(item));
            if extra.is_empty() {
                return format!("{head} {count}");
            }
            if extra.starts_with('"') || has_top_level_equals(&extra) {
                return format!("{head}[{}] {count}", components_to_command(&extra));
            }
            // 旧版 NBT 无法进入现代 /give，改用掉落物形式，与物品 NBT 生成器一致。
            format!(
                "/summon item ~ ~ ~ {{Item:{{id:\"{}\",Count:{count}b,tag:{{{extra}}}}}}}",
                ns(item)
            )
        }
        "summon" => {
            let entity = text(values, "entity").trim();
            if entity.is_empty() {
                return String::new();
            }
            let default_pos = "~ ~ ~";
            let pos = {
                let raw = text(values, "pos").trim();
                if raw.is_empty() { default_pos } else { raw }
            };
            let nbt = normalize_fragment(text(values, "nbt"));
            if nbt.is_empty() {
                format!("/summon {} {pos}", ns(entity))
            } else {
                format!("/summon {} {pos} {{{nbt}}}", ns(entity))
            }
        }
        "effect" => {
            let default_target = "@p";
            let target = {
                let raw = text(values, "target").trim();
                if raw.is_empty() { default_target } else { raw }
            };
            let effect = text(values, "effect").trim();
            if effect.is_empty() {
                return String::new();
            }
            let duration = clamp_num(number(values, "duration", 30.0), 1.0, 1_000_000.0);
            let amplifier = clamp_num(number(values, "amplifier", 0.0), 0.0, 255.0);
            let hide = checks
                .get(&format!("{}:hide", command.id))
                .copied()
                .unwrap_or(false);
            let tail = if hide { " true" } else { "" };
            format!(
                "/effect give {target} {} {duration} {amplifier}{tail}",
                ns(effect)
            )
        }
        "enchant" => {
            let default_target = "@p";
            let target = {
                let raw = text(values, "target").trim();
                if raw.is_empty() { default_target } else { raw }
            };
            let enchantment = text(values, "enchantment").trim();
            if enchantment.is_empty() {
                return String::new();
            }
            let level = clamp_num(number(values, "level", 1.0), 1.0, 255.0);
            format!("/enchant {target} {} {level}", ns(enchantment))
        }
        "gamerule" => {
            let rule = text(values, "rule").trim();
            if rule.is_empty() {
                return String::new();
            }
            let value = text(values, "value").trim();
            if value.is_empty() {
                format!("/gamerule {rule}")
            } else {
                format!("/gamerule {rule} {value}")
            }
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::give::{EnchantInput, ItemMods, build_trade_item};

    fn give_def() -> &'static CommandDef {
        COMMANDS.iter().find(|def| def.id == "give").unwrap()
    }

    fn build_give(item: &str, nbt: &str) -> String {
        let mut values = HashMap::new();
        values.insert("item".to_string(), item.to_string());
        values.insert("count".to_string(), "1".to_string());
        values.insert("nbt".to_string(), nbt.to_string());
        build(give_def(), &values, &HashMap::new())
    }

    fn mods() -> ItemMods {
        ItemMods {
            enchantments: vec![EnchantInput {
                id: "sharpness".to_string(),
                level: 5,
            }],
            ..ItemMods::default()
        }
    }

    #[test]
    fn give_accepts_pasted_modern_stack() {
        let stack = build_trade_item("diamond_sword", 1, &mods(), "1.21.2-1.21.4", "");
        assert_eq!(
            build_give("stone", &stack),
            r#"/give @p minecraft:diamond_sword[minecraft:enchantments={levels:{"minecraft:sharpness":5}}] 1"#
        );
    }

    #[test]
    fn give_accepts_component_fragment_with_quoted_key() {
        assert_eq!(
            build_give("diamond_sword", r#""minecraft:custom_model_data":7"#),
            r#"/give @p minecraft:diamond_sword[minecraft:custom_model_data=7] 1"#
        );
    }

    #[test]
    fn give_turns_legacy_nbt_into_item_drop() {
        assert_eq!(
            build_give("diamond_sword", "CustomModelData:7"),
            r#"/summon item ~ ~ ~ {Item:{id:"minecraft:diamond_sword",Count:1b,tag:{CustomModelData:7}}}"#
        );
    }

    #[test]
    fn give_accepts_pasted_legacy_stack() {
        let stack = build_trade_item("diamond_sword", 1, &mods(), "1.19-1.20.4", "");
        assert_eq!(
            build_give("stone", &stack),
            format!("/summon item ~ ~ ~ {{Item:{stack}}}")
        );
    }
}
