//! 世界预览：存档文件夹发现、维度/最大 Y 切换、群系与史莱姆查找。

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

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
use crate::ui::format::format_error_text;

const WORLD_SCALE_MIN: f32 = 0.05;
const WORLD_SCALE_MAX: f32 = 8.0;
const WORLD_TILE_CACHE: usize = 96;
/// 降 Y 步长：俯视从 max_y 向下找首个非空气方块。
pub(crate) const MAX_Y_STEP: i32 = 32;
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
    pub(crate) hover: Option<WorldHover>,
    pub(crate) loading: bool,
    pub(crate) error: Option<String>,
    hover_gen: u64,
    find_gen: u64,
    biome_gen: u64,
    find_after_scan: bool,
}

impl WorldMapState {
    pub(crate) fn new() -> Self {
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
            hover: None,
            loading: false,
            error: None,
            hover_gen: 0,
            find_gen: 0,
            biome_gen: 0,
            find_after_scan: false,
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
                        .timer(Duration::from_millis(40))
                        .await;
                    let mut batch = Vec::new();
                    while let Ok(outcome) = tile_rx.try_recv() {
                        batch.push(outcome);
                    }
                    if batch.is_empty() {
                        continue;
                    }
                    this.update(cx, |this, cx| {
                        if this.maps.world.view.apply_outcomes(batch) {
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
                                    changed = true;
                                    if let Some((x, z)) = hit {
                                        state.view.set_camera(MapCamera {
                                            x: x as f32,
                                            z: z as f32,
                                            scale: state.view.camera().scale.max(0.5),
                                        });
                                    }
                                }
                            }
                        }
                        if changed {
                            cx.notify();
                        }
                        if open_first {
                            this.worldmap_open_selected(cx);
                        }
                        if run_find {
                            this.worldmap_find(cx);
                        }
                    })
                    .ok();
                }
            })
            .detach();
        }
    }

    pub(crate) fn worldmap_pick_folder(&mut self, cx: &mut Context<Self>) {
        let Some(folder) = crate::platform::dialogs::pick_folder() else {
            return;
        };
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
        state.hover = None;
        state.error = None;
        state.find_after_scan = false;
        let dimensions = info.dimensions.clone();
        state.info = Some(info);
        if dimensions.is_empty() {
            state.regions.clear();
            state.view.reset();
            cx.notify();
            return;
        }
        self.worldmap_reload_regions(cx);
    }

    fn worldmap_reload_regions(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.maps.world.root_path() else {
            return;
        };
        let state = &mut self.maps.world;
        let regions = list_region_files(&dimension_dir(&root, &state.dimension));
        state.regions = regions;
        state.view.reset();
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
        state.hover = None;
        state.find_mode = 0;
        state.find_after_scan = false;
        self.worldmap_reload_regions(cx);
    }

    pub(crate) fn worldmap_step_max_y(&mut self, delta: i32, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        let lower = state.info.as_ref().map_or(state.min_y, |info| info.min_y);
        let upper = state.info.as_ref().map_or(state.max_y, |info| info.max_y);
        let next = (state.max_y + delta).clamp(lower, upper);
        if next == state.max_y {
            return;
        }
        state.max_y = next;
        state.view.reset();
        cx.notify();
    }

    pub(crate) fn worldmap_toggle_mod_colors(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.world;
        state.mod_colors = !state.mod_colors;
        state.view.reset();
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
        cx.notify();
    }

    pub(crate) fn worldmap_set_biome(&mut self, index: usize, cx: &mut Context<Self>) {
        self.maps.world.biome_index = Some(index);
        cx.notify();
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
        let state = &self.maps.world;
        if state.find_busy {
            return;
        }
        let Some(root) = state.root_path() else {
            return;
        };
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

    pub(crate) fn worldmap_copy_seed(&mut self, cx: &mut Context<Self>) {
        let Some(seed) = self.maps.world.seed.clone() else {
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
                self.tools_tab = 7;
                self.worldmap_open_selected(cx);
            }
            Ok(_) => self.show_toast(t!("tools.worldpreview.noWorlds").to_string(), cx),
            Err(error) => self.show_toast(format_error_text(&error.to_string()), cx),
        }
    }
}
