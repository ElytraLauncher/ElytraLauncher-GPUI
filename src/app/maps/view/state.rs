use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex};

use gpui_kit::*;

use crate::app::maps::{
    MapCamera, MapFit, MapTile, TILE_QUEUE, TILE_WORKERS, TileKey, TileOutcome, TileRequest,
    render_tile,
};

/// 地图视图状态：相机、瓦片缓存与后台加载器。
#[derive(Clone)]
pub(crate) struct MapView {
    pub(super) camera: Rc<Cell<MapCamera>>,
    /// 拖拽中的上一帧鼠标位置；存在 MapView 里，跨重绘保持。
    pub(super) drag: Rc<Cell<Option<Point<Pixels>>>>,
    pub(super) viewport: Rc<Cell<Bounds<Pixels>>>,
    pub(crate) tiles: Rc<RefCell<HashMap<TileKey, MapTile>>>,
    pub(crate) order: Rc<RefCell<VecDeque<TileKey>>>,
    pub(super) capacity: usize,
    pub(super) scale_min: f32,
    pub(super) scale_max: f32,
    pub(super) pending: Arc<Mutex<HashSet<(u64, TileKey)>>>,
    pub(super) generation: Arc<AtomicU64>,
    pub(super) jobs: SyncSender<TileRequest>,
    pub(super) fit: Rc<Cell<Option<MapFit>>>,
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
}
