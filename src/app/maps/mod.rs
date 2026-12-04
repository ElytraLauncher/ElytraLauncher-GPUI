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

mod camera;
mod tile;
mod view;

pub(crate) use camera::*;
pub(crate) use tile::*;
pub(crate) use view::*;

/// 单块瓦片覆盖的方块边长（elytra-map region 与 elytra-seedmap 瓦片一致）。
pub(crate) const TILE_BLOCKS: f32 = 512.0;
/// 同时渲染的瓦片线程数；elytra-map 的 region 解析内部已并行，外层保持克制。
const TILE_WORKERS: usize = 2;
/// 每次视口扫描最多请求的瓦片数；滚轮快速拖动时避免把队列灌满。
const MAX_VISIBLE_TILES: usize = 96;
/// 瓦片加载队列上限，满了就等下一帧重试。
const TILE_QUEUE: usize = 24;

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
