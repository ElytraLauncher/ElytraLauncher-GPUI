use serde::{Deserialize, Serialize};

use elytra_domain::config::downloader::DownloaderConfig;
use elytra_domain::jdk::model::{JdkInfo, JdkOptions, JdkSelection};
use elytra_domain::launcher::model::{
    GcType, LaunchOptions, MemoryMode, ProcessPriority, WindowSize,
};

use crate::mc::minecraft_languages_data;

use super::defaults::default_close_action;
use super::download::{jdk_mode_label, network_mode_label, source_mode_label};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameDir {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchConfig {
    pub window_title: String,
    pub priority: String,
    pub win_mode: String,
    pub win_w: u32,
    pub win_h: u32,
    pub game_lang: String,
    pub verify_ssl: bool,
    pub mem_mode: String,
    pub mem_mb: u32,
    pub min_mem: Option<u32>,
    pub mem_optimize: bool,
    pub jvm_args: String,
    pub game_args: String,
    pub gc: String,
    pub disable_wrapper: bool,
    pub disable_agent: bool,
    pub high_gpu: bool,
    #[serde(default = "default_close_action")]
    pub close_action: String,
}

impl Default for LaunchConfig {
    fn default() -> Self {
        let launch = LaunchOptions::default();
        let priority = match launch.process_priority {
            ProcessPriority::Low => "low",
            ProcessPriority::Normal => "normal",
            ProcessPriority::High => "high",
            ProcessPriority::RealTime => "realtime",
        };
        let (win_mode, win_w, win_h) = match launch.window_size {
            WindowSize::Default => ("Default", 1280, 720),
            WindowSize::Custom(width, height) => ("Custom", width, height),
        };
        let (mem_mode, mem_mb) = match launch.memory {
            MemoryMode::Auto => ("Auto", 4096),
            MemoryMode::Custom(max) => ("Custom", max),
        };
        let gc = match launch.gc_type {
            GcType::PreferZgc => "PreferZgc",
            GcType::PreferGenerationalZgc => "PreferGenerationalZgc",
            GcType::StandardG1Gc => "StandardG1Gc",
            GcType::TunedG1Gc => "TunedG1Gc",
            GcType::Parallel => "parallel",
            GcType::Serial => "serial",
            GcType::Custom => "Custom",
        };
        Self {
            window_title: launch.window_title,
            priority: priority.into(),
            win_mode: win_mode.into(),
            win_w,
            win_h,
            game_lang: minecraft_languages_data::normalize_game_language(&launch.game_language),
            verify_ssl: launch.verify_ssl,
            mem_mode: mem_mode.into(),
            mem_mb,
            min_mem: launch.min_memory,
            mem_optimize: launch.pre_launch_memory_optimize,
            jvm_args: launch.jvm_args.join("\n"),
            game_args: launch.game_args.join("\n"),
            gc: gc.into(),
            disable_wrapper: launch.disable_launch_wrapper,
            disable_agent: launch.disable_lwjgl_unsafe_agent,
            high_gpu: launch.use_high_performance_gpu,
            close_action: default_close_action(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PresetServer {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalConfig {
    pub server: String,
    pub presets: Vec<PresetServer>,
}

impl Default for ExternalConfig {
    fn default() -> Self {
        let presets: Vec<PresetServer> = elytra_domain::auth::external::default_external_servers()
            .into_iter()
            .map(|server| PresetServer {
                label: server.label,
                value: server.value,
            })
            .collect();
        Self {
            server: presets
                .first()
                .map(|server| server.value.clone())
                .unwrap_or_default(),
            presets,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadConfig {
    pub source_mode: String,
    pub community_mode: String,
    pub jdk_mode: String,
    pub network_mode: String,
    pub translate_mode: String,
    pub show_release_only: bool,
    pub concurrency: u32,
    pub max_speed_kb: u32,
    pub curseforge_key: String,
}

impl Default for DownloadConfig {
    fn default() -> Self {
        let download = DownloaderConfig::default();
        Self {
            source_mode: source_mode_label(download.game_source_mode).into(),
            community_mode: source_mode_label(download.community_source_mode).into(),
            jdk_mode: jdk_mode_label(download.jdk_source_mode).into(),
            network_mode: network_mode_label(download.network_mode).into(),
            translate_mode: download.translate_display,
            show_release_only: download.show_release_only,
            concurrency: download.concurrency,
            max_speed_kb: (download.max_speed / 1024) as u32,
            curseforge_key: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineConfig {
    pub nodes: Vec<String>,
    pub broadcast: String,
    pub nickname: String,
    pub allow_relay: bool,
}

impl Default for OnlineConfig {
    fn default() -> Self {
        let online = elytra_domain::config::online::OnlineConfig::with_defaults();
        Self {
            nodes: online.public_nodes,
            broadcast: online.advertise_motd.unwrap_or_default(),
            nickname: online.nickname.unwrap_or_default(),
            allow_relay: online.allow_relay,
        }
    }
}

/// JDK 选择与扫描缓存（自动/手动 + 上次扫描结果）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JdkConfig {
    pub auto: bool,
    pub path: Option<String>,
    #[serde(default)]
    pub scanned: Vec<JdkInfo>,
}

impl Default for JdkConfig {
    fn default() -> Self {
        let options = JdkOptions::default();
        let (auto, path) = match options.selection {
            JdkSelection::Auto => (true, None),
            JdkSelection::Manual { path } => (false, Some(path)),
        };
        Self {
            auto,
            path,
            scanned: Vec::new(),
        }
    }
}
