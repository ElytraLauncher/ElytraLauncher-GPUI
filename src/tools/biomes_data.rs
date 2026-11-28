//! 群系/结构显示名：原版中文优先，未知 ID 回退英文可读形式。

const BIOME_ZH: &[(&str, &str)] = &[
    ("ocean", "海洋"),
    ("deep_ocean", "深海"),
    ("warm_ocean", "暖水海洋"),
    ("lukewarm_ocean", "温水海洋"),
    ("cold_ocean", "冷水海洋"),
    ("frozen_ocean", "冻洋"),
    ("deep_warm_ocean", "深暖水海洋"),
    ("deep_lukewarm_ocean", "深温水海洋"),
    ("deep_cold_ocean", "深冷水海洋"),
    ("deep_frozen_ocean", "深冻洋"),
    ("river", "河流"),
    ("frozen_river", "冻河"),
    ("plains", "平原"),
    ("sunflower_plains", "向日葵平原"),
    ("snowy_plains", "雪原"),
    ("snowy_taiga", "积雪的针叶林"),
    ("snowy_beach", "积雪的沙滩"),
    ("snowy_slopes", "雪坡"),
    ("taiga", "针叶林"),
    ("old_growth_pine_taiga", "原始松木针叶林"),
    ("old_growth_spruce_taiga", "原始云杉针叶林"),
    ("giant_tree_taiga", "巨型针叶林"),
    ("forest", "森林"),
    ("flower_forest", "繁花森林"),
    ("birch_forest", "白桦林"),
    ("old_growth_birch_forest", "原始桦木森林"),
    ("dark_forest", "黑森林"),
    ("swamp", "沼泽"),
    ("mangrove_swamp", "红树林沼泽"),
    ("jungle", "丛林"),
    ("bamboo_jungle", "竹林"),
    ("sparse_jungle", "稀疏丛林"),
    ("beach", "沙滩"),
    ("stone_shore", "石岸"),
    ("desert", "沙漠"),
    ("savanna", "热带草原"),
    ("savanna_plateau", "热带高原"),
    ("windswept_savanna", "风袭热带草原"),
    ("windswept_hills", "风袭丘陵"),
    ("windswept_forest", "风袭森林"),
    ("windswept_gravelly_hills", "风袭砂砾丘陵"),
    ("badlands", "恶地"),
    ("wooded_badlands", "繁茂的恶地"),
    ("eroded_badlands", "被风蚀的恶地"),
    ("mushroom_fields", "蘑菇岛"),
    ("meadow", "草甸"),
    ("grove", "雪林"),
    ("stony_peaks", "裸岩山峰"),
    ("frozen_peaks", "冰封山峰"),
    ("jagged_peaks", "尖峭山峰"),
    ("ice_spikes", "冰刺之地"),
    ("cherry_grove", "樱花树林"),
    ("dappled_forest", "斑驳森林"),
    ("sulfur_caves", "硫磺洞窟"),
    ("dripstone_caves", "溶洞"),
    ("lush_caves", "繁茂洞穴"),
    ("deep_dark", "深暗之域"),
    ("the_void", "虚空"),
    ("nether_wastes", "下界荒地"),
    ("soul_sand_valley", "灵魂沙峡谷"),
    ("crimson_forest", "绯红森林"),
    ("warped_forest", "诡异森林"),
    ("basalt_deltas", "玄武岩三角洲"),
    ("the_end", "末地"),
    ("end_barrens", "末地荒原"),
    ("end_highlands", "末地高地"),
    ("end_midlands", "末地内陆"),
    ("small_end_islands", "末地小型岛屿"),
];

/// 群系名显示：中文优先，未知（Mod/新群系）回退英文。
pub(crate) fn biome_label(raw: &str) -> String {
    let id = raw.strip_prefix("minecraft:").unwrap_or(raw);
    BIOME_ZH
        .iter()
        .find(|(key, _)| *key == id)
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_else(|| id.split('_').collect::<Vec<_>>().join(" "))
}

/// 种子地图结构标记色（对齐旧前端 seedmapColors.ts）。
pub(crate) fn structure_color(kind: &str) -> u32 {
    match kind {
        "village" => 0xF2C14EFF,
        "desert_pyramid" => 0xE0B15AFF,
        "jungle_temple" => 0x5FBF77FF,
        "swamp_hut" => 0x7A9E5AFF,
        "igloo" => 0xBFE6FFFF,
        "ocean_ruin" => 0x7BC8D9FF,
        "shipwreck" => 0xB08B62FF,
        "monument" => 0x59B6A5FF,
        "mansion" => 0xB28BD6FF,
        "outpost" => 0xDB7B6BFF,
        "ruined_portal" => 0xC084FCFF,
        "ancient_city" => 0x6D7CFFFF,
        "treasure" => 0xF59E0BFF,
        "trail_ruins" => 0xD4A373FF,
        "trial_chambers" => 0xE879F9FF,
        "abandoned_camp" => 0xF97316FF,
        _ => 0xE5E7EBFF,
    }
}

#[cfg(test)]
mod tests {
    use super::biome_label;

    #[test]
    fn strips_namespace_and_falls_back_readably() {
        assert_eq!(biome_label("minecraft:cherry_grove"), "樱花树林");
        assert_eq!(biome_label("mythic:golden_glade"), "mythic:golden glade");
    }
}
