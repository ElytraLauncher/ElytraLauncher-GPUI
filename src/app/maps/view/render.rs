use std::sync::Arc;

use gpui_kit::*;

use crate::app::maps::{MapPaintOverlay, TILE_BLOCKS, TileKey, TileOutcome, TileSource};

use super::MapView;

impl MapView {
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
}
