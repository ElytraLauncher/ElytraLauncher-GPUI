//! 存档地图与种子地图共享的瓦片视图：相机、后台瓦片渲染与内存缓存。

pub(crate) mod seedmap;
pub(crate) mod world;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};

use crate::ui::ds::input::InputState;
use gpui_kit::*;

use crate::app::Nav;
use crate::app::tools::{SEEDMAP_TAB, WORLD_MAP_TAB};
use crate::ui::texture::rgba_to_render_image;

/// 单块瓦片覆盖的方块边长（elytra-map region 与 elytra-seedmap 瓦片一致）。
pub(crate) const TILE_BLOCKS: f32 = 512.0;
/// 同时渲染的瓦片线程数；elytra-map 的 region 解析内部已并行，外层保持克制。
const TILE_WORKERS: usize = 2;
/// 每次视口扫描最多请求的瓦片数；滚轮快速拖动时避免把队列灌满。
const MAX_VISIBLE_TILES: usize = 96;
/// 瓦片加载队列上限，满了就等下一帧重试。
const TILE_QUEUE: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MapCamera {
    pub x: f32,
    pub z: f32,
    pub scale: f32,
}

impl Default for MapCamera {
    fn default() -> Self {
        Self {
            x: 0.0,
            z: 0.0,
            scale: 0.25,
        }
    }
}

impl MapCamera {
    pub(crate) fn clamp_scale(scale: f32, min: f32, max: f32) -> f32 {
        scale.clamp(min, max)
    }

    /// 视口中心为相机位置；`position` 为窗口坐标。
    pub(crate) fn screen_to_block(
        &self,
        bounds: Bounds<Pixels>,
        position: Point<Pixels>,
    ) -> (f32, f32) {
        let scale = self.scale.max(0.0001);
        (
            self.x + (f32::from(position.x - bounds.center().x)) / scale,
            self.z + (f32::from(position.y - bounds.center().y)) / scale,
        )
    }

    /// 以鼠标位置为中心缩放，返回新的相机。
    pub(crate) fn zoomed_at(
        &self,
        bounds: Bounds<Pixels>,
        position: Point<Pixels>,
        factor: f32,
        min: f32,
        max: f32,
    ) -> Self {
        let next = Self::clamp_scale(self.scale * factor, min, max);
        if (next - self.scale).abs() < f32::EPSILON {
            return *self;
        }
        let (bx, bz) = self.screen_to_block(bounds, position);
        Self {
            x: bx - (f32::from(position.x - bounds.center().x)) / next,
            z: bz - (f32::from(position.y - bounds.center().y)) / next,
            scale: next,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct TileKey {
    pub rx: i32,
    pub rz: i32,
    /// 世界瓦片降采样级别（0=512px，1=256px，2=128px）；种子瓦片固定 0。
    pub lod: u8,
}

impl TileKey {
    fn lod_for_scale(scale: f32) -> u8 {
        let size = TILE_BLOCKS * scale;
        if size >= TILE_BLOCKS {
            return 0;
        }
        let raw = (TILE_BLOCKS / size.max(1.0)).log2().floor() as i32;
        raw.clamp(0, 2) as u8
    }
}

/// 瓦片来源：决定后台线程如何渲染。
#[derive(Clone)]
pub(crate) enum TileSource {
    World {
        root: PathBuf,
        dimension: String,
        max_y: i32,
        mod_colors: bool,
        seed: Option<i64>,
    },
    Seed {
        family: String,
        seed: i64,
    },
}

struct TileRequest {
    generation: u64,
    key: TileKey,
    source: TileSource,
}

pub(crate) struct MapStructure {
    pub kind: String,
    pub x: i32,
    pub z: i32,
}

pub(crate) struct MapTile {
    pub image: Arc<RenderImage>,
    /// 史莱姆区块（区块坐标）。
    pub slime: Vec<(i32, i32)>,
    /// 种子预览的结构候选（方块坐标）；存档地图为空。
    pub structures: Vec<MapStructure>,
}

pub(crate) struct TileOutcome {
    generation: u64,
    key: TileKey,
    tile: Option<MapTile>,
}

/// 画布叠加层开关。
#[derive(Clone, Copy, Default)]
pub(crate) struct MapPaintOverlay {
    pub grid: bool,
    pub chunk_borders: bool,
    pub slime: bool,
}

/// 一次自适应视图的方块范围。
#[derive(Clone, Copy)]
pub(crate) struct MapFit {
    pub min_x: f32,
    pub min_z: f32,
    pub max_x: f32,
    pub max_z: f32,
}

impl MapFit {
    pub(crate) fn from_regions(regions: &[(i32, i32)]) -> Option<Self> {
        let mut min_x = f32::INFINITY;
        let mut min_z = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_z = f32::NEG_INFINITY;
        for (rx, rz) in regions {
            min_x = min_x.min(*rx as f32 * TILE_BLOCKS);
            min_z = min_z.min(*rz as f32 * TILE_BLOCKS);
            max_x = max_x.max((*rx as f32 + 1.0) * TILE_BLOCKS);
            max_z = max_z.max((*rz as f32 + 1.0) * TILE_BLOCKS);
        }
        (min_x <= max_x).then_some(Self {
            min_x,
            min_z,
            max_x,
            max_z,
        })
    }

    fn fit(self, bounds: Bounds<Pixels>, min_scale: f32, max_scale: f32) -> MapCamera {
        let width = f32::from(bounds.size.width).max(1.0);
        let height = f32::from(bounds.size.height).max(1.0);
        let span_x = (self.max_x - self.min_x).max(1.0);
        let span_z = (self.max_z - self.min_z).max(1.0);
        let scale = MapCamera::clamp_scale(
            (width / span_x).min(height / span_z) * 0.92,
            min_scale,
            max_scale,
        );
        MapCamera {
            x: (self.min_x + self.max_x) / 2.0,
            z: (self.min_z + self.max_z) / 2.0,
            scale,
        }
    }
}

/// 地图视图状态：相机、瓦片缓存与后台加载器。
#[derive(Clone)]
pub(crate) struct MapView {
    camera: Rc<Cell<MapCamera>>,
    /// 拖拽中的上一帧鼠标位置；存在 MapView 里，跨重绘保持。
    drag: Rc<Cell<Option<Point<Pixels>>>>,
    viewport: Rc<Cell<Bounds<Pixels>>>,
    tiles: Rc<RefCell<HashMap<TileKey, MapTile>>>,
    order: Rc<RefCell<VecDeque<TileKey>>>,
    capacity: usize,
    scale_min: f32,
    scale_max: f32,
    pending: Arc<Mutex<HashSet<(u64, TileKey)>>>,
    generation: Arc<AtomicU64>,
    jobs: SyncSender<TileRequest>,
    fit: Rc<Cell<Option<MapFit>>>,
}

impl MapView {
    /// 创建加载器并返回结果接收端；接收端由宿主轮询。
    pub(crate) fn new(
        scale_min: f32,
        scale_max: f32,
        capacity: usize,
    ) -> (Self, Receiver<TileOutcome>) {
        let (jobs, job_rx) = mpsc::sync_channel::<TileRequest>(TILE_QUEUE);
        let job_rx = Arc::new(Mutex::new(job_rx));
        let (outcome_tx, outcomes) = mpsc::channel::<TileOutcome>();
        let generation = Arc::new(AtomicU64::new(0));
        for index in 0..TILE_WORKERS {
            let job_rx = Arc::clone(&job_rx);
            let outcome_tx = outcome_tx.clone();
            let generation = Arc::clone(&generation);
            let spawned = std::thread::Builder::new()
                .name(format!("elytra-map-tile-{index}"))
                .spawn(move || {
                    loop {
                        let job = {
                            let rx = job_rx.lock().unwrap();
                            rx.recv()
                        };
                        let Ok(job) = job else {
                            return;
                        };
                        if generation.load(Ordering::Relaxed) != job.generation {
                            continue;
                        }
                        let tile = render_tile(&job);
                        if outcome_tx
                            .send(TileOutcome {
                                generation: job.generation,
                                key: job.key,
                                tile,
                            })
                            .is_err()
                        {
                            return;
                        }
                    }
                });
            if let Err(error) = spawned {
                eprintln!("map tile worker failed to start: {error}");
            }
        }
        (
            Self {
                camera: Rc::new(Cell::new(MapCamera {
                    scale: scale_min.max(0.25).min(scale_max),
                    ..MapCamera::default()
                })),
                drag: Rc::new(Cell::new(None)),
                viewport: Rc::new(Cell::new(Bounds::new(
                    point(px(0.), px(0.)),
                    size(px(0.), px(0.)),
                ))),
                tiles: Rc::new(RefCell::new(HashMap::new())),
                order: Rc::new(RefCell::new(VecDeque::new())),
                capacity: capacity.max(1),
                scale_min,
                scale_max,
                pending: Arc::new(Mutex::new(HashSet::new())),
                generation,
                jobs,
                fit: Rc::new(Cell::new(None)),
            },
            outcomes,
        )
    }

    pub(crate) fn camera(&self) -> MapCamera {
        self.camera.get()
    }

    pub(crate) fn set_camera(&self, camera: MapCamera) {
        self.camera.set(camera);
    }

    /// 直接定位到世界坐标；清掉待执行的 fit，避免下一帧被重新套整图缩放。
    pub(crate) fn focus_on(&self, x: f32, z: f32, scale: f32) {
        self.fit.set(None);
        self.camera.set(MapCamera {
            x,
            z,
            scale: scale.clamp(self.scale_min, self.scale_max),
        });
    }

    pub(crate) fn drag_position(&self) -> Option<Point<Pixels>> {
        self.drag.get()
    }

    pub(crate) fn set_drag_position(&self, position: Option<Point<Pixels>>) {
        self.drag.set(position);
    }

    pub(crate) fn end_drag(&self) -> bool {
        self.drag.take().is_some()
    }

    pub(crate) fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.viewport.get()
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }

    pub(crate) fn pending_len(&self) -> usize {
        self.pending.lock().unwrap().len()
    }

    /// 清空缓存并作废在途瓦片；返回需要从 sprite atlas 移除的图片。
    pub(crate) fn reset(&self) -> Vec<Arc<RenderImage>> {
        self.generation.fetch_add(1, Ordering::Relaxed);
        self.fit.set(None);
        self.take_tiles()
    }

    /// 离开地图页时释放瓦片；无缓存时不做任何事，可每帧安全调用。
    pub(crate) fn release(&self) -> Vec<Arc<RenderImage>> {
        if self.tiles.borrow().is_empty()
            && self.order.borrow().is_empty()
            && self.pending.lock().unwrap().is_empty()
        {
            return Vec::new();
        }
        self.generation.fetch_add(1, Ordering::Relaxed);
        self.fit.set(None);
        self.take_tiles()
    }

    fn take_tiles(&self) -> Vec<Arc<RenderImage>> {
        let images = self
            .tiles
            .borrow_mut()
            .drain()
            .map(|(_, tile)| tile.image)
            .collect();
        self.order.borrow_mut().clear();
        self.pending.lock().unwrap().clear();
        images
    }

    pub(crate) fn request_fit(&self, fit: MapFit) {
        self.fit.set(Some(fit));
    }

    /// 每帧 prepaint：记录视口、应用待定适配并请求缺失瓦片。
    pub(crate) fn prepare_frame(
        &self,
        bounds: Bounds<Pixels>,
        source: &TileSource,
        regions: Option<&[(i32, i32)]>,
    ) {
        self.viewport.set(bounds);
        self.apply_pending_fit(bounds);
        self.request_visible(bounds, source, regions);
    }

    pub(crate) fn block_at(&self, position: Point<Pixels>) -> Option<(i32, i32)> {
        let bounds = self.viewport.get();
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return None;
        }
        let (x, z) = self.camera.get().screen_to_block(bounds, position);
        Some((x.floor() as i32, z.floor() as i32))
    }

    /// 已加载瓦片里的结构候选（方块坐标），用于 HTML 标记层。
    pub(crate) fn structures(&self) -> Vec<(String, i32, i32)> {
        let tiles = self.tiles.borrow();
        let mut out = Vec::new();
        for tile in tiles.values() {
            for structure in &tile.structures {
                out.push((structure.kind.clone(), structure.x, structure.z));
            }
        }
        out
    }

    /// 每帧 paint：瓦片 + 叠加层。
    pub(crate) fn paint_frame(
        &self,
        window: &mut Window,
        bounds: Bounds<Pixels>,
        background: Background,
        overlay: MapPaintOverlay,
        seed_tiles: bool,
    ) {
        window.paint_quad(fill(bounds, background));
        let camera = self.camera.get();
        let scale = camera.scale.max(self.scale_min.max(0.0001));
        let tiles = self.tiles.borrow();
        let center = bounds.center();
        let to_screen = |bx: f32, bz: f32| {
            point(
                center.x + px((bx - camera.x) * scale),
                center.y + px((bz - camera.z) * scale),
            )
        };
        let tile_size = TILE_BLOCKS * scale;
        let half_w = f32::from(bounds.size.width) / 2.0 / scale;
        let half_z = f32::from(bounds.size.height) / 2.0 / scale;
        let rx0 = ((camera.x - half_w) / TILE_BLOCKS).floor() as i32;
        let rx1 = ((camera.x + half_w) / TILE_BLOCKS).floor() as i32;
        let rz0 = ((camera.z - half_z) / TILE_BLOCKS).floor() as i32;
        let rz1 = ((camera.z + half_z) / TILE_BLOCKS).floor() as i32;
        let lod = if seed_tiles {
            0
        } else {
            TileKey::lod_for_scale(scale)
        };

        for rz in rz0..=rz1 {
            for rx in rx0..=rx1 {
                let tile = tiles.get(&TileKey { rx, rz, lod }).or_else(|| {
                    // 换 LOD 时旧瓦片仍可先垫一帧，避免整屏闪黑。
                    (0..=2u8)
                        .filter(|other| *other != lod)
                        .min_by_key(|other| i32::from(*other) - i32::from(lod))
                        .and_then(|other| tiles.get(&TileKey { rx, rz, lod: other }))
                });
                let Some(tile) = tile else {
                    continue;
                };
                // GPUI 的图集采样固定为线性；放到最大时整张瓦片会被插值糊掉。
                // 高倍率改为逐方块铺纯色四边形，等价于 Tauri 的 imageSmoothingEnabled=false。
                if scale >= 6.0 {
                    let image_size = tile.image.size(0);
                    let img_w = image_size.width.0.max(1) as f32;
                    let img_h = image_size.height.0.max(1) as f32;
                    let Some(bytes) = tile.image.as_bytes(0) else {
                        continue;
                    };
                    let tile_bx = rx as f32 * TILE_BLOCKS;
                    let tile_bz = rz as f32 * TILE_BLOCKS;
                    let bx0 = (camera.x - half_w).max(tile_bx).floor() as i32;
                    let bx1 = (camera.x + half_w).min(tile_bx + TILE_BLOCKS).ceil() as i32;
                    let bz0 = (camera.z - half_z).max(tile_bz).floor() as i32;
                    let bz1 = (camera.z + half_z).min(tile_bz + TILE_BLOCKS).ceil() as i32;
                    let quad = px(scale + 0.5);
                    for bz in bz0..bz1 {
                        let sy = (((bz as f32 - tile_bz) / TILE_BLOCKS) * img_h)
                            .floor()
                            .clamp(0., img_h - 1.) as usize;
                        for bx in bx0..bx1 {
                            let sx = (((bx as f32 - tile_bx) / TILE_BLOCKS) * img_w)
                                .floor()
                                .clamp(0., img_w - 1.)
                                as usize;
                            let offset = (sy * img_w as usize + sx) * 4;
                            let Some(pixel) = bytes.get(offset..offset + 4) else {
                                continue;
                            };
                            let [b, g, r, a] = [pixel[0], pixel[1], pixel[2], pixel[3]];
                            if a == 0 {
                                continue;
                            }
                            let origin = to_screen(bx as f32, bz as f32);
                            window.paint_quad(fill(
                                Bounds::new(origin, size(quad, quad)),
                                rgba(
                                    (r as u32) << 24
                                        | (g as u32) << 16
                                        | (b as u32) << 8
                                        | a as u32,
                                ),
                            ));
                        }
                    }
                    continue;
                }
                let origin = to_screen(rx as f32 * TILE_BLOCKS, rz as f32 * TILE_BLOCKS);
                let image_bounds = Bounds::new(origin, size(px(tile_size), px(tile_size)));
                let _ = window.paint_image(
                    bounds,
                    image_bounds,
                    Corners::default(),
                    tile.image.clone(),
                    0,
                    false,
                );
            }
        }

        if overlay.chunk_borders || overlay.grid {
            let grid_step = if overlay.grid && scale >= 2.0 {
                1.0
            } else {
                16.0
            };
            if overlay.grid && scale >= 2.0 || overlay.chunk_borders {
                let line = rgba(0x33FFFFFF);
                let start_x = ((camera.x - half_w) / grid_step).floor() * grid_step;
                let mut bx = start_x;
                while bx <= camera.x + half_w {
                    let x = to_screen(bx, 0.0).x;
                    window.paint_quad(fill(
                        Bounds::new(point(x, bounds.top()), size(px(1.), bounds.size.height)),
                        line,
                    ));
                    bx += grid_step;
                }
                let start_z = ((camera.z - half_z) / grid_step).floor() * grid_step;
                let mut bz = start_z;
                while bz <= camera.z + half_z {
                    let y = to_screen(0.0, bz).y;
                    window.paint_quad(fill(
                        Bounds::new(point(bounds.left(), y), size(bounds.size.width, px(1.))),
                        line,
                    ));
                    bz += grid_step;
                }
            }
        }

        // 史莱姆区块：来自已加载瓦片，与版本无关。
        let slime_fill = rgba(0x4ADE8047);
        let slime_size = 16.0 * scale;
        if overlay.slime && slime_size >= 1.0 {
            for rz in rz0..=rz1 {
                for rx in rx0..=rx1 {
                    let Some(tile) = tiles.get(&TileKey { rx, rz, lod }) else {
                        continue;
                    };
                    for (cx, cz) in &tile.slime {
                        let origin = to_screen(*cx as f32 * 16.0, *cz as f32 * 16.0);
                        let rect = Bounds::new(origin, size(px(slime_size), px(slime_size)));
                        if rect.intersect(&bounds).size.width > px(0.) {
                            window.paint_quad(fill(rect, slime_fill));
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn zoom_center(&self, factor: f32) {
        let bounds = self.viewport.get();
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return;
        }
        self.camera.set(self.camera.get().zoomed_at(
            bounds,
            bounds.center(),
            factor,
            self.scale_min,
            self.scale_max,
        ));
    }

    pub(crate) fn center_block(&self) -> (i32, i32) {
        let camera = self.camera.get();
        (camera.x.floor() as i32, camera.z.floor() as i32)
    }

    pub(crate) fn zoom_at(&self, position: Point<Pixels>, factor: f32) {
        let bounds = self.viewport.get();
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return;
        }
        self.camera.set(self.camera.get().zoomed_at(
            bounds,
            position,
            factor,
            self.scale_min,
            self.scale_max,
        ));
    }

    pub(crate) fn apply_outcomes(
        &self,
        outcomes: impl IntoIterator<Item = TileOutcome>,
    ) -> (bool, Vec<Arc<RenderImage>>) {
        let current = self.generation();
        let mut changed = false;
        let mut removed = Vec::new();
        let mut tiles = self.tiles.borrow_mut();
        let mut order = self.order.borrow_mut();
        for outcome in outcomes {
            self.pending
                .lock()
                .unwrap()
                .remove(&(outcome.generation, outcome.key));
            if outcome.generation != current {
                continue;
            }
            if let Some(tile) = outcome.tile {
                if let Some(old) = tiles.insert(outcome.key, tile) {
                    removed.push(old.image);
                } else {
                    order.push_back(outcome.key);
                }
                while tiles.len() > self.capacity {
                    let Some(oldest) = order.pop_front() else {
                        break;
                    };
                    if let Some(old) = tiles.remove(&oldest) {
                        removed.push(old.image);
                    }
                }
                changed = true;
            }
        }
        (changed, removed)
    }

    fn request(&self, key: TileKey, source: &TileSource) {
        if self.tiles.borrow().contains_key(&key) {
            return;
        }
        let generation = self.generation();
        if !self.pending.lock().unwrap().insert((generation, key)) {
            return;
        }
        match self.jobs.try_send(TileRequest {
            generation,
            key,
            source: source.clone(),
        }) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {
                self.pending.lock().unwrap().remove(&(generation, key));
            }
        }
    }

    /// 相机适配请求在 prepaint 中落地：此时视口尺寸已知。
    fn apply_pending_fit(&self, bounds: Bounds<Pixels>) -> bool {
        let Some(fit) = self.fit.take() else {
            return false;
        };
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            self.fit.set(Some(fit));
            return false;
        }
        self.camera
            .set(fit.fit(bounds, self.scale_min, self.scale_max));
        true
    }

    /// 请求视口内缺失的瓦片；`regions` 为 Some 时只请求已存在的 region。
    fn request_visible(
        &self,
        bounds: Bounds<Pixels>,
        source: &TileSource,
        regions: Option<&[(i32, i32)]>,
    ) {
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return;
        }
        let camera = self.camera.get();
        let scale = camera.scale.max(self.scale_min.max(0.0001));
        let half_w = f32::from(bounds.size.width) / 2.0 / scale;
        let half_z = f32::from(bounds.size.height) / 2.0 / scale;
        let rx0 = ((camera.x - half_w) / TILE_BLOCKS).floor() as i32;
        let rx1 = ((camera.x + half_w) / TILE_BLOCKS).floor() as i32;
        let rz0 = ((camera.z - half_z) / TILE_BLOCKS).floor() as i32;
        let rz1 = ((camera.z + half_z) / TILE_BLOCKS).floor() as i32;
        let lod = match source {
            // 种子瓦片始终是完整分辨率，LOD 只影响绘制尺寸。
            TileSource::Seed { .. } => 0,
            TileSource::World { .. } => TileKey::lod_for_scale(scale),
        };
        let mut requested = 0;
        for rz in rz0..=rz1 {
            for rx in rx0..=rx1 {
                if let Some(regions) = regions
                    && !regions.contains(&(rx, rz))
                {
                    continue;
                }
                self.request(TileKey { rx, rz, lod }, source);
                requested += 1;
                if requested >= MAX_VISIBLE_TILES {
                    return;
                }
            }
        }
        // 视口外扩一圈，拖动时新进入视野的瓦片已在途，减少黑边停留。
        let mut prefetched = 0;
        for rz in rz0.saturating_sub(1)..=rz1.saturating_add(1) {
            for rx in rx0.saturating_sub(1)..=rx1.saturating_add(1) {
                if rx >= rx0 && rx <= rx1 && rz >= rz0 && rz <= rz1 {
                    continue;
                }
                if let Some(regions) = regions
                    && !regions.contains(&(rx, rz))
                {
                    continue;
                }
                self.request(TileKey { rx, rz, lod }, source);
                prefetched += 1;
                if prefetched >= 12 {
                    return;
                }
            }
        }
    }
}

fn decode_png(png: &[u8]) -> Option<Arc<RenderImage>> {
    let image = image::load_from_memory(png).ok()?.to_rgba8();
    let (width, height) = image.dimensions();
    rgba_to_render_image(width, height, image.into_raw())
}

fn render_world_tile(
    root: &Path,
    dimension: &str,
    max_y: i32,
    mod_colors: bool,
    seed: Option<i64>,
    key: TileKey,
) -> Option<MapTile> {
    use elytra_map::mod_color::overlay_for_world;
    use elytra_map::region_io::dimension_dir;
    use elytra_map::render::{RenderStyle, render_region_tile_lod};
    use elytra_map::tile_cache::{read_cached_tile, tile_cache_key, write_tile};

    let cache_style = format!(
        "topdown{max_y}|mod{}|lod{}",
        if mod_colors { 1 } else { 0 },
        key.lod
    );
    let cache_path = tile_cache_key(root, dimension, key.rx, key.rz, &cache_style)?;
    let png = match read_cached_tile(&cache_path) {
        Some(png) => png,
        None => {
            let region_file = dimension_dir(root, dimension)
                .join("region")
                .join(format!("r.{}.{}.mca", key.rx, key.rz));
            let overlay = mod_colors.then(|| overlay_for_world(root)).flatten();
            let png = render_region_tile_lod(
                &region_file,
                RenderStyle::TopDown {
                    max_y: max_y.clamp(-512, 512) as isize,
                },
                overlay.as_deref(),
                1usize << key.lod,
            )
            .ok()?;
            let _ = write_tile(&cache_path, &png);
            png
        }
    };
    let image = decode_png(&png)?;
    let slime = seed
        .map(|seed| {
            elytra_seedmap::slime_chunks_seed(seed, key.rx, key.rz)
                .into_iter()
                .map(|chunk| (chunk.x, chunk.z))
                .collect()
        })
        .unwrap_or_default();
    Some(MapTile {
        image,
        slime,
        structures: Vec::new(),
    })
}

fn render_seed_tile(family: &str, seed: i64, key: TileKey) -> Option<MapTile> {
    use elytra_seedmap::{
        collect_structures, read_tile, render_tile, slime_chunks, tile_cache_path, write_tile_png,
    };

    let cache_path = tile_cache_path(family, seed, key.rx, key.rz);
    let png = match read_tile(&cache_path) {
        Some(png) => png,
        None => {
            let png = render_tile(family, seed, key.rx, key.rz).ok()?;
            let _ = write_tile_png(&cache_path, &png);
            png
        }
    };
    let image = decode_png(&png)?;
    let slime = slime_chunks(family, seed, key.rx, key.rz)
        .unwrap_or_default()
        .into_iter()
        .map(|chunk| (chunk.x, chunk.z))
        .collect();
    let structures = collect_structures(family, seed, key.rx, key.rz)
        .unwrap_or_default()
        .into_iter()
        .map(|structure| MapStructure {
            kind: structure.kind,
            x: structure.x,
            z: structure.z,
        })
        .collect();
    Some(MapTile {
        image,
        slime,
        structures,
    })
}

fn render_tile(job: &TileRequest) -> Option<MapTile> {
    match &job.source {
        TileSource::World {
            root,
            dimension,
            max_y,
            mod_colors,
            seed,
        } => render_world_tile(root, dimension, *max_y, *mod_colors, *seed, job.key),
        TileSource::Seed { family, seed } => render_seed_tile(family, *seed, job.key),
    }
}

/// 地图类功能的总状态。
pub(crate) struct MapsState {
    pub(crate) seedmap: seedmap::SeedMapState,
    pub(crate) world: world::WorldMapState,
    /// 世界预览是否用过全局 region/群系解析缓存；退出时清一次。
    world_cache_dirty: Cell<bool>,
}

impl MapsState {
    pub(crate) fn new(player_search: Entity<InputState>) -> Self {
        Self {
            seedmap: seedmap::SeedMapState::new(),
            world: world::WorldMapState::new(player_search),
            world_cache_dirty: Cell::new(false),
        }
    }

    fn clear_world_caches(&self) {
        self.world_cache_dirty.set(false);
        elytra_map::clear_world_caches();
    }

    /// 离开工具箱或切到其他页签时释放对应瓦片；返回需从 sprite atlas 移除的图片。
    /// `tool_prev` 仍在退场动画中时先保留，动画结束后下一帧再释放。
    pub(crate) fn release_hidden(
        &self,
        active: Nav,
        tools_tab: usize,
        tool_prev: Option<usize>,
    ) -> Vec<Arc<RenderImage>> {
        let seedmap_visible =
            active == Nav::Tools && (tools_tab == SEEDMAP_TAB || tool_prev == Some(SEEDMAP_TAB));
        let world_visible = active == Nav::Tools
            && (tools_tab == WORLD_MAP_TAB || tool_prev == Some(WORLD_MAP_TAB));
        let mut images = Vec::new();
        if !seedmap_visible {
            images.extend(self.seedmap.view.release());
        }
        if !world_visible {
            images.extend(self.world.view.release());
            if self.world_cache_dirty.replace(false) {
                elytra_map::clear_world_caches();
            }
        } else {
            self.world_cache_dirty.set(true);
        }
        images
    }

    /// 清空世界预览及核心 map 的解析缓存（世界预览“清空”按钮）。
    pub(crate) fn reset_world_caches(&self) {
        self.clear_world_caches();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui_kit::RenderImage;

    use super::{MapTile, MapView, TileKey};

    #[test]
    fn release_clears_tiles_and_returns_images() {
        let (view, _outcomes) = MapView::new(0.1, 4.0, 4);
        let key = TileKey {
            rx: 0,
            rz: 0,
            lod: 0,
        };
        let image = Arc::new(RenderImage::new(vec![image::Frame::new(
            image::RgbaImage::new(1, 1),
        )]));
        view.tiles.borrow_mut().insert(
            key,
            MapTile {
                image: image.clone(),
                slime: Vec::new(),
                structures: Vec::new(),
            },
        );
        view.order.borrow_mut().push_back(key);

        let generation = view.generation();
        let released = view.release();
        assert_eq!(released.len(), 1, "释放应返回缓存图片");
        assert!(Arc::ptr_eq(&released[0], &image), "返回的应是瓦片原图");
        assert_eq!(view.generation(), generation + 1, "释放应作废在途瓦片");
        assert!(view.tiles.borrow().is_empty(), "释放应清空瓦片缓存");
        assert!(view.order.borrow().is_empty(), "释放应清空 LRU 顺序");

        let generation = view.generation();
        assert!(view.release().is_empty(), "空缓存重复释放应为 no-op");
        assert_eq!(view.generation(), generation, "空缓存不应推进代际");
    }
}
