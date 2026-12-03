//! 药水基础类型与效果数据表（中文名为游戏内名称，不走 UI 文案）。

pub struct PotionBase {
    pub id: &'static str,
    pub name: &'static str,
    pub name_en: &'static str,
    pub since: f32,
}

pub struct PotionEffect {
    pub id: &'static str,
    pub num_id: u32,
    pub since: f32,
}

pub const BASES: &[PotionBase] = &[
    PotionBase {
        id: "swiftness",
        name: "迅捷",
        name_en: "Swiftness",
        since: 7.0,
    },
    PotionBase {
        id: "slowness",
        name: "缓慢",
        name_en: "Slowness",
        since: 7.0,
    },
    PotionBase {
        id: "strength",
        name: "力量",
        name_en: "Strength",
        since: 7.0,
    },
    PotionBase {
        id: "healing",
        name: "治疗",
        name_en: "Healing",
        since: 7.0,
    },
    PotionBase {
        id: "harming",
        name: "伤害",
        name_en: "Harming",
        since: 7.0,
    },
    PotionBase {
        id: "poison",
        name: "剧毒",
        name_en: "Poison",
        since: 7.0,
    },
    PotionBase {
        id: "regeneration",
        name: "再生",
        name_en: "Regeneration",
        since: 7.0,
    },
    PotionBase {
        id: "weakness",
        name: "虚弱",
        name_en: "Weakness",
        since: 7.0,
    },
    PotionBase {
        id: "leaping",
        name: "跳跃",
        name_en: "Leaping",
        since: 7.0,
    },
    PotionBase {
        id: "fire_resistance",
        name: "火焰抗性",
        name_en: "Fire Resistance",
        since: 7.0,
    },
    PotionBase {
        id: "water_breathing",
        name: "水下呼吸",
        name_en: "Water Breathing",
        since: 7.0,
    },
    PotionBase {
        id: "invisibility",
        name: "隐身",
        name_en: "Invisibility",
        since: 7.0,
    },
    PotionBase {
        id: "night_vision",
        name: "夜视",
        name_en: "Night Vision",
        since: 7.0,
    },
    PotionBase {
        id: "turtle_master",
        name: "神龟",
        name_en: "Turtle Master",
        since: 13.0,
    },
    PotionBase {
        id: "slow_falling",
        name: "缓降",
        name_en: "Slow Falling",
        since: 13.0,
    },
    PotionBase {
        id: "luck",
        name: "幸运",
        name_en: "Luck",
        since: 9.0,
    },
    PotionBase {
        id: "wind_charged",
        name: "风击",
        name_en: "Wind Charged",
        since: 21.0,
    },
    PotionBase {
        id: "weaving",
        name: "盘丝",
        name_en: "Weaving",
        since: 21.0,
    },
    PotionBase {
        id: "oozing",
        name: "渗浆",
        name_en: "Oozing",
        since: 21.0,
    },
    PotionBase {
        id: "infestation",
        name: "寄生",
        name_en: "Infestation",
        since: 21.0,
    },
];

pub const EFFECTS: &[PotionEffect] = &[
    PotionEffect {
        id: "speed",
        num_id: 0,
        since: 7.0,
    },
    PotionEffect {
        id: "slowness",
        num_id: 1,
        since: 7.0,
    },
    PotionEffect {
        id: "haste",
        num_id: 2,
        since: 7.0,
    },
    PotionEffect {
        id: "mining_fatigue",
        num_id: 3,
        since: 7.0,
    },
    PotionEffect {
        id: "strength",
        num_id: 4,
        since: 7.0,
    },
    PotionEffect {
        id: "instant_health",
        num_id: 5,
        since: 7.0,
    },
    PotionEffect {
        id: "instant_damage",
        num_id: 6,
        since: 7.0,
    },
    PotionEffect {
        id: "jump_boost",
        num_id: 7,
        since: 7.0,
    },
    PotionEffect {
        id: "nausea",
        num_id: 8,
        since: 7.0,
    },
    PotionEffect {
        id: "regeneration",
        num_id: 9,
        since: 7.0,
    },
    PotionEffect {
        id: "resistance",
        num_id: 10,
        since: 7.0,
    },
    PotionEffect {
        id: "fire_resistance",
        num_id: 11,
        since: 7.0,
    },
    PotionEffect {
        id: "water_breathing",
        num_id: 12,
        since: 7.0,
    },
    PotionEffect {
        id: "invisibility",
        num_id: 13,
        since: 7.0,
    },
    PotionEffect {
        id: "blindness",
        num_id: 14,
        since: 7.0,
    },
    PotionEffect {
        id: "night_vision",
        num_id: 15,
        since: 7.0,
    },
    PotionEffect {
        id: "hunger",
        num_id: 16,
        since: 7.0,
    },
    PotionEffect {
        id: "weakness",
        num_id: 17,
        since: 7.0,
    },
    PotionEffect {
        id: "poison",
        num_id: 18,
        since: 7.0,
    },
    PotionEffect {
        id: "wither",
        num_id: 19,
        since: 7.0,
    },
    PotionEffect {
        id: "health_boost",
        num_id: 20,
        since: 7.0,
    },
    PotionEffect {
        id: "absorption",
        num_id: 21,
        since: 7.0,
    },
    PotionEffect {
        id: "saturation",
        num_id: 22,
        since: 7.0,
    },
    PotionEffect {
        id: "glowing",
        num_id: 23,
        since: 9.0,
    },
    PotionEffect {
        id: "levitation",
        num_id: 24,
        since: 9.0,
    },
    PotionEffect {
        id: "luck",
        num_id: 25,
        since: 9.0,
    },
    PotionEffect {
        id: "unluck",
        num_id: 26,
        since: 9.0,
    },
    PotionEffect {
        id: "slow_falling",
        num_id: 27,
        since: 13.0,
    },
    PotionEffect {
        id: "conduit_power",
        num_id: 28,
        since: 13.0,
    },
    PotionEffect {
        id: "dolphins_grace",
        num_id: 29,
        since: 13.0,
    },
    PotionEffect {
        id: "bad_omen",
        num_id: 30,
        since: 14.0,
    },
    PotionEffect {
        id: "hero_of_the_village",
        num_id: 31,
        since: 14.0,
    },
    PotionEffect {
        id: "darkness",
        num_id: 32,
        since: 19.0,
    },
    PotionEffect {
        id: "trial_omen",
        num_id: 33,
        since: 21.0,
    },
    PotionEffect {
        id: "raid_omen",
        num_id: 34,
        since: 21.0,
    },
    PotionEffect {
        id: "wind_charged",
        num_id: 35,
        since: 21.0,
    },
    PotionEffect {
        id: "weaving",
        num_id: 36,
        since: 21.0,
    },
    PotionEffect {
        id: "oozing",
        num_id: 37,
        since: 21.0,
    },
    PotionEffect {
        id: "infested",
        num_id: 38,
        since: 21.0,
    },
];
