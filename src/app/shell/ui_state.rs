//! Shell 层的窗口关闭、托盘与日志状态。

use std::time::Instant;

use gpui_kit::FocusHandle;

pub(crate) struct LogState {
    pub sys_log: Vec<String>,
    pub text: Option<String>,
    pub loading: bool,
}

pub(crate) struct WindowUiState {
    pub dialog_closing: Option<&'static str>,
    pub close_confirm_open: bool,
    pub close_remember: bool,
    pub allow_quit: bool,
    pub tray_available: bool,
    pub last_back: Option<Instant>,
    pub focus_handle: FocusHandle,
}
