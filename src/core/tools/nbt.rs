//! 生物 NBT 生成逻辑（对照 Tauri 版 nbt.ts / EntityNbtTool）。

use crate::core::tools::give::{ItemMods, build_trade_item, localized, max_version};

#[derive(Clone, Debug, Default)]
pub struct VillagerTrade {
    pub buy_id: String,
    pub buy_count: u32,
    /// 第二购买物品（可空）。
    pub buy_b_id: String,
    pub buy_b_count: u32,
    pub sell_id: String,
    pub sell_count: u32,
    pub max_uses: u32,
    pub reward_exp: bool,
}

#[derive(Clone, Debug, Default)]
pub struct VillagerOptions {
    /// 1.14+ 有职业/等级体系（VillagerData）；1.13 及以下无职业，仅 Offers 生效。
    pub era_modern: bool,
    pub profession: String,
    pub villager_type: String,
    pub level: u32,
    pub trades: Vec<VillagerTrade>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EntityFlags {
    pub no_ai: bool,
    pub invulnerable: bool,
    pub silent: bool,
    pub persist: bool,
    pub glowing: bool,
    pub no_gravity: bool,
}

fn json_str(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

fn clamp(value: u32, min: u32, max: u32) -> u32 {
    value.max(min).min(max)
}

/// 村民实体 NBT 内文（不含外层花括号）：`VillagerData:...,Offers:...`。
pub fn build_villager_nbt(options: &VillagerOptions, version: &str) -> String {
    let mut tags: Vec<String> = Vec::new();
    if options.era_modern {
        let profession = if crate::core::tools::nbt_data::VILLAGER_PROFESSIONS
            .iter()
            .any(|entry| entry.id == options.profession)
        {
            options.profession.as_str()
        } else {
            "none"
        };
        let villager_type = if crate::core::tools::nbt_data::VILLAGER_TYPES
            .iter()
            .any(|entry| entry.id == options.villager_type)
        {
            options.villager_type.as_str()
        } else {
            "plains"
        };
        let level = clamp(options.level, 1, 5);
        tags.push(format!(
            "VillagerData:{{profession:\"minecraft:{profession}\",level:{level},type:\"minecraft:{villager_type}\"}}"
        ));
    }
    if !options.trades.is_empty() {
        let recipes = options
            .trades
            .iter()
            .map(|trade| {
                let empty = ItemMods::default();
                let mut parts = Vec::new();
                parts.push(format!(
                    "buy:{}",
                    build_trade_item(&trade.buy_id, trade.buy_count, &empty, version, "")
                ));
                if !trade.buy_b_id.is_empty() {
                    parts.push(format!(
                        "buyB:{}",
                        build_trade_item(&trade.buy_b_id, trade.buy_b_count, &empty, version, "")
                    ));
                }
                parts.push(format!(
                    "sell:{}",
                    build_trade_item(&trade.sell_id, trade.sell_count, &empty, version, "")
                ));
                parts.push(format!("maxUses:{}", clamp(trade.max_uses, 1, 9999)));
                parts.push(format!(
                    "rewardExp:{}",
                    if trade.reward_exp { "1b" } else { "0b" }
                ));
                format!("{{{}}}", parts.join(","))
            })
            .collect::<Vec<_>>()
            .join(",");
        tags.push(format!("Offers:{{Recipes:[{recipes}]}}"));
    }
    tags.join(",")
}

/// 实体 NBT 内文（不含外层花括号）。
pub fn build_entity_nbt(
    version: &str,
    entity_id: &str,
    flags: EntityFlags,
    custom_name: &str,
    health: u32,
    villager: Option<&VillagerOptions>,
    extra: &str,
) -> String {
    let max = max_version(version);
    let mut parts: Vec<String> = Vec::new();
    if flags.no_ai && max >= 8.0 {
        parts.push("NoAI:1b".to_string());
    }
    if flags.invulnerable && max >= 8.0 {
        parts.push("Invulnerable:1b".to_string());
    }
    if flags.silent && max >= 8.0 {
        parts.push("Silent:1b".to_string());
    }
    if flags.persist && max >= 8.0 {
        parts.push("PersistenceRequired:1b".to_string());
    }
    if flags.glowing && max >= 9.0 {
        parts.push("Glowing:1b".to_string());
    }
    if flags.no_gravity && max >= 10.0 {
        parts.push("NoGravity:1b".to_string());
    }
    let name = custom_name.trim();
    if !name.is_empty() {
        parts.push(format!("CustomName:'\"{}\"'", json_str(name)));
    }
    if health > 0 {
        parts.push(format!("Health:{health}f"));
    }
    if entity_id == "villager"
        && let Some(options) = villager
    {
        let villager_nbt = build_villager_nbt(options, version);
        if !villager_nbt.is_empty() {
            parts.push(villager_nbt);
        }
    }
    let extra = crate::core::tools::give::normalize_fragment(extra);
    if !extra.is_empty() {
        parts.push(extra);
    }
    parts.join(",")
}

/// 实体 NBT 片段（带外层花括号；无内容时为空串）。
pub fn build_entity_fragment(
    version: &str,
    entity_id: &str,
    flags: EntityFlags,
    custom_name: &str,
    health: u32,
    villager: Option<&VillagerOptions>,
    extra: &str,
) -> String {
    let body = build_entity_nbt(
        version,
        entity_id,
        flags,
        custom_name,
        health,
        villager,
        extra,
    );
    if body.is_empty() {
        String::new()
    } else {
        format!("{{{body}}}")
    }
}

/// 完整 `/summon` 指令（无 NBT 时省略 NBT 段）。
pub fn build_entity_command(
    version: &str,
    entity_id: &str,
    flags: EntityFlags,
    custom_name: &str,
    health: u32,
    villager: Option<&VillagerOptions>,
    extra: &str,
) -> String {
    let id = entity_id.trim();
    if id.is_empty() {
        return String::new();
    }
    let fragment = build_entity_fragment(version, id, flags, custom_name, health, villager, extra);
    if fragment.is_empty() {
        format!("/summon {id} ~ ~ ~")
    } else {
        format!("/summon {id} ~ ~ ~ {fragment}")
    }
}

pub fn villager_profession_name(id: &str) -> String {
    crate::core::tools::nbt_data::VILLAGER_PROFESSIONS
        .iter()
        .find(|entry| entry.id == id)
        .map(|entry| localized(entry.name, entry.name_en).to_string())
        .unwrap_or_else(|| id.to_string())
}

pub fn villager_type_name(id: &str) -> String {
    crate::core::tools::nbt_data::VILLAGER_TYPES
        .iter()
        .find(|entry| entry.id == id)
        .map(|entry| localized(entry.name, entry.name_en).to_string())
        .unwrap_or_else(|| id.to_string())
}
