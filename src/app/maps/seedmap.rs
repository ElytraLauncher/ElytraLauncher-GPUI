//! 种子地图工具状态：版本/种子解析、瓦片视图、结构/史莱姆查找与悬停群系。

use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use elytra_seedmap::{
    ResolvedVersion, SeedMapSlimeChunk, SeedMapStructure, SeedMapVersion, biome_at,
    find_slime_chunks, find_structures, parse_seed, resolve_version, supported_versions,
};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::maps::{MapCamera, MapView, TileOutcome};
use crate::ui::format::format_error_text;

const SEED_SCALE_MIN: f32 = 0.15;
const SEED_SCALE_MAX: f32 = 4.0;
const SEED_TILE_CACHE: usize = 160;
/// 查找下拉的结构类型（不含恒为空的 treasure）。
pub(crate) const FIND_STRUCTURES: [&str; 15] = [
    "village",
    "outpost",
    "monument",
    "mansion",
    "desert_pyramid",
    "jungle_temple",
    "swamp_hut",
    "igloo",
    "ocean_ruin",
    "shipwreck",
    "ruined_portal",
    "ancient_city",
    "trail_ruins",
    "trial_chambers",
    "abandoned_camp",
];
pub(crate) const RADII: [i32; 3] = [1000, 5000, 20000];
pub(crate) const LEGEND: [&str; 8] = [
    "village",
    "outpost",
    "monument",
    "mansion",
    "ancient_city",
    "trial_chambers",
    "ruined_portal",
    "treasure",
];

#[derive(Clone)]
pub(crate) struct AppliedSeed {
    pub seed: i64,
    pub family: String,
}

#[derive(Clone)]
pub(crate) struct SeedFindResult {
    pub kind: String,
    pub x: i32,
    pub z: i32,
    pub distance: i64,
}

pub(crate) struct SeedHover {
    pub x: i32,
    pub z: i32,
    pub biome: Option<String>,
    pub pending: bool,
}

enum SeedEvent {
    Hover {
        generation: u64,
        x: i32,
        z: i32,
        biome: Option<String>,
    },
    Find {
        generation: u64,
        results: Vec<SeedFindResult>,
        error: Option<String>,
    },
}

pub(crate) struct SeedMapState {
    pub(crate) view: MapView,
    tile_rx: Option<Receiver<TileOutcome>>,
    event_tx: Sender<SeedEvent>,
    event_rx: Option<Receiver<SeedEvent>>,
    pub(crate) versions: Vec<SeedMapVersion>,
    pub(crate) version: String,
    pub(crate) applied: Option<AppliedSeed>,
    pub(crate) resolved: Option<ResolvedVersion>,
    pub(crate) find_mode: usize,
    pub(crate) structure_index: usize,
    pub(crate) radius_index: usize,
    pub(crate) results: Vec<SeedFindResult>,
    pub(crate) find_busy: bool,
    pub(crate) status: Option<String>,
    pub(crate) show_slime: bool,
    pub(crate) hover: Option<SeedHover>,
    hover_gen: u64,
    find_gen: u64,
}

impl SeedMapState {
    pub(crate) fn new() -> Self {
        let (view, tile_rx) = MapView::new(SEED_SCALE_MIN, SEED_SCALE_MAX, SEED_TILE_CACHE);
        let (event_tx, event_rx) = mpsc::channel();
        let versions = supported_versions();
        let version = versions
            .last()
            .map(|version| version.id.clone())
            .unwrap_or_else(|| "26.3".to_string());
        Self {
            view,
            tile_rx: Some(tile_rx),
            event_tx,
            event_rx: Some(event_rx),
            versions,
            version,
            applied: None,
            resolved: None,
            find_mode: 0,
            structure_index: 0,
            radius_index: 1,
            results: Vec::new(),
            find_busy: false,
            status: None,
            show_slime: false,
            hover: None,
            hover_gen: 0,
            find_gen: 0,
        }
    }

    pub(crate) fn structure_kind(&self) -> &'static str {
        FIND_STRUCTURES[self.structure_index.min(FIND_STRUCTURES.len() - 1)]
    }

    pub(crate) fn radius(&self) -> i32 {
        RADII[self.radius_index.min(RADII.len() - 1)]
    }
}

impl Shell {
    pub(crate) fn install_seedmap_consumers(&mut self, cx: &mut Context<Self>) {
        if let Some(tile_rx) = self.maps.seedmap.tile_rx.take() {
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
                        let (changed, removed) = this.maps.seedmap.view.apply_outcomes(batch);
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
        if let Some(event_rx) = self.maps.seedmap.event_rx.take() {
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
                        let state = &mut this.maps.seedmap;
                        let mut changed = false;
                        for event in events {
                            match event {
                                SeedEvent::Hover {
                                    generation,
                                    x,
                                    z,
                                    biome,
                                } => {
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
                                SeedEvent::Find {
                                    generation,
                                    results,
                                    error,
                                } => {
                                    if generation != state.find_gen {
                                        continue;
                                    }
                                    state.find_busy = false;
                                    changed = true;
                                    match error {
                                        Some(error) => state.status = Some(error),
                                        None => {
                                            state.results = results;
                                            state.status = if state.results.is_empty() {
                                                Some(t!("tools.seedmap.noResults").to_string())
                                            } else {
                                                None
                                            };
                                            if let Some(first) = state.results.first() {
                                                state.view.set_camera(MapCamera {
                                                    x: first.x as f32,
                                                    z: first.z as f32,
                                                    scale: state.view.camera().scale.max(0.5),
                                                });
                                            }
                                        }
                                    }
                                }
                            }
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
    }

    /// “查看”：解析版本与种子，重置地图视图。
    pub(crate) fn seedmap_open(&mut self, cx: &mut Context<Self>) {
        let text = self
            .tools
            .tool_seed_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if text.is_empty() {
            self.show_toast(t!("tools.seedmap.seedRequired").to_string(), cx);
            return;
        }
        let version = self.maps.seedmap.version.clone();
        let resolved = match resolve_version(&version) {
            Ok(resolved) => resolved,
            Err(error) => {
                self.show_toast(format_error_text(&error.to_string()), cx);
                return;
            }
        };
        let seed = match parse_seed(&text) {
            Ok(seed) => seed,
            Err(error) => {
                self.show_toast(format_error_text(&error.to_string()), cx);
                return;
            }
        };
        let state = &mut self.maps.seedmap;
        for image in state.view.reset() {
            cx.drop_image(image, None);
        }
        state.view.set_camera(MapCamera {
            x: 0.0,
            z: 0.0,
            scale: 0.25,
        });
        state.applied = Some(AppliedSeed {
            seed,
            family: resolved.family.clone(),
        });
        state.resolved = Some(resolved);
        state.results.clear();
        state.status = None;
        state.hover = None;
        state.hover_gen = state.hover_gen.wrapping_add(1);
        state.find_gen = state.find_gen.wrapping_add(1);
        state.find_busy = false;
        state.show_slime = state.find_mode == 1;
        cx.notify();
    }

    pub(crate) fn seedmap_set_version(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(version) = self.maps.seedmap.versions.get(index) {
            self.maps.seedmap.version = version.id.clone();
            cx.notify();
        }
    }

    pub(crate) fn seedmap_set_mode(&mut self, mode: usize, cx: &mut Context<Self>) {
        let state = &mut self.maps.seedmap;
        state.find_mode = mode;
        state.show_slime = mode == 1;
        state.results.clear();
        state.status = None;
        state.find_busy = false;
        state.find_gen = state.find_gen.wrapping_add(1);
        cx.notify();
    }

    pub(crate) fn seedmap_set_structure(&mut self, index: usize, cx: &mut Context<Self>) {
        self.maps.seedmap.structure_index = index.min(FIND_STRUCTURES.len() - 1);
        cx.notify();
    }

    pub(crate) fn seedmap_set_radius(&mut self, index: usize, cx: &mut Context<Self>) {
        self.maps.seedmap.radius_index = index.min(RADII.len() - 1);
        cx.notify();
    }

    pub(crate) fn seedmap_hover(&mut self, block: Option<(i32, i32)>, cx: &mut Context<Self>) {
        let state = &mut self.maps.seedmap;
        let Some(applied) = state.applied.clone() else {
            if state.hover.is_some() {
                state.hover = None;
                cx.notify();
            }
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
        state.hover = Some(SeedHover {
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
            tokio::time::sleep(Duration::from_millis(90)).await;
            let result =
                tokio::task::spawn_blocking(move || biome_at(&applied.family, applied.seed, x, z))
                    .await;
            let biome = match result {
                Ok(Ok(block)) => Some(block.biome),
                _ => None,
            };
            let _ = tx.send(SeedEvent::Hover {
                generation,
                x,
                z,
                biome,
            });
        });
    }

    pub(crate) fn seedmap_find(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.seedmap;
        let Some(applied) = state.applied.clone() else {
            return;
        };
        if state.find_busy {
            return;
        }
        let (cx0, cz0) = state.view.center_block();
        let mode = state.find_mode;
        let kind = state.structure_kind().to_string();
        let radius = state.radius();
        state.find_gen = state.find_gen.wrapping_add(1);
        let generation = state.find_gen;
        state.find_busy = true;
        state.status = None;
        let tx = state.event_tx.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                if mode == 1 {
                    find_slime_chunks(&applied.family, applied.seed, cx0, cz0, radius).map(|list| {
                        list.into_iter()
                            .map(|chunk: SeedMapSlimeChunk| {
                                let x = chunk.x * 16 + 8;
                                let z = chunk.z * 16 + 8;
                                SeedFindResult {
                                    kind: "slime".to_string(),
                                    x,
                                    z,
                                    distance: distance(cx0, cz0, x, z),
                                }
                            })
                            .collect::<Vec<_>>()
                    })
                } else {
                    find_structures(&applied.family, applied.seed, &kind, cx0, cz0, radius).map(
                        |list| {
                            list.into_iter()
                                .map(|structure: SeedMapStructure| SeedFindResult {
                                    kind: structure.kind,
                                    x: structure.x,
                                    z: structure.z,
                                    distance: distance(cx0, cz0, structure.x, structure.z),
                                })
                                .collect::<Vec<_>>()
                        },
                    )
                }
            })
            .await;
            let (results, error) = match result {
                Ok(Ok(results)) => (results, None),
                Ok(Err(error)) => (Vec::new(), Some(format_error_text(&error.to_string()))),
                Err(error) => (Vec::new(), Some(error.to_string())),
            };
            let _ = tx.send(SeedEvent::Find {
                generation,
                results,
                error,
            });
        });
    }

    pub(crate) fn seedmap_clear_find(&mut self, cx: &mut Context<Self>) {
        let state = &mut self.maps.seedmap;
        state.find_gen = state.find_gen.wrapping_add(1);
        state.find_busy = false;
        state.results.clear();
        state.status = None;
        cx.notify();
    }

    pub(crate) fn seedmap_focus(&mut self, x: i32, z: i32, cx: &mut Context<Self>) {
        let state = &mut self.maps.seedmap;
        state.view.set_camera(MapCamera {
            x: x as f32,
            z: z as f32,
            scale: state.view.camera().scale.max(0.5),
        });
        cx.notify();
    }
}

fn distance(cx: i32, cz: i32, x: i32, z: i32) -> i64 {
    let dx = (x - cx) as f64;
    let dz = (z - cz) as f64;
    (dx * dx + dz * dz).sqrt().round() as i64
}
