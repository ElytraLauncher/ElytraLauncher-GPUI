//! 社区资源内容分类表（value = CurseForge 分类 ID / Modrinth 分类 slug）。

pub(crate) struct TagOption {
    pub(crate) value: &'static str,
    pub(crate) label_key: &'static str,
}

pub(crate) const MOD_TAGS: &[TagOption] = &[
    TagOption {
        value: "412/technology",
        label_key: "download.tags.technology",
    },
    TagOption {
        value: "419/magic",
        label_key: "download.tags.magic",
    },
    TagOption {
        value: "422/adventure",
        label_key: "download.tags.adventure",
    },
    TagOption {
        value: "424/decoration",
        label_key: "download.tags.decoration",
    },
    TagOption {
        value: "420/storage",
        label_key: "download.tags.storage",
    },
    TagOption {
        value: "5191/utility",
        label_key: "download.tags.utility",
    },
    TagOption {
        value: "6814/optimization",
        label_key: "download.tags.optimization",
    },
    TagOption {
        value: "406/worldgen",
        label_key: "download.tags.worldgen",
    },
    TagOption {
        value: "407/",
        label_key: "download.tags.biomes",
    },
    TagOption {
        value: "410/",
        label_key: "download.tags.dimensions",
    },
    TagOption {
        value: "408/",
        label_key: "download.tags.ores",
    },
    TagOption {
        value: "409/",
        label_key: "download.tags.structures",
    },
    TagOption {
        value: "415/",
        label_key: "download.tags.pipes",
    },
    TagOption {
        value: "4843/",
        label_key: "download.tags.automation",
    },
    TagOption {
        value: "417/",
        label_key: "download.tags.energy",
    },
    TagOption {
        value: "4558/",
        label_key: "download.tags.redstone",
    },
    TagOption {
        value: "436/food",
        label_key: "download.tags.food",
    },
    TagOption {
        value: "416/",
        label_key: "download.tags.farming",
    },
    TagOption {
        value: "/game-mechanics",
        label_key: "download.tags.gameMechanics",
    },
    TagOption {
        value: "414/transportation",
        label_key: "download.tags.transportation",
    },
    TagOption {
        value: "411/mobs",
        label_key: "download.tags.mobs",
    },
    TagOption {
        value: "434/equipment",
        label_key: "download.tags.equipment",
    },
    TagOption {
        value: "9026/",
        label_key: "download.tags.creative",
    },
    TagOption {
        value: "423/",
        label_key: "download.tags.info",
    },
    TagOption {
        value: "435/social",
        label_key: "download.tags.server",
    },
    TagOption {
        value: "421/library",
        label_key: "download.tags.library",
    },
];

pub(crate) const MODPACK_TAGS: &[TagOption] = &[
    TagOption {
        value: "4472/technology",
        label_key: "download.tags.technology",
    },
    TagOption {
        value: "4473/magic",
        label_key: "download.tags.magic",
    },
    TagOption {
        value: "4475/adventure",
        label_key: "download.tags.adventure",
    },
    TagOption {
        value: "4484/multiplayer",
        label_key: "download.tags.multiplayer",
    },
    TagOption {
        value: "/optimization",
        label_key: "download.tags.optimization",
    },
    TagOption {
        value: "4479/challenging",
        label_key: "download.tags.hardcore",
    },
    TagOption {
        value: "4483/combat",
        label_key: "download.tags.combat",
    },
    TagOption {
        value: "4478/quests",
        label_key: "download.tags.quests",
    },
    TagOption {
        value: "/kitchen-sink",
        label_key: "download.tags.kitchenSink",
    },
    TagOption {
        value: "4476/",
        label_key: "download.tags.exploration",
    },
    TagOption {
        value: "4477/",
        label_key: "download.tags.minigame",
    },
    TagOption {
        value: "4474/",
        label_key: "download.tags.scifi",
    },
    TagOption {
        value: "4736/",
        label_key: "download.tags.skyblock",
    },
    TagOption {
        value: "5128/",
        label_key: "download.tags.vanillaPlus",
    },
    TagOption {
        value: "4487/",
        label_key: "download.tags.ftb",
    },
    TagOption {
        value: "4480/",
        label_key: "download.tags.mapBased",
    },
    TagOption {
        value: "4481/lightweight",
        label_key: "download.tags.lightweight",
    },
    TagOption {
        value: "4482/",
        label_key: "download.tags.large",
    },
    TagOption {
        value: "7418/",
        label_key: "download.tags.horror",
    },
    TagOption {
        value: "9243/",
        label_key: "download.tags.expert",
    },
    TagOption {
        value: "10683/",
        label_key: "download.tags.rlcraft",
    },
];

pub(crate) const RESOURCEPACK_TAGS: &[TagOption] = &[
    TagOption {
        value: "403/vanilla-like",
        label_key: "download.tags.vanillaLike",
    },
    TagOption {
        value: "400/realistic",
        label_key: "download.tags.realistic",
    },
    TagOption {
        value: "401/",
        label_key: "download.tags.modern",
    },
    TagOption {
        value: "402/",
        label_key: "download.tags.medieval",
    },
    TagOption {
        value: "399/",
        label_key: "download.tags.steampunk",
    },
    TagOption {
        value: "/themed",
        label_key: "download.tags.themed",
    },
    TagOption {
        value: "/simplistic",
        label_key: "download.tags.simplistic",
    },
    TagOption {
        value: "/decoration",
        label_key: "download.tags.decoration",
    },
    TagOption {
        value: "/combat",
        label_key: "download.tags.combat",
    },
    TagOption {
        value: "/utility",
        label_key: "download.tags.utility",
    },
    TagOption {
        value: "/tweaks",
        label_key: "download.tags.tweaks",
    },
    TagOption {
        value: "/cursed",
        label_key: "download.tags.cursed",
    },
    TagOption {
        value: "/entities",
        label_key: "download.tags.entities",
    },
    TagOption {
        value: "/audio",
        label_key: "download.tags.audio",
    },
    TagOption {
        value: "5244/fonts",
        label_key: "download.tags.fonts",
    },
    TagOption {
        value: "/models",
        label_key: "download.tags.models",
    },
    TagOption {
        value: "/locale",
        label_key: "download.tags.locale",
    },
    TagOption {
        value: "/gui",
        label_key: "download.tags.gui",
    },
    TagOption {
        value: "/core-shaders",
        label_key: "download.tags.coreShaders",
    },
    TagOption {
        value: "404/",
        label_key: "download.tags.animated",
    },
    TagOption {
        value: "4465/modded",
        label_key: "download.tags.modded",
    },
    TagOption {
        value: "/8x-",
        label_key: "download.tags.res8x",
    },
    TagOption {
        value: "393/16x",
        label_key: "download.tags.res16x",
    },
    TagOption {
        value: "394/32x",
        label_key: "download.tags.res32x",
    },
    TagOption {
        value: "/48x",
        label_key: "download.tags.res48x",
    },
    TagOption {
        value: "395/64x",
        label_key: "download.tags.res64x",
    },
    TagOption {
        value: "396/128x",
        label_key: "download.tags.res128x",
    },
    TagOption {
        value: "397/256x",
        label_key: "download.tags.res256x",
    },
    TagOption {
        value: "398/512x+",
        label_key: "download.tags.res512x",
    },
];

pub(crate) const SHADER_TAGS: &[TagOption] = &[
    TagOption {
        value: "6555/vanilla-like",
        label_key: "download.tags.vanillaLike",
    },
    TagOption {
        value: "6554/fantasy",
        label_key: "download.tags.fantasy",
    },
    TagOption {
        value: "6553/realistic",
        label_key: "download.tags.realistic",
    },
    TagOption {
        value: "/semi-realistic",
        label_key: "download.tags.semiRealistic",
    },
    TagOption {
        value: "/cartoon",
        label_key: "download.tags.cartoon",
    },
    TagOption {
        value: "/colored-lighting",
        label_key: "download.tags.coloredLighting",
    },
    TagOption {
        value: "/path-tracing",
        label_key: "download.tags.pathTracing",
    },
    TagOption {
        value: "/pbr",
        label_key: "download.tags.pbr",
    },
    TagOption {
        value: "/reflections",
        label_key: "download.tags.reflections",
    },
    TagOption {
        value: "/potato",
        label_key: "download.tags.potato",
    },
    TagOption {
        value: "/low",
        label_key: "download.tags.low",
    },
    TagOption {
        value: "/medium",
        label_key: "download.tags.medium",
    },
    TagOption {
        value: "/high",
        label_key: "download.tags.high",
    },
    TagOption {
        value: "/vanilla",
        label_key: "download.tags.vanillaShader",
    },
    TagOption {
        value: "/iris",
        label_key: "download.tags.iris",
    },
    TagOption {
        value: "/optifine",
        label_key: "download.tags.optifine",
    },
];

pub(crate) const DATAPACK_TAGS: &[TagOption] = &[
    TagOption {
        value: "/worldgen",
        label_key: "download.tags.worldgen",
    },
    TagOption {
        value: "6951/technology",
        label_key: "download.tags.technology",
    },
    TagOption {
        value: "/game-mechanics",
        label_key: "download.tags.gameMechanics",
    },
    TagOption {
        value: "/transportation",
        label_key: "download.tags.transportation",
    },
    TagOption {
        value: "/storage",
        label_key: "download.tags.storage",
    },
    TagOption {
        value: "6952/magic",
        label_key: "download.tags.magic",
    },
    TagOption {
        value: "6948/adventure",
        label_key: "download.tags.adventure",
    },
    TagOption {
        value: "6949/",
        label_key: "download.tags.fantasy",
    },
    TagOption {
        value: "/decoration",
        label_key: "download.tags.decoration",
    },
    TagOption {
        value: "/mobs",
        label_key: "download.tags.mobs",
    },
    TagOption {
        value: "6953/utility",
        label_key: "download.tags.utility",
    },
    TagOption {
        value: "/equipment",
        label_key: "download.tags.equipment",
    },
    TagOption {
        value: "/optimization",
        label_key: "download.tags.optimization",
    },
    TagOption {
        value: "/social",
        label_key: "download.tags.server",
    },
    TagOption {
        value: "6950/library",
        label_key: "download.tags.library",
    },
    TagOption {
        value: "6946/",
        label_key: "download.tags.modRelated",
    },
];

pub(crate) const WORLD_TAGS: &[TagOption] = &[
    TagOption {
        value: "253/",
        label_key: "download.tags.survival",
    },
    TagOption {
        value: "249/",
        label_key: "download.tags.creation",
    },
    TagOption {
        value: "250/",
        label_key: "download.tags.gameMap",
    },
    TagOption {
        value: "251/",
        label_key: "download.tags.parkour",
    },
    TagOption {
        value: "4464/",
        label_key: "download.tags.moddedWorld",
    },
    TagOption {
        value: "252/",
        label_key: "download.tags.puzzle",
    },
    TagOption {
        value: "248/",
        label_key: "download.tags.adventure",
    },
];
