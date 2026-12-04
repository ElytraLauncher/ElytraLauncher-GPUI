//! 启动器更新的 UI 状态。

use super::{LauncherUpdateInfo, UpdateDownloadState, UpdateState};

pub(crate) struct UpdateUiState {
    pub state: UpdateState,
    pub info: Option<LauncherUpdateInfo>,
    pub error: Option<String>,
    pub download: UpdateDownloadState,
}
