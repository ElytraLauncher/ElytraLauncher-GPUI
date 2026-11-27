//! 版本清单与任务卡进度类型；完整安装交给领域 `spawn_download`。

use crate::app::settings::download;
use elytra_domain::game::version::manifest::fetch_version_list;
use elytra_domain::game::version::model::VersionManifest;

#[derive(Clone, Debug, Default)]
pub struct InstallStep {
    pub name: String,
    pub kind: Option<String>,
    pub status: String,
    pub progress: f32,
}

#[derive(Clone, Debug, Default)]
pub struct InstallProgress {
    pub done: u64,
    pub total: u64,
    pub current: String,
    /// 领域任务给出的总百分比；0 表示回退到 done/total。
    pub percent: f32,
    pub speed_bps: u64,
    pub eta_seconds: Option<u64>,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub steps: Vec<InstallStep>,
}

pub fn fetch_manifest() -> Result<VersionManifest, String> {
    let config = download::downloader_config();
    elytra_domain::util::block_on(fetch_version_list(&config)).map_err(|error| error.to_string())
}
