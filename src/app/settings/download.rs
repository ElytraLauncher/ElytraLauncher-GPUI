//! 下载器配置适配：GPUI Settings.download ↔ DownloaderConfig。

use crate::app::settings::Settings;
use elytra_domain::config::downloader::{
    DownloadSourceMode, DownloaderConfig, JdkSourceMode, NetworkMode,
};

pub(crate) fn source_mode_value(mode: &str) -> DownloadSourceMode {
    match mode {
        "official_only" => DownloadSourceMode::OfficialOnly,
        "mirror_only" => DownloadSourceMode::MirrorOnly,
        _ => DownloadSourceMode::Auto,
    }
}

pub(crate) fn source_mode_label(mode: DownloadSourceMode) -> &'static str {
    match mode {
        DownloadSourceMode::OfficialOnly => "official_only",
        DownloadSourceMode::MirrorOnly => "mirror_only",
        DownloadSourceMode::Auto => "auto",
    }
}

pub(crate) fn jdk_mode_value(mode: &str) -> JdkSourceMode {
    match mode {
        "official_only" => JdkSourceMode::OfficialOnly,
        "mirror_only" => JdkSourceMode::MirrorOnly,
        _ => JdkSourceMode::Auto,
    }
}

pub(crate) fn jdk_mode_label(mode: JdkSourceMode) -> &'static str {
    match mode {
        JdkSourceMode::OfficialOnly => "official_only",
        JdkSourceMode::MirrorOnly => "mirror_only",
        JdkSourceMode::Auto => "auto",
    }
}

pub(crate) fn network_mode_value(mode: &str) -> NetworkMode {
    match mode {
        "system" => NetworkMode::System,
        "direct" => NetworkMode::Direct,
        _ => NetworkMode::Auto,
    }
}

pub(crate) fn network_mode_label(mode: NetworkMode) -> &'static str {
    match mode {
        NetworkMode::System => "system",
        NetworkMode::Direct => "direct",
        NetworkMode::Auto => "auto",
    }
}

/// 把 GPUI 下载设置写入领域配置，保留 `sources` / `minecraft_dir` 等非 UI 字段。
pub(crate) fn apply_downloader_settings(settings: &Settings, config: &mut DownloaderConfig) {
    config.concurrency = settings.download.concurrency;
    config.max_speed = u64::from(settings.download.max_speed_kb) * 1024;
    config.game_source_mode = source_mode_value(&settings.download.source_mode);
    config.community_source_mode = source_mode_value(&settings.download.community_mode);
    config.jdk_source_mode = jdk_mode_value(&settings.download.jdk_mode);
    config.network_mode = network_mode_value(&settings.download.network_mode);
    config.translate_display = settings.download.translate_mode.clone();
    config.show_release_only = settings.download.show_release_only;
}

/// 下载器配置；`game_dir` 覆盖 app 当前实例目录（domain 的 minecraft_dir）。
pub fn downloader_config_for(game_dir: &std::path::Path) -> DownloaderConfig {
    let mut config = downloader_config();
    config.minecraft_dir = elytra_domain::util::resolve_game_dir(game_dir)
        .display()
        .to_string();
    config
}

pub fn downloader_config() -> DownloaderConfig {
    let settings = Settings::load();
    let mut config = elytra_domain::persist::downloader_config();
    apply_downloader_settings(&settings, &mut config);
    config
}

/// 把 GPUI Settings 的下载设置同步到 domain 持久化与全局限速。
pub fn sync(game_dir: &std::path::Path) {
    let config = downloader_config_for(game_dir);
    let _ = elytra_domain::persist::save_downloader_config(&config);
    elytra_domain::downloader::fetcher::set_speed_limit(config.max_speed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_maps_modes_speed_and_concurrency() {
        let mut settings = Settings::default();
        settings.download.source_mode = "mirror_only".into();
        settings.download.community_mode = "official_only".into();
        settings.download.jdk_mode = "mirror_only".into();
        settings.download.network_mode = "direct".into();
        settings.download.concurrency = 12;
        settings.download.max_speed_kb = 256;

        let mut config = DownloaderConfig::default();
        apply_downloader_settings(&settings, &mut config);

        assert_eq!(config.game_source_mode, DownloadSourceMode::MirrorOnly);
        assert_eq!(
            config.community_source_mode,
            DownloadSourceMode::OfficialOnly
        );
        assert_eq!(config.jdk_source_mode, JdkSourceMode::MirrorOnly);
        assert_eq!(config.network_mode, NetworkMode::Direct);
        assert_eq!(config.concurrency, 12);
        assert_eq!(config.max_speed, 256 * 1024);
    }

    #[test]
    fn labels_round_trip_ui_values() {
        assert_eq!(
            source_mode_value("official_only"),
            DownloadSourceMode::OfficialOnly
        );
        assert_eq!(
            source_mode_value("mirror_only"),
            DownloadSourceMode::MirrorOnly
        );
        assert_eq!(source_mode_value("auto"), DownloadSourceMode::Auto);
        assert_eq!(
            source_mode_label(DownloadSourceMode::OfficialOnly),
            "official_only"
        );
        assert_eq!(
            source_mode_label(DownloadSourceMode::MirrorOnly),
            "mirror_only"
        );
        assert_eq!(source_mode_label(DownloadSourceMode::Auto), "auto");
        assert_eq!(jdk_mode_label(JdkSourceMode::MirrorOnly), "mirror_only");
        assert_eq!(network_mode_label(NetworkMode::Direct), "direct");
    }
}
