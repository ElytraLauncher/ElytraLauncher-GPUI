//! 下载器配置适配：GPUI Settings.download ↔ DownloaderConfig。

use crate::core::config::download::{DownloadSourceMode, DownloaderConfig};
use crate::core::config::settings::Settings;

pub fn downloader_config() -> DownloaderConfig {
    let settings = Settings::load();
    let mut config = DownloaderConfig::default();
    config.concurrency = settings.download.concurrency;
    config.max_speed = settings.download.max_speed_kb as u64 * 1024;
    config.game_source_mode = match settings.download.source_mode.as_str() {
        "official_only" => DownloadSourceMode::OfficialOnly,
        "mirror_only" => DownloadSourceMode::MirrorOnly,
        _ => DownloadSourceMode::Auto,
    };
    config
}

pub fn save_downloader_config(config: &DownloaderConfig) {
    let mut settings = Settings::load();
    settings.download.concurrency = config.concurrency;
    settings.download.max_speed_kb = (config.max_speed / 1024) as u32;
    settings.download.source_mode = match config.game_source_mode {
        DownloadSourceMode::OfficialOnly => "official_only".into(),
        DownloadSourceMode::MirrorOnly => "mirror_only".into(),
        DownloadSourceMode::Auto => "auto".into(),
    };
    settings.save();
}
