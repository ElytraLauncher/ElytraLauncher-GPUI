use serde::{Deserialize, Serialize};

use elytra_domain::jdk::model::JdkInfo;

use crate::mc::minecraft_languages_data;

use super::defaults::default_close_action;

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
        Self {
            window_title: String::new(),
            priority: "normal".into(),
            win_mode: "Default".into(),
            win_w: 1280,
            win_h: 720,
            game_lang: minecraft_languages_data::detect_system_language(),
            verify_ssl: true,
            mem_mode: "Auto".into(),
            mem_mb: 4096,
            min_mem: None,
            mem_optimize: false,
            jvm_args: "-XX:-OmitStackTraceInFastThrow\n-Djdk.lang.Process.allowAmbiguousCommands=True\n-Dfml.ignoreInvalidMinecraftCertificates=True\n-Dfml.ignorePatchDiscrepancies=True".into(),
            game_args: String::new(),
            gc: "TunedG1Gc".into(),
            disable_wrapper: false,
            disable_agent: false,
            high_gpu: true,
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
        let presets = vec![
            PresetServer {
                label: "LittleSkin".into(),
                value: "https://littleskin.cn/api/yggdrasil".into(),
            },
            PresetServer {
                label: "Ely.by".into(),
                value: "https://authserver.ely.by".into(),
            },
        ];
        Self {
            server: presets[0].value.clone(),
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
        Self {
            source_mode: "auto".into(),
            community_mode: "auto".into(),
            jdk_mode: "auto".into(),
            network_mode: "auto".into(),
            translate_mode: "auto".into(),
            show_release_only: true,
            concurrency: 64,
            max_speed_kb: 0,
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
        Self {
            nodes: vec![
                "https://etnode.zkitefly.eu.org/node1".into(),
                "https://etnode.zkitefly.eu.org/node2".into(),
            ],
            broadcast: String::new(),
            nickname: String::new(),
            allow_relay: false,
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
        Self {
            auto: true,
            path: None,
            scanned: Vec::new(),
        }
    }
}
