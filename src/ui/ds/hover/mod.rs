//! Hover 统一入口：语义色由主题解析，背景过渡由状态表 + 动画驱动。
//! 组件不再直接写 `.hover(...)`，避免颜色散落和瞬间跳变。

mod root;
mod state;
mod style;

pub(crate) use root::{HoverRoot, animate, fx, root};
pub(crate) use state::{install, reset, reset_all, status, track};
pub(crate) use style::{HoverStyle, logo_bg, logo_fg, titlebar_fg_dim};
