//! `/gamerule` 规则的中英文显示名（ID 仍用于生成命令）。
//! 选项展示形如 `死亡保留物品（keepInventory）`，与 Tauri 版一致。

const LABELS: &[(&str, &str, &str)] = &[
    ("keepInventory", "死亡保留物品", "Keep Inventory"),
    ("mobGriefing", "生物破坏方块", "Mob Griefing"),
    ("doMobSpawning", "自然生成生物", "Do Mob Spawning"),
    ("doMobLoot", "生物掉落物", "Do Mob Loot"),
    ("doTileDrops", "方块掉落物", "Do Tile Drops"),
    ("doEntityDrops", "实体掉落物", "Do Entity Drops"),
    ("doDaylightCycle", "昼夜循环", "Do Daylight Cycle"),
    ("doWeatherCycle", "天气循环", "Do Weather Cycle"),
    ("doFireTick", "火焰蔓延", "Do Fire Tick"),
    ("doInsomnia", "幻翼生成", "Do Insomnia"),
    ("doImmediateRespawn", "立即重生", "Do Immediate Respawn"),
    ("doPatrolSpawning", "巡逻队生成", "Do Patrol Spawning"),
    ("doTraderSpawning", "流浪商人生成", "Do Trader Spawning"),
    ("doWardenSpawning", "监守者生成", "Do Warden Spawning"),
    ("doVinesSpread", "藤蔓蔓延", "Do Vines Spread"),
    ("doLimitedCrafting", "仅限配方书合成", "Do Limited Crafting"),
    ("naturalRegeneration", "自然回血", "Natural Regeneration"),
    ("fallDamage", "摔落伤害", "Fall Damage"),
    ("fireDamage", "火焰伤害", "Fire Damage"),
    ("drowningDamage", "溺水伤害", "Drowning Damage"),
    ("freezingDamage", "冰冻伤害", "Freezing Damage"),
    (
        "ignoreSleepingPlayers",
        "跳过睡眠需求",
        "Ignore Sleeping Players",
    ),
    ("showDeathMessages", "死亡消息", "Show Death Messages"),
    ("announceAdvancements", "进度播报", "Announce Advancements"),
    ("sendCommandFeedback", "命令反馈", "Send Command Feedback"),
    ("commandBlockOutput", "命令方块输出", "Command Block Output"),
    ("logAdminCommands", "记录管理员命令", "Log Admin Commands"),
    ("reducedDebugInfo", "简化调试信息", "Reduced Debug Info"),
    (
        "spectatorsGenerateChunks",
        "旁观者加载区块",
        "Spectators Generate Chunks",
    ),
    (
        "disableElytraMovementCheck",
        "禁用鞘翅检查",
        "Disable Elytra Movement Check",
    ),
    ("disableRaids", "禁用袭击", "Disable Raids"),
    (
        "forgiveDeadPlayers",
        "死亡后原谅玩家",
        "Forgive Dead Players",
    ),
    ("universalAnger", "通用愤怒", "Universal Anger"),
    ("globalSoundEvents", "全局音效", "Global Sound Events"),
    (
        "projectilesCanBreakBlocks",
        "弹射物破坏方块",
        "Projectiles Can Break Blocks",
    ),
    (
        "elytraMovementCheck",
        "鞘翅移动检查",
        "Elytra Movement Check",
    ),
    (
        "tntExplosionDropDecay",
        "TNT 爆炸掉落衰减",
        "TNT Explosion Drop Decay",
    ),
    (
        "mobExplosionDropDecay",
        "生物爆炸掉落衰减",
        "Mob Explosion Drop Decay",
    ),
    (
        "blockExplosionDropDecay",
        "方块爆炸掉落衰减",
        "Block Explosion Drop Decay",
    ),
    (
        "waterSourceConversion",
        "水方块转化",
        "Water Source Conversion",
    ),
    (
        "lavaSourceConversion",
        "岩浆方块转化",
        "Lava Source Conversion",
    ),
    ("randomTickSpeed", "随机刻速度", "Random Tick Speed"),
    ("spawnRadius", "出生点半径", "Spawn Radius"),
    ("maxEntityCramming", "实体挤压上限", "Max Entity Cramming"),
    (
        "playersSleepingPercentage",
        "跳过夜晚所需玩家百分比",
        "Players Sleeping Percentage",
    ),
    (
        "maxCommandChainLength",
        "命令链长度上限",
        "Max Command Chain Length",
    ),
    (
        "maxCommandForkCount",
        "命令分叉上限",
        "Max Command Fork Count",
    ),
    (
        "commandModificationBlockLimit",
        "命令方块修改上限",
        "Command Modification Block Limit",
    ),
    (
        "snowAccumulationHeight",
        "积雪高度",
        "Snow Accumulation Height",
    ),
];

pub fn label(id: &str) -> Option<(&'static str, &'static str)> {
    LABELS
        .iter()
        .find(|(rule, _, _)| *rule == id)
        .map(|(_, zh, en)| (*zh, *en))
}
