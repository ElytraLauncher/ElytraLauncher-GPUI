#![allow(dead_code)]
//! 指令生成器数据表（由 Tauri 版 nbt.ts / mcData.ts 转换，勿手改）。

pub use crate::core::tools::nbt_data::NamedEntry;

pub const POTION_EFFECTS: &[NamedEntry] = &[
    NamedEntry {
        id: "speed",
        name: "速度",
        name_en: "Speed",
    },
    NamedEntry {
        id: "slowness",
        name: "缓慢",
        name_en: "Slowness",
    },
    NamedEntry {
        id: "haste",
        name: "急迫",
        name_en: "Haste",
    },
    NamedEntry {
        id: "mining_fatigue",
        name: "挖掘疲劳",
        name_en: "Mining Fatigue",
    },
    NamedEntry {
        id: "strength",
        name: "力量",
        name_en: "Strength",
    },
    NamedEntry {
        id: "instant_health",
        name: "瞬间治疗",
        name_en: "Instant Health",
    },
    NamedEntry {
        id: "instant_damage",
        name: "瞬间伤害",
        name_en: "Instant Damage",
    },
    NamedEntry {
        id: "jump_boost",
        name: "跳跃提升",
        name_en: "Jump Boost",
    },
    NamedEntry {
        id: "nausea",
        name: "反胃",
        name_en: "Nausea",
    },
    NamedEntry {
        id: "regeneration",
        name: "再生",
        name_en: "Regeneration",
    },
    NamedEntry {
        id: "resistance",
        name: "抗性提升",
        name_en: "Resistance",
    },
    NamedEntry {
        id: "fire_resistance",
        name: "火焰抗性",
        name_en: "Fire Resistance",
    },
    NamedEntry {
        id: "water_breathing",
        name: "水下呼吸",
        name_en: "Water Breathing",
    },
    NamedEntry {
        id: "invisibility",
        name: "隐身",
        name_en: "Invisibility",
    },
    NamedEntry {
        id: "blindness",
        name: "失明",
        name_en: "Blindness",
    },
    NamedEntry {
        id: "night_vision",
        name: "夜视",
        name_en: "Night Vision",
    },
    NamedEntry {
        id: "hunger",
        name: "饥饿",
        name_en: "Hunger",
    },
    NamedEntry {
        id: "weakness",
        name: "虚弱",
        name_en: "Weakness",
    },
    NamedEntry {
        id: "poison",
        name: "中毒",
        name_en: "Poison",
    },
    NamedEntry {
        id: "wither",
        name: "凋零",
        name_en: "Wither",
    },
    NamedEntry {
        id: "health_boost",
        name: "生命提升",
        name_en: "Health Boost",
    },
    NamedEntry {
        id: "absorption",
        name: "伤害吸收",
        name_en: "Absorption",
    },
    NamedEntry {
        id: "saturation",
        name: "饱和",
        name_en: "Saturation",
    },
    NamedEntry {
        id: "glowing",
        name: "发光",
        name_en: "Glowing",
    },
    NamedEntry {
        id: "levitation",
        name: "漂浮",
        name_en: "Levitation",
    },
    NamedEntry {
        id: "luck",
        name: "幸运",
        name_en: "Luck",
    },
    NamedEntry {
        id: "unluck",
        name: "霉运",
        name_en: "Bad Luck",
    },
    NamedEntry {
        id: "slow_falling",
        name: "缓降",
        name_en: "Slow Falling",
    },
    NamedEntry {
        id: "conduit_power",
        name: "潮涌能量",
        name_en: "Conduit Power",
    },
    NamedEntry {
        id: "dolphins_grace",
        name: "海豚的恩惠",
        name_en: "Dolphin's Grace",
    },
    NamedEntry {
        id: "bad_omen",
        name: "不祥之兆",
        name_en: "Bad Omen",
    },
    NamedEntry {
        id: "hero_of_the_village",
        name: "村庄英雄",
        name_en: "Hero of the Village",
    },
    NamedEntry {
        id: "darkness",
        name: "黑暗",
        name_en: "Darkness",
    },
    NamedEntry {
        id: "trial_omen",
        name: "试炼之兆",
        name_en: "Trial Omen",
    },
    NamedEntry {
        id: "raid_omen",
        name: "袭击之兆",
        name_en: "Raid Omen",
    },
    NamedEntry {
        id: "wind_charged",
        name: "风击",
        name_en: "Wind Charged",
    },
    NamedEntry {
        id: "weaving",
        name: "盘丝",
        name_en: "Weaving",
    },
    NamedEntry {
        id: "oozing",
        name: "渗浆",
        name_en: "Oozing",
    },
    NamedEntry {
        id: "infested",
        name: "寄生",
        name_en: "Infested",
    },
];

pub const GAMERULES: &[NamedEntry] = &[
    NamedEntry {
        id: "keepInventory",
        name: "keepInventory",
        name_en: "Keep Inventory",
    },
    NamedEntry {
        id: "mobGriefing",
        name: "mobGriefing",
        name_en: "Mob Griefing",
    },
    NamedEntry {
        id: "doMobSpawning",
        name: "doMobSpawning",
        name_en: "Do Mob Spawning",
    },
    NamedEntry {
        id: "doMobLoot",
        name: "doMobLoot",
        name_en: "Do Mob Loot",
    },
    NamedEntry {
        id: "doTileDrops",
        name: "doTileDrops",
        name_en: "Do Tile Drops",
    },
    NamedEntry {
        id: "doEntityDrops",
        name: "doEntityDrops",
        name_en: "Do Entity Drops",
    },
    NamedEntry {
        id: "doDaylightCycle",
        name: "doDaylightCycle",
        name_en: "Do Daylight Cycle",
    },
    NamedEntry {
        id: "doWeatherCycle",
        name: "doWeatherCycle",
        name_en: "Do Weather Cycle",
    },
    NamedEntry {
        id: "doFireTick",
        name: "doFireTick",
        name_en: "Do Fire Tick",
    },
    NamedEntry {
        id: "doInsomnia",
        name: "doInsomnia",
        name_en: "Do Insomnia",
    },
    NamedEntry {
        id: "doImmediateRespawn",
        name: "doImmediateRespawn",
        name_en: "Do Immediate Respawn",
    },
    NamedEntry {
        id: "doPatrolSpawning",
        name: "doPatrolSpawning",
        name_en: "Do Patrol Spawning",
    },
    NamedEntry {
        id: "doTraderSpawning",
        name: "doTraderSpawning",
        name_en: "Do Trader Spawning",
    },
    NamedEntry {
        id: "doWardenSpawning",
        name: "doWardenSpawning",
        name_en: "Do Warden Spawning",
    },
    NamedEntry {
        id: "doVinesSpread",
        name: "doVinesSpread",
        name_en: "Do Vines Spread",
    },
    NamedEntry {
        id: "doLimitedCrafting",
        name: "doLimitedCrafting",
        name_en: "Do Limited Crafting",
    },
    NamedEntry {
        id: "naturalRegeneration",
        name: "naturalRegeneration",
        name_en: "Natural Regeneration",
    },
    NamedEntry {
        id: "fallDamage",
        name: "fallDamage",
        name_en: "Fall Damage",
    },
    NamedEntry {
        id: "fireDamage",
        name: "fireDamage",
        name_en: "Fire Damage",
    },
    NamedEntry {
        id: "drowningDamage",
        name: "drowningDamage",
        name_en: "Drowning Damage",
    },
    NamedEntry {
        id: "freezingDamage",
        name: "freezingDamage",
        name_en: "Freezing Damage",
    },
    NamedEntry {
        id: "ignoreSleepingPlayers",
        name: "ignoreSleepingPlayers",
        name_en: "Ignore Sleeping Players",
    },
    NamedEntry {
        id: "showDeathMessages",
        name: "showDeathMessages",
        name_en: "Show Death Messages",
    },
    NamedEntry {
        id: "announceAdvancements",
        name: "announceAdvancements",
        name_en: "Announce Advancements",
    },
    NamedEntry {
        id: "sendCommandFeedback",
        name: "sendCommandFeedback",
        name_en: "Send Command Feedback",
    },
    NamedEntry {
        id: "commandBlockOutput",
        name: "commandBlockOutput",
        name_en: "Command Block Output",
    },
    NamedEntry {
        id: "logAdminCommands",
        name: "logAdminCommands",
        name_en: "Log Admin Commands",
    },
    NamedEntry {
        id: "reducedDebugInfo",
        name: "reducedDebugInfo",
        name_en: "Reduced Debug Info",
    },
    NamedEntry {
        id: "spectatorsGenerateChunks",
        name: "spectatorsGenerateChunks",
        name_en: "Spectators Generate Chunks",
    },
    NamedEntry {
        id: "disableElytraMovementCheck",
        name: "disableElytraMovementCheck",
        name_en: "Disable Elytra Movement Check",
    },
    NamedEntry {
        id: "disableRaids",
        name: "disableRaids",
        name_en: "Disable Raids",
    },
    NamedEntry {
        id: "forgiveDeadPlayers",
        name: "forgiveDeadPlayers",
        name_en: "Forgive Dead Players",
    },
    NamedEntry {
        id: "universalAnger",
        name: "universalAnger",
        name_en: "Universal Anger",
    },
    NamedEntry {
        id: "globalSoundEvents",
        name: "globalSoundEvents",
        name_en: "Global Sound Events",
    },
    NamedEntry {
        id: "projectilesCanBreakBlocks",
        name: "projectilesCanBreakBlocks",
        name_en: "Projectiles Can Break Blocks",
    },
    NamedEntry {
        id: "elytraMovementCheck",
        name: "elytraMovementCheck",
        name_en: "Elytra Movement Check",
    },
    NamedEntry {
        id: "tntExplosionDropDecay",
        name: "tntExplosionDropDecay",
        name_en: "TNT Explosion Drop Decay",
    },
    NamedEntry {
        id: "mobExplosionDropDecay",
        name: "mobExplosionDropDecay",
        name_en: "Mob Explosion Drop Decay",
    },
    NamedEntry {
        id: "blockExplosionDropDecay",
        name: "blockExplosionDropDecay",
        name_en: "Block Explosion Drop Decay",
    },
    NamedEntry {
        id: "waterSourceConversion",
        name: "waterSourceConversion",
        name_en: "Water Source Conversion",
    },
    NamedEntry {
        id: "lavaSourceConversion",
        name: "lavaSourceConversion",
        name_en: "Lava Source Conversion",
    },
    NamedEntry {
        id: "randomTickSpeed",
        name: "randomTickSpeed",
        name_en: "Random Tick Speed",
    },
    NamedEntry {
        id: "spawnRadius",
        name: "spawnRadius",
        name_en: "Spawn Radius",
    },
    NamedEntry {
        id: "maxEntityCramming",
        name: "maxEntityCramming",
        name_en: "Max Entity Cramming",
    },
    NamedEntry {
        id: "playersSleepingPercentage",
        name: "playersSleepingPercentage",
        name_en: "Players Sleeping Percentage",
    },
    NamedEntry {
        id: "maxCommandChainLength",
        name: "maxCommandChainLength",
        name_en: "Max Command Chain Length",
    },
    NamedEntry {
        id: "maxCommandForkCount",
        name: "maxCommandForkCount",
        name_en: "Max Command Fork Count",
    },
    NamedEntry {
        id: "commandModificationBlockLimit",
        name: "commandModificationBlockLimit",
        name_en: "Command Modification Block Limit",
    },
    NamedEntry {
        id: "snowAccumulationHeight",
        name: "snowAccumulationHeight",
        name_en: "Snow Accumulation Height",
    },
];
