//! 下载器配置适配：GPUI Settings.download ↔ DownloaderConfig。

use crate::app::settings::Settings;
use elytra_domain::config::downloader::{DownloadSourceMode, DownloaderConfig};

/// 下载器配置；`game_dir` 覆盖 app 当前实例目录（domain 的 minecraft_dir）。
pub fn downloader_config_for(game_dir: &std::path::Path) -> DownloaderConfig {
    let mut config = downloader_config();
    config.minecraft_dir = game_dir.display().to_string();
    config
}

pub fn downloader_config() -> DownloaderConfig {
    let settings = Settings::load();
    DownloaderConfig {
        concurrency: settings.download.concurrency,
        max_speed: settings.download.max_speed_kb as u64 * 1024,
        game_source_mode: match settings.download.source_mode.as_str() {
            "official_only" => DownloadSourceMode::OfficialOnly,
            "mirror_only" => DownloadSourceMode::MirrorOnly,
            _ => DownloadSourceMode::Auto,
        },
        ..Default::default()
    }
}

/// 把 GPUI Settings 的下载设置同步到 domain 持久化与全局限速。
pub fn sync(game_dir: &std::path::Path) {
    let config = downloader_config_for(game_dir);
    let _ = elytra_domain::persist::save_downloader_config(&config);
    elytra_domain::downloader::fetcher::set_speed_limit(config.max_speed);
}
