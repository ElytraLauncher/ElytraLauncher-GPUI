//! 生物 NBT 生成逻辑（对照 Tauri 版 nbt.ts / EntityNbtTool）。

use super::give::normalize_fragment;
use super::nbt_data::{VILLAGER_PROFESSIONS, VILLAGER_TYPES};
use crate::mc::give::{ItemMods, build_trade_item, is_modern, localized, max_version};

/// 交易槽自定义 NBT；按语法档位分开保存，切换版本不丢内容。
#[derive(Clone, Debug, Default)]
pub struct TradeItemNbt {
    pub modern: String,
    pub legacy: String,
}

impl TradeItemNbt {
    pub fn raw(&self, version: &str) -> &str {
        if is_modern(version) {
            &self.modern
        } else {
            &self.legacy
        }
    }

    pub fn is_empty(&self) -> bool {
        self.modern.trim().is_empty() && self.legacy.trim().is_empty()
    }
}

#[derive(Clone, Debug, Default)]
pub struct VillagerTrade {
    pub buy_id: String,
    pub buy_count: u32,
    pub buy_nbt: TradeItemNbt,
    /// 第二购买物品（可空）。
    pub buy_b_id: String,
    pub buy_b_count: u32,
    pub buy_b_nbt: TradeItemNbt,
    pub sell_id: String,
    pub sell_count: u32,
    pub sell_nbt: TradeItemNbt,
    pub max_uses: u32,
    pub reward_exp: bool,
}

fn build_trade_slot(id: &str, count: u32, nbt: &TradeItemNbt, version: &str) -> String {
    let raw = nbt.raw(version).trim();
    let mut mods = ItemMods::default();
    if raw.starts_with('{') {
        return build_trade_item(id, count, &mods, version, raw);
    }
    if is_modern(version) {
        mods.raw_modern = raw.to_string();
    } else {
        mods.raw_legacy = raw.to_string();
    }
    build_trade_item(id, count, &mods, version, "")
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
        let profession = if VILLAGER_PROFESSIONS
            .iter()
            .any(|entry| entry.id == options.profession)
        {
            options.profession.as_str()
        } else {
            "none"
        };
        let villager_type = if VILLAGER_TYPES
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
                let mut parts = Vec::new();
                parts.push(format!(
                    "buy:{}",
                    build_trade_slot(&trade.buy_id, trade.buy_count, &trade.buy_nbt, version)
                ));
                if !trade.buy_b_id.is_empty() {
                    parts.push(format!(
                        "buyB:{}",
                        build_trade_slot(
                            &trade.buy_b_id,
                            trade.buy_b_count,
                            &trade.buy_b_nbt,
                            version
                        )
                    ));
                }
                parts.push(format!(
                    "sell:{}",
                    build_trade_slot(&trade.sell_id, trade.sell_count, &trade.sell_nbt, version)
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
    let extra = normalize_fragment(extra);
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
    VILLAGER_PROFESSIONS
        .iter()
        .find(|entry| entry.id == id)
        .map(|entry| localized(entry.name, entry.name_en).to_string())
        .unwrap_or_else(|| id.to_string())
}

pub fn villager_type_name(id: &str) -> String {
    VILLAGER_TYPES
        .iter()
        .find(|entry| entry.id == id)
        .map(|entry| localized(entry.name, entry.name_en).to_string())
        .unwrap_or_else(|| id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trade(nbt: TradeItemNbt) -> VillagerTrade {
        VillagerTrade {
            buy_id: "emerald".into(),
            buy_count: 2,
            buy_nbt: nbt,
            buy_b_id: String::new(),
            buy_b_count: 1,
            buy_b_nbt: TradeItemNbt::default(),
            sell_id: "book".into(),
            sell_count: 1,
            sell_nbt: TradeItemNbt::default(),
            max_uses: 8,
            reward_exp: true,
        }
    }

    fn options(trade: VillagerTrade) -> VillagerOptions {
        VillagerOptions {
            era_modern: false,
            trades: vec![trade],
            ..VillagerOptions::default()
        }
    }

    #[test]
    fn trade_nbt_uses_the_matching_syntax_bucket() {
        let trade = trade(TradeItemNbt {
            modern: "custom_name='\"Modern\"'".into(),
            legacy: "display:{Name:'\"Legacy\"'}".into(),
        });
        let modern = build_villager_nbt(&options(trade.clone()), "1.21.4");
        assert!(modern.contains("custom_name='\"Modern\"'"), "{modern}");
        let legacy = build_villager_nbt(&options(trade), "1.12.2");
        assert!(legacy.contains("display:{Name:'\"Legacy\"'}"), "{legacy}");
    }

    #[test]
    fn leading_brace_replaces_the_whole_trade_item() {
        let trade = trade(TradeItemNbt {
            modern: r#"{id:"minecraft:diamond",count:5}"#.into(),
            legacy: String::new(),
        });
        let nbt = build_villager_nbt(&options(trade), "1.21.4");
        assert!(
            nbt.contains(r#"buy:{id:"minecraft:diamond",count:5}"#),
            "{nbt}"
        );
    }
}
