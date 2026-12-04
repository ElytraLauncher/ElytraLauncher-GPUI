use super::*;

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

    pub(crate) fn fit(self, bounds: Bounds<Pixels>, min_scale: f32, max_scale: f32) -> MapCamera {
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
