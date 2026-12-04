use std::sync::mpsc::TrySendError;

use gpui_kit::*;

use crate::app::maps::{MAX_VISIBLE_TILES, TILE_BLOCKS, TileKey, TileRequest, TileSource};

use super::MapView;

impl MapView {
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

    pub(super) fn request(&self, key: TileKey, source: &TileSource) {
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
    pub(super) fn apply_pending_fit(&self, bounds: Bounds<Pixels>) -> bool {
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
    pub(super) fn request_visible(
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
