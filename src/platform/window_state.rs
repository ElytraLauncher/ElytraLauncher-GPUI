//! 主窗口几何持久化：位置/尺寸/最大化，供启动恢复与关闭保存。
//! 仅使用 GPUI 的 `WindowBounds`/`Bounds` 与 serde，三平台共用。

use std::fs;

use gpui_kit::*;
use serde::{Deserialize, Serialize};

const FILE_NAME: &str = "window-state.json";

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct WindowState {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

impl WindowState {
    pub(crate) fn bounds(self) -> Bounds<gpui_kit::Pixels> {
        Bounds {
            origin: point(px(self.x), px(self.y)),
            size: size(px(self.width), px(self.height)),
        }
    }
}

fn path() -> std::path::PathBuf {
    elytra_domain::util::config_dir().join(FILE_NAME)
}

pub(crate) fn load() -> Option<WindowState> {
    let text = fs::read_to_string(path()).ok()?;
    let state: WindowState = serde_json::from_str(&text).ok()?;
    (state.width > 0.0 && state.height > 0.0).then_some(state)
}

/// 关闭时保存；最大化时保留上次普通窗口尺寸/位置，只记录 maximized。
pub(crate) fn save(bounds: WindowBounds) {
    let mut state = load().unwrap_or(WindowState {
        x: 0.0,
        y: 0.0,
        width: 1008.0,
        height: 648.0,
        maximized: false,
    });
    match bounds {
        WindowBounds::Windowed(bounds) => {
            state.x = f32::from(bounds.origin.x);
            state.y = f32::from(bounds.origin.y);
            state.width = f32::from(bounds.size.width).max(900.0);
            state.height = f32::from(bounds.size.height).max(560.0);
            state.maximized = false;
        }
        WindowBounds::Maximized(bounds) => {
            if state.width <= 0.0 || state.height <= 0.0 {
                state.width = f32::from(bounds.size.width).max(900.0);
                state.height = f32::from(bounds.size.height).max(560.0);
                state.x = f32::from(bounds.origin.x);
                state.y = f32::from(bounds.origin.y);
            }
            state.maximized = true;
        }
        WindowBounds::Fullscreen(_) => {
            state.maximized = true;
        }
    }
    let Ok(json) = serde_json::to_vec_pretty(&state) else {
        return;
    };
    let path = path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, json).is_err() {
        return;
    }
    if fs::rename(&tmp, &path).is_err() {
        let _ = fs::remove_file(&path);
        let _ = fs::rename(&tmp, &path);
    }
}

/// 客户端装饰下的窗口角半径；Server 装饰由系统裁切，返回 0。
pub(crate) fn window_corner_radii(window: &Window, radius: Pixels) -> Corners<Pixels> {
    let Decorations::Client { tiling } = window.window_decorations() else {
        return Corners::default();
    };
    let corner = |rounded: bool| if rounded { radius } else { px(0.0) };
    Corners {
        top_left: corner(!tiling.top && !tiling.left),
        top_right: corner(!tiling.top && !tiling.right),
        bottom_left: corner(!tiling.bottom && !tiling.left),
        bottom_right: corner(!tiling.bottom && !tiling.right),
    }
}
