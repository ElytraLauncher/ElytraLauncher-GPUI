//! 平台相关能力（单实例、窗口聚焦等）。

pub(crate) mod dialogs;
pub(crate) mod system;
#[cfg(windows)]
pub(crate) mod tray;
#[cfg(not(windows))]
#[path = "tray_unix.rs"]
pub(crate) mod tray;
pub(crate) mod window_state;
