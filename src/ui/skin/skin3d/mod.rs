//! 皮肤 3D 软渲染：移植 Tauri `store/skin/skinRender.ts` 的算法
//! （正交投影 + 画家算法 + Mojang UV 布局）。

mod api;
mod mesh;
mod raster;
mod types;

pub(crate) use api::animation_phase_step;
pub use api::*;
pub use types::*;
