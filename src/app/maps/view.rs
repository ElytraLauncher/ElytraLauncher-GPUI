use super::camera::{MapCamera, MapFit};
use super::tile::{
    MapPaintOverlay, MapTile, TileKey, TileOutcome, TileRequest, TileSource, render_tile,
};

use super::*;

/// 地图视图状态：相机、瓦片缓存与后台加载器。
#[derive(Clone)]
pub(crate) struct MapView {
    camera: Rc<Cell<MapCamera>>,
    /// 拖拽中的上一帧鼠标位置；存在 MapView 里，跨重绘保持。
    drag: Rc<Cell<Option<Point<Pixels>>>>,
    viewport: Rc<Cell<Bounds<Pixels>>>,
    pub(crate) tiles: Rc<RefCell<HashMap<TileKey, MapTile>>>,
    pub(crate) order: Rc<RefCell<VecDeque<TileKey>>>,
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
