//! 世界预览：存档文件夹发现、维度/最大 Y 切换与 region 瓦片加载。

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use crate::ui::ds::input::InputState;
use crate::ui::ds::slider::{SliderEvent, SliderState, SliderValue};
use elytra_map::folder::{MapFolderEntry, discover_worlds};
use elytra_map::region_io::{
    MapRegionInfo, dimension_dir, list_region_files, region_file_for, surface_info,
};
use elytra_map::search::{MapBiomeSummary, find_biome, list_biomes};
use elytra_map::world_info::{MapWorldInfo, world_info};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::maps::{MapCamera, MapFit, MapView, TileOutcome};
use crate::app::tools::WORLD_MAP_TAB;
use crate::ui::format::format_error_text;
use elytra_map::players::{MapPlayer, load_players};

mod ui;

const WORLD_SCALE_MIN: f32 = 0.05;
const WORLD_SCALE_MAX: f32 = 8.0;
const WORLD_TILE_CACHE: usize = 96;
const SLIME_SEARCH_RADIUS: i32 = 5000;

#[derive(Clone)]
pub(crate) struct WorldHover {
    pub x: i32,
    pub z: i32,
    pub biome: Option<String>,
    pub pending: bool,
}

enum WorldEvent {
    Roots {
        entries: Vec<MapFolderEntry>,
        error: Option<String>,
    },
    Hover {
        generation: u64,
        x: i32,
        z: i32,
        biome: Option<String>,
    },
    Players {
        generation: u64,
        players: Vec<MapPlayer>,
        focus: bool,
    },
    Biomes {
        generation: u64,
        biomes: Vec<MapBiomeSummary>,
        error: Option<String>,
    },
    Find {
        generation: u64,
        hit: Option<(i32, i32)>,
        status: Option<String>,
        error: Option<String>,
    },
}

pub(crate) struct WorldMapState {
    pub(crate) view: MapView,
    tile_rx: Option<Receiver<TileOutcome>>,
    event_tx: Sender<WorldEvent>,
    event_rx: Option<Receiver<WorldEvent>>,
    pub(crate) roots: Vec<MapFolderEntry>,
    pub(crate) selected: Option<usize>,
    pub(crate) info: Option<MapWorldInfo>,
    pub(crate) dimension: String,
    pub(crate) regions: Vec<MapRegionInfo>,
    pub(crate) max_y: i32,
    pub(crate) min_y: i32,
    pub(crate) seed: Option<String>,
    pub(crate) grid: bool,
    pub(crate) chunk_borders: bool,
    pub(crate) mod_colors: bool,
    pub(crate) find_mode: usize,
    pub(crate) biomes: Vec<MapBiomeSummary>,
    pub(crate) biome_index: Option<usize>,
    pub(crate) biomes_loading: bool,
    pub(crate) find_busy: bool,
    pub(crate) find_status: Option<String>,
    pub(crate) show_slime: bool,
    pub(crate) find_open: bool,
    pub(crate) player_open: bool,
    pub(crate) player_search: Entity<InputState>,
    pub(crate) max_y_slider: Option<Entity<SliderState>>,
    pub(crate) find_hit: Option<(i32, i32)>,
    pub(crate) hover: Option<WorldHover>,
    pub(crate) dim_open: bool,
    pub(crate) dims_more: bool,
    pub(crate) config_open: bool,
    pub(crate) coord_open: bool,
    pub(crate) loading: bool,
    pub(crate) error: Option<String>,
    pub(crate) players: Vec<MapPlayer>,
    pub(crate) selected_players: HashSet<String>,
    pub(crate) players_loading: bool,
    hover_gen: u64,
    player_gen: u64,
    player_selection_seeded: bool,
    find_gen: u64,
    biome_gen: u64,
    find_after_scan: bool,
    _max_y_sub: Option<Subscription>,
}

impl WorldMapState {
    pub(crate) fn new(player_search: Entity<InputState>) -> Self {
        let (view, tile_rx) = MapView::new(WORLD_SCALE_MIN, WORLD_SCALE_MAX, WORLD_TILE_CACHE);
        let (event_tx, event_rx) = mpsc::channel();
        Self {
            view,
            tile_rx: Some(tile_rx),
            event_tx,
            event_rx: Some(event_rx),
            roots: Vec::new(),
            selected: None,
            info: None,
            dimension: String::new(),
            regions: Vec::new(),
            max_y: 319,
            min_y: -64,
            seed: None,
            grid: false,
            chunk_borders: false,
            mod_colors: true,
            find_mode: 0,
            biomes: Vec::new(),
            biome_index: None,
            biomes_loading: false,
            find_busy: false,
            find_status: None,
            show_slime: false,
            find_open: false,
            player_open: false,
            player_search,
            max_y_slider: None,
            find_hit: None,
            hover: None,
            dim_open: false,
            dims_more: false,
            config_open: false,
            coord_open: false,
            loading: false,
            error: None,
            players: Vec::new(),
            selected_players: HashSet::new(),
            players_loading: false,
            hover_gen: 0,
            player_gen: 0,
            player_selection_seeded: false,
            find_gen: 0,
            biome_gen: 0,
            find_after_scan: false,
            _max_y_sub: None,
        }
    }

    pub(crate) fn root_path(&self) -> Option<PathBuf> {
        self.selected
            .and_then(|index| self.roots.get(index))
            .map(|entry| PathBuf::from(&entry.root))
    }

    pub(crate) fn dimension_label(&self, id: &str) -> String {
        match id {
            "" => t!("worldPreview.dimensionOverworld").to_string(),
            "DIM-1" => t!("worldPreview.dimensionNether").to_string(),
            "DIM1" => t!("worldPreview.dimensionEnd").to_string(),
            _ => id.strip_prefix("dimensions/").unwrap_or(id).to_string(),
        }
    }

    pub(crate) fn seed_value(&self) -> Option<i64> {
        self.seed
            .as_deref()
            .and_then(|seed| elytra_seedmap::parse_seed(seed).ok())
    }
}
