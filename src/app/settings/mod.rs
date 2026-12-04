//! 设置持久化：写入统一配置目录 `Settings.toml` 的 `[gpui]` section。

pub(crate) mod appearance;
pub(crate) mod download;
pub(crate) mod jdk;
mod jdk_state;
mod store;
mod theme;
mod theme_state;
mod ui_state;
pub(crate) use jdk_state::JdkState;
pub(crate) use theme_state::ThemeState;
pub(crate) use ui_state::SettingsUiState;
mod auto_tasks;
mod config;
mod defaults;
mod directories;
mod preferences;

use std::path::Path;

use rust_i18n::t;
use serde::{Deserialize, Serialize};

use self::appearance::{CUSTOM_THEME_PREFIX, CustomTheme};
use self::auto_tasks::{from_domain_auto_tasks, split_args};
use self::defaults::{default_abort, default_close_action, default_true};

pub(crate) use self::auto_tasks::to_domain_auto_tasks;
pub(crate) use self::config::{
    DownloadConfig, ExternalConfig, GameDir, JdkConfig, LaunchConfig, OnlineConfig, PresetServer,
};
use crate::mc::minecraft_languages_data;
use crate::ui::theme::{Palette, ThemeKind, ThemeMode};
use elytra_domain::auth::external::{ExternalConfig as DomainExternalConfig, ExternalServer};
use elytra_domain::config::downloader::{DownloadSourceMode, JdkSourceMode, NetworkMode};
use elytra_domain::config::game_dirs as game_dirs_config;
use elytra_domain::config::online::OnlineConfig as DomainOnlineConfig;
use elytra_domain::constants::SECT_EXTERNAL;
use elytra_domain::downloader::fetcher;
use elytra_domain::game::community;
use elytra_domain::jdk::config as jdk_config;
use elytra_domain::jdk::model::{JdkOptions, JdkScanCache, JdkSelection};
use elytra_domain::launcher::auto_tasks::model::{
    AutoTaskAction as DomainAutoTaskAction, AutoTaskFailure, AutoTaskStep as DomainAutoTaskStep,
    AutoTasks as DomainAutoTasks, BackupScope as DomainBackupScope,
};
use elytra_domain::launcher::model::{
    GcType, LaunchOptions, MemoryMode, ProcessPriority, WindowSize,
};
use elytra_domain::persist;

/// 旧版持久化的默认目录哨兵名（展示层按语言映射）。
pub const DEFAULT_DIR_SENTINEL: &str = "\u{5f53}\u{524d}\u{6587}\u{4ef6}\u{5939}";

/// 自动任务步骤（id 为本地稳定标识，用于关联输入框实体）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoTaskStep {
    #[serde(default)]
    pub id: u64,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub action: AutoTaskAction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AutoTaskAction {
    BackupSaves { scope: BackupScope, keep: u32 },
    RecordMods,
    PackCrashLogs,
    Command { command: String, timeout_secs: u32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "scope", rename_all = "snake_case")]
pub enum BackupScope {
    All,
    Selected { worlds: Vec<String> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoTasks {
    #[serde(default)]
    pub pre_launch: Vec<AutoTaskStep>,
    #[serde(default)]
    pub on_crash: Vec<AutoTaskStep>,
    #[serde(default)]
    pub post_exit: Vec<AutoTaskStep>,
    #[serde(default = "default_abort")]
    pub pre_on_failure: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub settings_version: u32,
    #[serde(default = "default_true")]
    pub update_notifications: bool,
    pub locale: Option<String>,
    pub theme: Option<String>,
    #[serde(default)]
    pub theme_mode: Option<String>,
    #[serde(default)]
    pub custom_themes: Vec<CustomTheme>,
    #[serde(default)]
    pub game_dirs: Vec<GameDir>,
    #[serde(default)]
    pub active_dir: Option<String>,
    /// 启动页账号模式：premium / offline / external（默认正版，与 Tauri 一致）。
    #[serde(default)]
    pub auth_mode: Option<String>,
    #[serde(default)]
    pub jdk: JdkConfig,
    #[serde(default)]
    pub auto_tasks: AutoTasks,
    #[serde(default)]
    pub launch: LaunchConfig,
    #[serde(default)]
    pub external: ExternalConfig,
    #[serde(default)]
    pub download: DownloadConfig,
    #[serde(default)]
    pub online: OnlineConfig,
}

impl Settings {
    /// 从领域层共享配置读取启动器设置，写入统一 `Settings.toml` 的原生 section。
    fn to_launch_options(&self) -> LaunchOptions {
        let mut options = persist::launch_options();
        options.memory = if self.launch.mem_mode == "Auto" {
            MemoryMode::Auto
        } else {
            MemoryMode::Custom(self.launch.mem_mb)
        };
        options.min_memory = self.launch.min_mem;
        options.window_title = self.launch.window_title.clone();
        options.process_priority = match self.launch.priority.as_str() {
            "low" => ProcessPriority::Low,
            "high" => ProcessPriority::High,
            "realtime" => ProcessPriority::RealTime,
            _ => ProcessPriority::Normal,
        };
        options.window_size = if self.launch.win_mode == "Default" {
            WindowSize::Default
        } else {
            WindowSize::Custom(self.launch.win_w, self.launch.win_h)
        };
        options.disable_launch_wrapper = self.launch.disable_wrapper;
        options.disable_lwjgl_unsafe_agent = self.launch.disable_agent;
        options.pre_launch_memory_optimize = self.launch.mem_optimize;
        options.use_high_performance_gpu = self.launch.high_gpu;
        options.game_language =
            minecraft_languages_data::normalize_game_language(&self.launch.game_lang);
        options.verify_ssl = self.launch.verify_ssl;
        options.jvm_args = split_args(&self.launch.jvm_args);
        options.game_args = split_args(&self.launch.game_args);
        options.gc_type = match self.launch.gc.as_str() {
            "PreferZgc" => GcType::PreferZgc,
            "PreferGenerationalZgc" => GcType::PreferGenerationalZgc,
            "StandardG1Gc" => GcType::StandardG1Gc,
            "Custom" => GcType::Custom,
            _ => GcType::TunedG1Gc,
        };
        options.auto_tasks = to_domain_auto_tasks(&self.auto_tasks);
        options
    }

    pub fn locale(&self) -> &str {
        self.locale.as_deref().unwrap_or("zh-CN")
    }

    pub fn set_locale(&mut self, locale: &str) {
        self.locale = Some(locale.to_string());
    }

    // 目录管理方法见 directories.rs。
}
