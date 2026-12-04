#![allow(dead_code)]
//! 生物 NBT 生成数据表（由 Tauri 版 nbt.ts / commands.ts 转换，勿手改）。

pub struct NamedEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub name_en: &'static str,
}

pub const VILLAGER_PROFESSIONS: &[NamedEntry] = &[
    NamedEntry {
        id: "none",
        name: "无职业（失业）",
        name_en: "Unemployed",
    },
    NamedEntry {
        id: "armorer",
        name: "盔甲匠",
        name_en: "Armorer",
    },
    NamedEntry {
        id: "butcher",
        name: "屠夫",
        name_en: "Butcher",
    },
    NamedEntry {
        id: "cartographer",
        name: "制图师",
        name_en: "Cartographer",
    },
    NamedEntry {
        id: "cleric",
        name: "牧师",
        name_en: "Cleric",
    },
    NamedEntry {
        id: "farmer",
        name: "农民",
        name_en: "Farmer",
    },
    NamedEntry {
        id: "fisherman",
        name: "渔夫",
        name_en: "Fisherman",
    },
    NamedEntry {
        id: "fletcher",
        name: "制箭师",
        name_en: "Fletcher",
    },
    NamedEntry {
        id: "leatherworker",
        name: "皮匠",
        name_en: "Leatherworker",
    },
    NamedEntry {
        id: "librarian",
        name: "图书管理员",
        name_en: "Librarian",
    },
    NamedEntry {
        id: "mason",
        name: "石匠",
        name_en: "Mason",
    },
    NamedEntry {
        id: "shepherd",
        name: "牧羊人",
        name_en: "Shepherd",
    },
    NamedEntry {
        id: "toolsmith",
        name: "工具匠",
        name_en: "Toolsmith",
    },
    NamedEntry {
        id: "weaponsmith",
        name: "武器匠",
        name_en: "Weaponsmith",
    },
    NamedEntry {
        id: "nitwit",
        name: "傻子（不就业）",
        name_en: "Nitwit",
    },
];

pub const VILLAGER_TYPES: &[NamedEntry] = &[
    NamedEntry {
        id: "plains",
        name: "平原",
        name_en: "Plains",
    },
    NamedEntry {
        id: "desert",
        name: "沙漠",
        name_en: "Desert",
    },
    NamedEntry {
        id: "savanna",
        name: "热带草原",
        name_en: "Savanna",
    },
    NamedEntry {
        id: "taiga",
        name: "针叶林",
        name_en: "Taiga",
    },
    NamedEntry {
        id: "snowy",
        name: "雪原",
        name_en: "Snowy",
    },
    NamedEntry {
        id: "jungle",
        name: "丛林",
        name_en: "Jungle",
    },
    NamedEntry {
        id: "swamp",
        name: "沼泽",
        name_en: "Swamp",
    },
];

pub const SUMMON_ENTITIES: &[NamedEntry] = &[
    NamedEntry {
        id: "zombie",
        name: "僵尸",
        name_en: "Zombie",
    },
    NamedEntry {
        id: "skeleton",
        name: "骷髅",
        name_en: "Skeleton",
    },
    NamedEntry {
        id: "creeper",
        name: "苦力怕",
        name_en: "Creeper",
    },
    NamedEntry {
        id: "spider",
        name: "蜘蛛",
        name_en: "Spider",
    },
    NamedEntry {
        id: "cave_spider",
        name: "洞穴蜘蛛",
        name_en: "Cave Spider",
    },
    NamedEntry {
        id: "enderman",
        name: "末影人",
        name_en: "Enderman",
    },
    NamedEntry {
        id: "witch",
        name: "女巫",
        name_en: "Witch",
    },
    NamedEntry {
        id: "slime",
        name: "史莱姆",
        name_en: "Slime",
    },
    NamedEntry {
        id: "magma_cube",
        name: "岩浆怪",
        name_en: "Magma Cube",
    },
    NamedEntry {
        id: "blaze",
        name: "烈焰人",
        name_en: "Blaze",
    },
    NamedEntry {
        id: "ghast",
        name: "恶魂",
        name_en: "Ghast",
    },
    NamedEntry {
        id: "wither_skeleton",
        name: "凋灵骷髅",
        name_en: "Wither Skeleton",
    },
    NamedEntry {
        id: "guardian",
        name: "守卫者",
        name_en: "Guardian",
    },
    NamedEntry {
        id: "elder_guardian",
        name: "远古守卫者",
        name_en: "Elder Guardian",
    },
    NamedEntry {
        id: "drowned",
        name: "溺尸",
        name_en: "Drowned",
    },
    NamedEntry {
        id: "phantom",
        name: "幻翼",
        name_en: "Phantom",
    },
    NamedEntry {
        id: "shulker",
        name: "潜影贝",
        name_en: "Shulker",
    },
    NamedEntry {
        id: "vex",
        name: "恼鬼",
        name_en: "Vex",
    },
    NamedEntry {
        id: "vindicator",
        name: "卫道士",
        name_en: "Vindicator",
    },
    NamedEntry {
        id: "evoker",
        name: "唤魔者",
        name_en: "Evoker",
    },
    NamedEntry {
        id: "pillager",
        name: "掠夺者",
        name_en: "Pillager",
    },
    NamedEntry {
        id: "ravager",
        name: "劫掠兽",
        name_en: "Ravager",
    },
    NamedEntry {
        id: "piglin",
        name: "猪灵",
        name_en: "Piglin",
    },
    NamedEntry {
        id: "piglin_brute",
        name: "猪灵蛮兵",
        name_en: "Piglin Brute",
    },
    NamedEntry {
        id: "hoglin",
        name: "疣猪兽",
        name_en: "Hoglin",
    },
    NamedEntry {
        id: "zoglin",
        name: "僵尸疣猪兽",
        name_en: "Zoglin",
    },
    NamedEntry {
        id: "warden",
        name: "监守者",
        name_en: "Warden",
    },
    NamedEntry {
        id: "breeze",
        name: "旋风人",
        name_en: "Breeze",
    },
    NamedEntry {
        id: "allay",
        name: "悦灵",
        name_en: "Allay",
    },
    NamedEntry {
        id: "villager",
        name: "村民",
        name_en: "Villager",
    },
    NamedEntry {
        id: "wandering_trader",
        name: "流浪商人",
        name_en: "Wandering Trader",
    },
    NamedEntry {
        id: "iron_golem",
        name: "铁傀儡",
        name_en: "Iron Golem",
    },
    NamedEntry {
        id: "snow_golem",
        name: "雪傀儡",
        name_en: "Snow Golem",
    },
    NamedEntry {
        id: "armor_stand",
        name: "盔甲架",
        name_en: "Armor Stand",
    },
    NamedEntry {
        id: "cow",
        name: "牛",
        name_en: "Cow",
    },
    NamedEntry {
        id: "pig",
        name: "猪",
        name_en: "Pig",
    },
    NamedEntry {
        id: "sheep",
        name: "绵羊",
        name_en: "Sheep",
    },
    NamedEntry {
        id: "chicken",
        name: "鸡",
        name_en: "Chicken",
    },
    NamedEntry {
        id: "rabbit",
        name: "兔子",
        name_en: "Rabbit",
    },
    NamedEntry {
        id: "horse",
        name: "马",
        name_en: "Horse",
    },
    NamedEntry {
        id: "donkey",
        name: "驴",
        name_en: "Donkey",
    },
    NamedEntry {
        id: "llama",
        name: "羊驼",
        name_en: "Llama",
    },
    NamedEntry {
        id: "cat",
        name: "猫",
        name_en: "Cat",
    },
    NamedEntry {
        id: "wolf",
        name: "狼",
        name_en: "Wolf",
    },
    NamedEntry {
        id: "fox",
        name: "狐狸",
        name_en: "Fox",
    },
    NamedEntry {
        id: "bee",
        name: "蜜蜂",
        name_en: "Bee",
    },
    NamedEntry {
        id: "panda",
        name: "熊猫",
        name_en: "Panda",
    },
    NamedEntry {
        id: "polar_bear",
        name: "北极熊",
        name_en: "Polar Bear",
    },
    NamedEntry {
        id: "turtle",
        name: "海龟",
        name_en: "Turtle",
    },
    NamedEntry {
        id: "dolphin",
        name: "海豚",
        name_en: "Dolphin",
    },
    NamedEntry {
        id: "axolotl",
        name: "美西螈",
        name_en: "Axolotl",
    },
    NamedEntry {
        id: "frog",
        name: "青蛙",
        name_en: "Frog",
    },
    NamedEntry {
        id: "goat",
        name: "山羊",
        name_en: "Goat",
    },
    NamedEntry {
        id: "camel",
        name: "骆驼",
        name_en: "Camel",
    },
    NamedEntry {
        id: "sniffer",
        name: "嗅探兽",
        name_en: "Sniffer",
    },
    NamedEntry {
        id: "armadillo",
        name: "犰狳",
        name_en: "Armadillo",
    },
    NamedEntry {
        id: "item",
        name: "掉落物（物品展示用）",
        name_en: "Item (display)",
    },
];
