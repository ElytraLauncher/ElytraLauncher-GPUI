//! 烟花形状数据表（中文名为游戏内名称，不走 UI 文案）。

pub struct FireworkShape {
    pub id: &'static str,
    pub name: &'static str,
    pub name_en: &'static str,
    pub num_id: u32,
}

pub const SHAPES: &[FireworkShape] = &[
    FireworkShape {
        id: "small_ball",
        name: "小型球体",
        name_en: "Small Ball",
        num_id: 0,
    },
    FireworkShape {
        id: "large_ball",
        name: "大型球体",
        name_en: "Large Ball",
        num_id: 1,
    },
    FireworkShape {
        id: "star",
        name: "星形",
        name_en: "Star",
        num_id: 2,
    },
    FireworkShape {
        id: "creeper",
        name: "苦力怕形",
        name_en: "Creeper",
        num_id: 3,
    },
    FireworkShape {
        id: "burst",
        name: "爆裂",
        name_en: "Burst",
        num_id: 4,
    },
];
