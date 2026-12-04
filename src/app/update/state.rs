use super::*;

#[derive(Debug, Clone)]
pub(crate) struct LauncherUpdateInfo {
    pub(crate) latest_version: String,
    pub(crate) update_available: bool,
    pub(crate) url: String,
}

#[derive(Debug, Clone)]
pub(crate) struct LauncherUpdateAsset {
    pub(crate) name: String,
    pub(crate) url: String,
    pub(crate) size: u64,
    pub(crate) platform: String,
    pub(crate) arch: String,
    pub(crate) kind: String,
    pub(crate) recommended: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct LauncherUpdatePlan {
    pub(crate) version: String,
    pub(crate) release_url: String,
    pub(crate) platform: String,
    pub(crate) download_dir: String,
    pub(crate) default_download_dir: String,
    pub(crate) assets: Vec<LauncherUpdateAsset>,
}

#[derive(Default)]
pub(crate) struct UpdateDownloadState {
    pub(crate) plan: Option<LauncherUpdatePlan>,
    pub(crate) plan_loading: bool,
    pub(crate) plan_error: Option<String>,
    pub(crate) open: bool,
    pub(crate) closing: bool,
    pub(crate) show_all_platforms: bool,
    pub(crate) selected_url: String,
    pub(crate) task_id: Option<String>,
    pub(crate) task: Option<ToolDlSnapshot>,
    pub(crate) polling: bool,
    pub(crate) poll_gen: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpdateState {
    Idle,
    Checking,
    Available,
    Latest,
    None,
    Error,
}
