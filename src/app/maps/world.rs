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

impl Shell {
    pub(crate) fn install_worldmap_consumers(&mut self, cx: &mut Context<Self>) {
        if let Some(tile_rx) = self.maps.world.tile_rx.take() {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(16))
                        .await;
                    let mut batch = Vec::new();
                    while let Ok(outcome) = tile_rx.try_recv() {
                        batch.push(outcome);
                    }
                    if batch.is_empty() {
                        continue;
                    }
                    this.update(cx, |this, cx| {
                        let (changed, removed) = this.maps.world.view.apply_outcomes(batch);
                        for image in removed {
                            cx.drop_image(image, None);
                        }
                        if changed {
                            cx.notify();
                        }
                    })
                    .ok();
                }
            })
            .detach();
        }
        if let Some(event_rx) = self.maps.world.event_rx.take() {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(60))
                        .await;
                    let mut events = Vec::new();
                    while let Ok(event) = event_rx.try_recv() {
                        events.push(event);
                    }
                    if events.is_empty() {
                        continue;
                    }
                    this.update(cx, |this, cx| {
                        let mut changed = false;
                        let mut open_first = false;
                        let mut focus_player = None;
                        let mut switch_dimension = false;
                        let mut run_find = false;
                        for event in events {
                            match event {
                                WorldEvent::Roots { entries, error } => {
                                    changed = true;
                                    let state = &mut this.maps.world;
                                    state.error = error;
                                    if state.error.is_none() {
                                        state.roots = entries;
                                        state.selected = (!state.roots.is_empty()).then_some(0);
                                        open_first = state.selected.is_some();
                                    }
                                }
                                WorldEvent::Hover {
                                    generation,
                                    x,
                                    z,
                                    biome,
                                } => {
                                    let state = &mut this.maps.world;
                                    if generation != state.hover_gen {
                                        continue;
                                    }
                                    if let Some(hover) = state.hover.as_mut()
                                        && hover.x == x
                                        && hover.z == z
                                    {
                                        hover.biome = biome;
                                        hover.pending = false;
                                        changed = true;
                                    }
                                }
                                WorldEvent::Biomes {
                                    generation,
                                    biomes,
                                    error,
                                } => {
                                    let state = &mut this.maps.world;
                                    if generation != state.biome_gen {
                                        continue;
                                    }
                                    state.biomes_loading = false;
                                    changed = true;
                                    let after_scan = state.find_after_scan;
                                    state.find_after_scan = false;
                                    match error {
                                        Some(error) => state.find_status = Some(error),
                                        None => {
                                            state.biomes = biomes;
                                            state.biome_index =
                                                (!state.biomes.is_empty()).then_some(0);
                                            state.find_status = if state.biomes.is_empty() {
                                                Some(t!("worldPreview.noBiomes").to_string())
                                            } else {
                                                None
                                            };
                                            run_find = after_scan && !state.biomes.is_empty();
                                        }
                                    }
                                }
                                WorldEvent::Find {
                                    generation,
                                    hit,
                                    status,
                                    error,
                                } => {
                                    let state = &mut this.maps.world;
                                    if generation != state.find_gen {
                                        continue;
                                    }
                                    state.find_busy = false;
                                    state.find_status = error.or(status);
                                    state.find_hit = hit;
                                    changed = true;
                                    if let Some((x, z)) = hit {
                                        state.view.set_camera(MapCamera {
                                            x: x as f32,
                                            z: z as f32,
                                            scale: state.view.camera().scale.max(0.5),
                                        });
                                    }
                                }
                                WorldEvent::Players {
                                    generation,
                                    players,
                                    focus,
                                } => {
                                    let state = &mut this.maps.world;
                                    if generation != state.player_gen {
                                        continue;
                                    }
                                    state.players_loading = false;
                                    let available: HashSet<String> =
                                        players.iter().map(|player| player.uuid.clone()).collect();
                                    state.players = players;
                                    if state.player_selection_seeded {
                                        state
                                            .selected_players
                                            .retain(|uuid| available.contains(uuid));
                                    } else {
                                        state.player_selection_seeded = true;
                                        state.selected_players = state
                                            .players
                                            .iter()
                                            .take(5)
                                            .map(|player| player.uuid.clone())
                                            .collect();
                                    }
                                    if focus && !state.players.is_empty() {
                                        let player = state.players[0].clone();
                                        let dimension_available =
                                            state.info.as_ref().is_some_and(|info| {
                                                info.dimensions.contains(&player.dimension)
                                            });
                                        if dimension_available {
                                            if state.dimension != player.dimension {
                                                state.dimension = player.dimension.clone();
                                                switch_dimension = true;
                                            }
                                            focus_player = Some((player.x as f32, player.z as f32));
                                        }
                                    }
                                    changed = true;
                                }
                            }
                        }
                        if switch_dimension {
                            this.worldmap_reload_regions(cx);
                        }
                        if let Some((x, z)) = focus_player {
                            this.maps.world.view.focus_on(x, z, 1.0);
                            cx.notify();
                        }
                        if run_find {
                            this.worldmap_find(cx);
                        }
                        if changed {
                            cx.notify();
                        }
                        if open_first {
                            this.worldmap_open_selected(cx);
                        }
                    })
                    .ok();
                }
            })
            .detach();
        }
    }

    pub(crate) fn worldmap_pick_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(folder) = paths.into_iter().next() else {
                return;
            };
            this.update(cx, |this, cx| this.worldmap_discover_folder(folder, cx))
                .ok();
        })
        .detach();
    }

    fn worldmap_discover_folder(&mut self, folder: std::path::PathBuf, cx: &mut Context<Self>) {
        let tx = self.maps.world.event_tx.clone();
        self.maps.world.loading = true;
        self.maps.world.error = None;
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result = tokio::task::spawn_blocking(move || discover_worlds(&folder)).await;
            let (entries, error) = match result {
                Ok(Ok(entries)) => (entries, None),
                Ok(Err(error)) => (Vec::new(), Some(format_error_text(&error.to_string()))),
                Err(error) => (Vec::new(), Some(error.to_string())),
            };
            let _ = tx.send(WorldEvent::Roots { entries, error });
        });
    }

    pub(crate) fn worldmap_select_world(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.maps.world.roots.get(index).is_none() {
            return;
        }
        self.maps.world.selected = Some(index);
        self.worldmap_open_selected(cx);
    }

    pub(crate) fn worldmap_refresh(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        let info = world_info(&root);
        let state = &mut self.maps.world;
        if !info.dimensions.contains(&state.dimension) {
            state.dimension = info.dimensions.first().cloned().unwrap_or_default();
        }
        state.info = Some(info);
        self.worldmap_reload_regions(cx);
        self.worldmap_reset_max_y_slider(cx);
        self.worldmap_load_players(root, false, cx);
    }

    pub(crate) fn worldmap_open_selected(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        let info = world_info(&root);
        let state = &mut self.maps.world;
        state.dimension = info.dimensions.first().cloned().unwrap_or_default();
        state.max_y = info.max_y;
        state.min_y = info.min_y;
        state.seed = info.seed.clone();
        state.biomes.clear();
        state.biome_index = None;
        state.biomes_loading = false;
        state.find_status = None;
        state.find_busy = false;
        state.show_slime = false;
        state.find_after_scan = false;
        state.find_open = false;
        state.find_hit = None;
        state.hover = None;
        state.error = None;
        let dimensions = info.dimensions.clone();
        state.info = Some(info);
        if dimensions.is_empty() {
            state.regions.clear();
            for image in state.view.reset() {
                cx.drop_image(image, None);
            }
            cx.notify();
            return;
        }
        self.worldmap_reload_regions(cx);
        self.worldmap_reset_max_y_slider(cx);
        self.worldmap_load_players(root, true, cx);
    }

    /// 按当前世界高度重建 max Y 滑块；值变化只更新文案，释放后才重置瓦片。
    fn worldmap_reset_max_y_slider(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.max_y_slider = None;
        state._max_y_sub = None;
        let Some(info) = state.info.as_ref() else {
            return;
        };
        let min = info.min_y as f32;
        let max = info.max_y as f32;
        let current = state.max_y.clamp(info.min_y, info.max_y);
        state.max_y = current;
        let slider = cx.new(|_| {
            SliderState::new()
                .min(min)
                .max(max)
                .step(1.)
                .default_value(current as f32)
        });
        let sub = cx.subscribe(&slider, |this, _, event: &SliderEvent, cx| {
            let (value, release) = match event {
                SliderEvent::Change(value) => (value, false),
                SliderEvent::Release(value) => (value, true),
            };
            let SliderValue::Single(value) = value else {
                return;
            };
            let next = value.round() as i32;
            let Some(info) = this.maps.world.info.as_ref() else {
                return;
            };
            let next = next.clamp(info.min_y, info.max_y);
            if next == this.maps.world.max_y && !release {
                return;
            }
            this.maps.world.max_y = next;
            if release {
                for image in this.maps.world.view.reset() {
                    cx.drop_image(image, None);
                }
            }
            cx.notify();
        });
        state.max_y_slider = Some(slider);
        state._max_y_sub = Some(sub);
    }

    /// 读取玩家列表；`focus` 仅用于世界首次打开（单人时自动定位）。
    fn worldmap_load_players(&mut self, root: PathBuf, focus: bool, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.player_gen = state.player_gen.wrapping_add(1);
        let generation = state.player_gen;
        state.players_loading = true;
        if focus {
            state.players.clear();
            state.selected_players.clear();
            state.player_selection_seeded = false;
        }
        let tx = state.event_tx.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result = tokio::task::spawn_blocking(move || load_players(&root)).await;
            let players = result.unwrap_or_default();
            let _ = tx.send(WorldEvent::Players {
                generation,
                players,
                focus,
            });
        });
    }

    /// 开关一个玩家标点；最多同时显示 5 个。
    pub(crate) fn worldmap_toggle_player(&mut self, uuid: String, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        if state.selected_players.remove(&uuid) {
            cx.notify();
            return;
        }
        state.selected_players.insert(uuid);
        cx.notify();
    }

    fn worldmap_reload_regions(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        let state = &mut self.maps.world;
        let regions = list_region_files(&dimension_dir(&root, &state.dimension));
        state.regions = regions;
        for image in state.view.reset() {
            cx.drop_image(image, None);
        }
        let pairs: Vec<(i32, i32)> = state
            .regions
            .iter()
            .map(|region| (region.x, region.z))
            .collect();
        if let Some(fit) = MapFit::from_regions(&pairs) {
            state.view.request_fit(fit);
        }
        cx.notify();
    }

    pub(crate) fn worldmap_set_dimension(&mut self, index: usize, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        let Some(info) = state.info.clone() else {
            return;
        };
        let Some(dimension) = info.dimensions.get(index).cloned() else {
            return;
        };
        state.dimension = dimension;
        state.biomes.clear();
        state.biome_index = None;
        state.biomes_loading = false;
        state.find_status = None;
        state.find_busy = false;
        state.show_slime = false;
        state.find_mode = 0;
        state.find_after_scan = false;
        state.find_hit = None;
        state.hover = None;
        self.worldmap_reload_regions(cx);
        if self.maps.world.find_open && self.maps.world.find_mode == 0 {
            self.worldmap_ensure_biomes(cx);
        }
    }

    pub(crate) fn worldmap_toggle_mod_colors(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.mod_colors = !state.mod_colors;
        for image in state.view.reset() {
            cx.drop_image(image, None);
        }
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_grid(&mut self, cx: &mut Context<Self>) {
        self.maps.world.grid = !self.maps.world.grid;
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_chunk_borders(&mut self, cx: &mut Context<Self>) {
        self.maps.world.chunk_borders = !self.maps.world.chunk_borders;
        cx.notify();
    }

    pub(crate) fn worldmap_set_find_mode(&mut self, mode: usize, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.find_mode = mode;
        state.show_slime = mode == 1;
        state.find_status = None;
        state.find_busy = false;
        state.find_gen = state.find_gen.wrapping_add(1);
        if mode == 0 {
            self.worldmap_ensure_biomes(cx);
        }
        cx.notify();
    }

    pub(crate) fn worldmap_set_biome(&mut self, index: usize, cx: &mut Context<Self>) {
        self.maps.world.biome_index = Some(index);
        cx.notify();
    }

    pub(crate) fn worldmap_ensure_biomes(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        if state.biomes_loading || !state.biomes.is_empty() {
            return;
        }
        let Some(root) = state.root_path() else {
            return;
        };
        let dimension = state.dimension.clone();
        let max_y = state.max_y;
        state.biome_gen = state.biome_gen.wrapping_add(1);
        let generation = state.biome_gen;
        state.biomes_loading = true;
        state.find_status = Some(t!("worldPreview.scanning").to_string());
        let tx = state.event_tx.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result =
                tokio::task::spawn_blocking(move || list_biomes(&root, &dimension, max_y)).await;
            let (biomes, error) = match result {
                Ok(biomes) => (biomes, None),
                Err(error) => (Vec::new(), Some(error.to_string())),
            };
            let _ = tx.send(WorldEvent::Biomes {
                generation,
                biomes,
                error,
            });
        });
    }

    pub(crate) fn worldmap_find(&mut self, cx: &mut Context<Self>) {
        if self.maps.world.find_busy {
            return;
        }
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        self.maps.world.find_hit = None;
        let state = &self.maps.world;
        let (cx0, cz0) = state.view.center_block();
        if state.find_mode == 1 {
            let Some(seed) = state.seed_value() else {
                self.show_toast(t!("worldPreview.seedMissing").to_string(), cx);
                return;
            };
            let state = &mut self.maps.world;
            state.show_slime = true;
            state.find_gen = state.find_gen.wrapping_add(1);
            let generation = state.find_gen;
            state.find_busy = true;
            state.find_status = Some(t!("worldPreview.scanning").to_string());
            let tx = state.event_tx.clone();
            cx.notify();
            elytra_domain::util::spawn(async move {
                let list = tokio::task::spawn_blocking(move || {
                    elytra_seedmap::find_slime_chunks_seed(seed, cx0, cz0, SLIME_SEARCH_RADIUS)
                })
                .await;
                let hit = list.ok().and_then(|list| {
                    list.first()
                        .map(|chunk| (chunk.x * 16 + 8, chunk.z * 16 + 8))
                });
                let status = match hit {
                    Some((x, z)) => Some(
                        t!("worldPreview.foundAt", x = x.to_string(), z = z.to_string())
                            .to_string(),
                    ),
                    None => Some(t!("worldPreview.noFind").to_string()),
                };
                let _ = tx.send(WorldEvent::Find {
                    generation,
                    hit,
                    status,
                    error: None,
                });
            });
            return;
        }
        if state.biomes.is_empty() || state.biome_index.is_none() {
            self.maps.world.find_after_scan = true;
            self.worldmap_ensure_biomes(cx);
            return;
        }
        let Some(biome) = state
            .biome_index
            .and_then(|index| state.biomes.get(index))
            .map(|biome| biome.biome.clone())
        else {
            return;
        };
        let dimension = state.dimension.clone();
        let max_y = state.max_y;
        let state = &mut self.maps.world;
        state.find_gen = state.find_gen.wrapping_add(1);
        let generation = state.find_gen;
        state.find_busy = true;
        state.find_status = Some(t!("worldPreview.finding").to_string());
        let tx = state.event_tx.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                find_biome(&root, &dimension, max_y, &biome, cx0, cz0)
            })
            .await;
            let (hit, status, error) = match result {
                Ok(Some(hit)) => (
                    Some((hit.x, hit.z)),
                    Some(
                        t!(
                            "worldPreview.foundAt",
                            x = hit.x.to_string(),
                            z = hit.z.to_string()
                        )
                        .to_string(),
                    ),
                    None,
                ),
                Ok(None) => (None, Some(t!("worldPreview.noFind").to_string()), None),
                Err(error) => (None, None, Some(error.to_string())),
            };
            let _ = tx.send(WorldEvent::Find {
                generation,
                hit,
                status,
                error,
            });
        });
    }

    pub(crate) fn worldmap_hover(&mut self, block: Option<(i32, i32)>, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        let Some(root) = state.root_path() else {
            return;
        };
        let Some((x, z)) = block else {
            if state.hover.is_some() {
                state.hover = None;
                state.hover_gen = state.hover_gen.wrapping_add(1);
                cx.notify();
            }
            return;
        };
        if state
            .hover
            .as_ref()
            .is_some_and(|hover| hover.x == x && hover.z == z)
        {
            return;
        }
        let dimension = state.dimension.clone();
        let max_y = state.max_y;
        state.hover = Some(WorldHover {
            x,
            z,
            biome: None,
            pending: true,
        });
        state.hover_gen = state.hover_gen.wrapping_add(1);
        let generation = state.hover_gen;
        let tx = state.event_tx.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            tokio::time::sleep(Duration::from_millis(120)).await;
            let result = tokio::task::spawn_blocking(move || {
                let file = region_file_for(&root, &dimension, x, z);
                surface_info(&file, x, z, max_y.clamp(-512, 512) as isize)
                    .and_then(|(_, biome, _)| biome)
            })
            .await;
            let biome = result.unwrap_or_default();
            let _ = tx.send(WorldEvent::Hover {
                generation,
                x,
                z,
                biome,
            });
        });
    }

    pub(crate) fn worldmap_copy_seed(&mut self, cx: &mut Context<Self>) {
        let Some(seed) = self.maps.world.seed.clone() else {
            self.show_toast(t!("worldPreview.seedMissing").to_string(), cx);
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(seed));
        self.show_toast(t!("worldPreview.seedCopied").to_string(), cx);
    }

    pub(crate) fn worldmap_open_folder(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        cx.open_with_system(&root);
    }

    pub(crate) fn worldmap_reset_view(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        let pairs: Vec<(i32, i32)> = state
            .regions
            .iter()
            .map(|region| (region.x, region.z))
            .collect();
        if let Some(fit) = MapFit::from_regions(&pairs) {
            state.view.request_fit(fit);
            cx.notify();
        }
    }
}

impl Shell {
    /// 从实例存档页直接打开某个世界根目录。
    pub(crate) fn worldmap_open_root(&mut self, root: std::path::PathBuf, cx: &mut Context<Self>) {
        match discover_worlds(&root) {
            Ok(entries) if !entries.is_empty() => {
                self.maps.world.roots = entries;
                self.maps.world.selected = Some(0);
                self.active = crate::app::Nav::Tools;
                self.tools_tab = WORLD_MAP_TAB;
                self.worldmap_open_selected(cx);
            }
            Ok(_) => self.show_toast(t!("tools.worldpreview.noWorlds").to_string(), cx),
            Err(error) => self.show_toast(format_error_text(&error.to_string()), cx),
        }
    }
}

impl Shell {
    pub(crate) fn worldmap_toggle_dim_panel(&mut self, cx: &mut Context<Self>) {
        self.maps.world.dim_open = !self.maps.world.dim_open;
        if !self.maps.world.dim_open {
            self.maps.world.dims_more = false;
        }
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_extra_dimensions(&mut self, cx: &mut Context<Self>) {
        self.maps.world.dims_more = !self.maps.world.dims_more;
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_config(&mut self, cx: &mut Context<Self>) {
        self.maps.world.config_open = !self.maps.world.config_open;
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_players(&mut self, cx: &mut Context<Self>) {
        self.maps.world.player_open = !self.maps.world.player_open;
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_find(&mut self, cx: &mut Context<Self>) {
        let open = !self.maps.world.find_open;
        self.maps.world.find_open = open;
        if open && self.maps.world.find_mode == 0 {
            self.worldmap_ensure_biomes(cx);
        }
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_coord(&mut self, cx: &mut Context<Self>) {
        self.maps.world.coord_open = !self.maps.world.coord_open;
        cx.notify();
    }

    pub(crate) fn worldmap_clear(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.roots.clear();
        state.selected = None;
        state.info = None;
        state.dimension.clear();
        state.regions.clear();
        state.seed = None;
        state.players.clear();
        state.selected_players.clear();
        state.players_loading = false;
        state.player_selection_seeded = false;
        state.player_gen = state.player_gen.wrapping_add(1);
        state.biomes.clear();
        state.biome_index = None;
        state.biomes_loading = false;
        state.find_busy = false;
        state.find_status = None;
        state.show_slime = false;
        state.find_after_scan = false;
        state.find_hit = None;
        state.hover = None;
        state.error = None;
        for image in state.view.reset() {
            cx.drop_image(image, None);
        }
        self.maps.reset_world_caches();
        cx.notify();
    }

    pub(crate) fn worldmap_copy_coords(&mut self, cx: &mut Context<Self>) {
        let Some(hover) = self.maps.world.hover.as_ref() else {
            return;
        };
        let text = format!("X: {}, Z: {}", hover.x, hover.z);
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.show_toast(t!("common.action.copied").to_string(), cx);
    }
}
