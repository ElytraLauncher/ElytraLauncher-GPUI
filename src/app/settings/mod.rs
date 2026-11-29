//! 设置持久化：写入统一配置目录 `Settings.toml` 的 `[gpui]` section。

pub(crate) mod appearance;
pub(crate) mod download;
pub(crate) mod online;
mod preferences;
pub(crate) mod update;

use std::path::Path;

use rust_i18n::t;
use serde::{Deserialize, Serialize};

use self::appearance::{CUSTOM_THEME_PREFIX, CustomTheme};
use crate::tools::minecraft_languages_data;
use crate::ui::theme::{Palette, ThemeKind, ThemeMode};
use elytra_domain::auth::external::{ExternalConfig as DomainExternalConfig, ExternalServer};
use elytra_domain::config::downloader::{DownloadSourceMode, JdkSourceMode, NetworkMode};
use elytra_domain::config::game_dirs as game_dirs_config;
use elytra_domain::config::online::OnlineConfig as DomainOnlineConfig;
use elytra_domain::constants::SECT_EXTERNAL;
use elytra_domain::downloader::fetcher;
use elytra_domain::game::community;
use elytra_domain::jdk::config as jdk_config;
use elytra_domain::jdk::model::{JdkInfo, JdkOptions, JdkScanCache, JdkSelection};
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

fn default_close_action() -> String {
    "ask".into()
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

/// 自动任务步骤（id 为本地稳定标识，用于关联输入框实体）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoTaskStep {
    #[serde(default)]
    pub id: u64,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub action: AutoTaskAction,
}

fn default_true() -> bool {
    true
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

fn default_abort() -> String {
    "abort".into()
}

impl Default for AutoTasks {
    fn default() -> Self {
        Self {
            pre_launch: Vec::new(),
            on_crash: vec![AutoTaskStep {
                id: 0,
                enabled: true,
                action: AutoTaskAction::PackCrashLogs,
            }],
            post_exit: vec![AutoTaskStep {
                id: 0,
                enabled: true,
                action: AutoTaskAction::RecordMods,
            }],
            pre_on_failure: default_abort(),
        }
    }
}

impl AutoTasks {
    pub fn phase(&self, phase: usize) -> &[AutoTaskStep] {
        match phase {
            0 => &self.pre_launch,
            1 => &self.on_crash,
            _ => &self.post_exit,
        }
    }

    pub fn phase_mut(&mut self, phase: usize) -> &mut Vec<AutoTaskStep> {
        match phase {
            0 => &mut self.pre_launch,
            1 => &mut self.on_crash,
            _ => &mut self.post_exit,
        }
    }
}

fn split_args(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

fn to_domain_steps(steps: &[AutoTaskStep]) -> Vec<DomainAutoTaskStep> {
    steps
        .iter()
        .map(|step| DomainAutoTaskStep {
            enabled: step.enabled,
            action: match &step.action {
                AutoTaskAction::BackupSaves { scope, keep } => DomainAutoTaskAction::BackupSaves {
                    scope: match scope {
                        BackupScope::All => DomainBackupScope::All,
                        BackupScope::Selected { worlds } => DomainBackupScope::Selected {
                            worlds: worlds.clone(),
                        },
                    },
                    keep: *keep,
                },
                AutoTaskAction::RecordMods => DomainAutoTaskAction::RecordMods,
                AutoTaskAction::PackCrashLogs => DomainAutoTaskAction::PackCrashLogs,
                AutoTaskAction::Command {
                    command,
                    timeout_secs,
                } => DomainAutoTaskAction::Command {
                    command: command.clone(),
                    timeout_secs: *timeout_secs,
                },
            },
        })
        .collect()
}

fn from_domain_steps(steps: &[DomainAutoTaskStep], next_id: &mut u64) -> Vec<AutoTaskStep> {
    steps
        .iter()
        .map(|step| {
            *next_id += 1;
            AutoTaskStep {
                id: *next_id,
                enabled: step.enabled,
                action: match &step.action {
                    DomainAutoTaskAction::BackupSaves { scope, keep } => {
                        AutoTaskAction::BackupSaves {
                            scope: match scope {
                                DomainBackupScope::All => BackupScope::All,
                                DomainBackupScope::Selected { worlds } => BackupScope::Selected {
                                    worlds: worlds.clone(),
                                },
                            },
                            keep: *keep,
                        }
                    }
                    DomainAutoTaskAction::RecordMods => AutoTaskAction::RecordMods,
                    DomainAutoTaskAction::PackCrashLogs => AutoTaskAction::PackCrashLogs,
                    DomainAutoTaskAction::Command {
                        command,
                        timeout_secs,
                    } => AutoTaskAction::Command {
                        command: command.clone(),
                        timeout_secs: *timeout_secs,
                    },
                },
            }
        })
        .collect()
}

pub(crate) fn to_domain_auto_tasks(tasks: &AutoTasks) -> DomainAutoTasks {
    DomainAutoTasks {
        pre_launch: to_domain_steps(&tasks.pre_launch),
        on_crash: to_domain_steps(&tasks.on_crash),
        post_exit: to_domain_steps(&tasks.post_exit),
        pre_on_failure: if tasks.pre_on_failure == "continue" {
            AutoTaskFailure::Continue
        } else {
            AutoTaskFailure::Abort
        },
    }
}

fn from_domain_auto_tasks(tasks: &DomainAutoTasks) -> AutoTasks {
    let mut next_id = 0;
    AutoTasks {
        pre_launch: from_domain_steps(&tasks.pre_launch, &mut next_id),
        on_crash: from_domain_steps(&tasks.on_crash, &mut next_id),
        post_exit: from_domain_steps(&tasks.post_exit, &mut next_id),
        pre_on_failure: match tasks.pre_on_failure {
            AutoTaskFailure::Continue => "continue".into(),
            AutoTaskFailure::Abort => "abort".into(),
        },
    }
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
    fn load_ui(&mut self) {
        self.settings_version = persist::read::<u32>("settings_version").unwrap_or(1);
        self.update_notifications = persist::read::<bool>("update_notifications").unwrap_or(true);
        self.locale = persist::read::<String>("locale").ok();
        self.theme = persist::read::<String>("theme").ok();
        self.theme_mode = persist::read::<String>("theme_mode").ok();
        self.custom_themes = persist::read::<Vec<CustomTheme>>("custom_themes").unwrap_or_default();
        if let Some(id) = self.custom_theme_id().map(str::to_owned)
            && self.custom_theme(&id).is_none()
        {
            self.theme = None;
        }
        self.auth_mode = persist::read::<String>("auth_mode").ok();
        self.launch.close_action =
            persist::read::<String>("close_action").unwrap_or_else(|_| default_close_action());
    }

    pub fn load() -> Self {
        let mut settings = Self::default();
        settings.load_ui();
        settings.import_domain();
        settings.settings_version = 1;
        if let Ok(server) = persist::read::<String>("external_server")
            && !server.is_empty()
        {
            settings.external.server = server;
        }
        let normalized =
            minecraft_languages_data::normalize_game_language(&settings.launch.game_lang);
        if normalized != settings.launch.game_lang {
            settings.launch.game_lang = normalized;
            settings.save();
        }
        if !matches!(
            settings.launch.close_action.as_str(),
            "ask" | "tray" | "exit"
        ) {
            settings.launch.close_action = "ask".into();
            settings.save();
        }
        let priority = match settings.launch.priority.as_str() {
            "Low" | "low" => "low",
            "High" | "high" => "high",
            "RealTime" | "realtime" => "realtime",
            _ => "normal",
        };
        if settings.launch.priority != priority {
            settings.launch.priority = priority.into();
            settings.save();
        }
        let win_mode = if settings.launch.win_mode.eq_ignore_ascii_case("custom") {
            "Custom"
        } else {
            "Default"
        };
        if settings.launch.win_mode != win_mode {
            settings.launch.win_mode = win_mode.into();
            settings.save();
        }
        let mem_mode = if settings.launch.mem_mode.eq_ignore_ascii_case("custom") {
            "Custom"
        } else {
            "Auto"
        };
        if settings.launch.mem_mode != mem_mode {
            settings.launch.mem_mode = mem_mode.into();
            settings.save();
        }
        let normalized_gc = match settings.launch.gc.as_str() {
            "prefer_zgc" | "zgc" => "PreferZgc",
            "prefer_gen_zgc" | "generation_zgc" => "PreferGenerationalZgc",
            "standard_g1" | "g1" => "StandardG1Gc",
            "custom" => "Custom",
            _ => "TunedG1Gc",
        };
        if settings.launch.gc != normalized_gc {
            settings.launch.gc = normalized_gc.into();
            settings.save();
        }
        let normalize_mode = |mode: &str| -> String {
            match mode {
                "officialOnly" | "official_only" => "official_only".into(),
                "mirrorOnly" | "mirror_only" => "mirror_only".into(),
                _ => "auto".into(),
            }
        };
        let game_mode = normalize_mode(&settings.download.source_mode);
        let community_mode = normalize_mode(&settings.download.community_mode);
        let jdk_mode = normalize_mode(&settings.download.jdk_mode);
        if game_mode != settings.download.source_mode
            || community_mode != settings.download.community_mode
            || jdk_mode != settings.download.jdk_mode
        {
            settings.download.source_mode = game_mode;
            settings.download.community_mode = community_mode;
            settings.download.jdk_mode = jdk_mode;
            settings.save();
        }
        settings.download.concurrency = settings.download.concurrency.clamp(1, 256);
        if !matches!(settings.download.translate_mode.as_str(), "zh" | "en") {
            settings.download.translate_mode = "zh".into();
            settings.save();
        }
        if settings.external.presets.is_empty() {
            let external = DomainExternalConfig::load();
            settings.external.presets = external
                .servers
                .into_iter()
                .map(|server| PresetServer {
                    label: server.label,
                    value: server.value,
                })
                .collect();
            if settings.external.server.is_empty() {
                settings.external.server = settings
                    .external
                    .presets
                    .first()
                    .map(|server| server.value.clone())
                    .unwrap_or_default();
            }
            settings.save();
        }
        if !settings.download.curseforge_key.is_empty() {
            let key = settings.download.curseforge_key.clone();
            if community::set_curseforge_key(&key).is_ok() {
                settings.download.curseforge_key.clear();
                settings.save();
            }
        }
        settings
    }

    /// 从领域层共享配置读取启动器设置，写入统一 `Settings.toml` 的原生 section。
    fn import_domain(&mut self) {
        // 旧版把目录列表写在领域层配置里，首次迁移时带过来，避免只留下默认目录。
        if self.game_dirs.is_empty() {
            let dirs = game_dirs_config::read_dirs();
            if !dirs.is_empty() {
                let active = game_dirs_config::active_dir();
                self.game_dirs = dirs
                    .into_iter()
                    .map(|dir| GameDir {
                        name: dir.name,
                        path: dir.path,
                    })
                    .collect();
                if !active.path.is_empty() {
                    self.active_dir = Some(active.path);
                }
            }
        }

        let launch = persist::launch_options();
        self.launch.window_title = launch.window_title;
        self.launch.priority = match launch.process_priority {
            ProcessPriority::Low => "low",
            ProcessPriority::Normal => "normal",
            ProcessPriority::High => "high",
            ProcessPriority::RealTime => "realtime",
        }
        .into();
        match launch.window_size {
            WindowSize::Default => self.launch.win_mode = "Default".into(),
            WindowSize::Custom(width, height) => {
                self.launch.win_mode = "Custom".into();
                self.launch.win_w = width;
                self.launch.win_h = height;
            }
        }
        self.launch.game_lang =
            minecraft_languages_data::normalize_game_language(&launch.game_language);
        self.launch.verify_ssl = launch.verify_ssl;
        match launch.memory {
            MemoryMode::Auto => self.launch.mem_mode = "Auto".into(),
            MemoryMode::Custom(max) => {
                self.launch.mem_mode = "Custom".into();
                self.launch.mem_mb = max;
            }
        }
        self.launch.min_mem = launch.min_memory;
        self.launch.mem_optimize = launch.pre_launch_memory_optimize;
        self.launch.jvm_args = launch.jvm_args.join("\n");
        self.launch.game_args = launch.game_args.join("\n");
        self.launch.gc = match launch.gc_type {
            GcType::PreferZgc => "PreferZgc",
            GcType::PreferGenerationalZgc => "PreferGenerationalZgc",
            GcType::StandardG1Gc => "StandardG1Gc",
            GcType::TunedG1Gc => "TunedG1Gc",
            GcType::Custom => "Custom",
        }
        .into();
        self.launch.disable_wrapper = launch.disable_launch_wrapper;
        self.launch.disable_agent = launch.disable_lwjgl_unsafe_agent;
        self.launch.high_gpu = launch.use_high_performance_gpu;
        self.auto_tasks = from_domain_auto_tasks(&launch.auto_tasks);

        let download = persist::downloader_config();
        self.download.source_mode = match download.game_source_mode {
            DownloadSourceMode::OfficialOnly => "official_only",
            DownloadSourceMode::MirrorOnly => "mirror_only",
            DownloadSourceMode::Auto => "auto",
        }
        .into();
        self.download.community_mode = match download.community_source_mode {
            DownloadSourceMode::OfficialOnly => "official_only",
            DownloadSourceMode::MirrorOnly => "mirror_only",
            DownloadSourceMode::Auto => "auto",
        }
        .into();
        self.download.jdk_mode = match download.jdk_source_mode {
            JdkSourceMode::OfficialOnly => "official_only",
            JdkSourceMode::MirrorOnly => "mirror_only",
            JdkSourceMode::Auto => "auto",
        }
        .into();
        self.download.network_mode = match download.network_mode {
            NetworkMode::System => "system",
            NetworkMode::Direct => "direct",
            NetworkMode::Auto => "auto",
        }
        .into();
        self.download.translate_mode = download.translate_display;
        self.download.show_release_only = download.show_release_only;
        self.download.concurrency = download.concurrency;
        self.download.max_speed_kb = (download.max_speed / 1024) as u32;

        let online = persist::online_config();
        self.online.nodes = online.public_nodes;
        self.online.broadcast = online.advertise_motd.unwrap_or_default();
        self.online.nickname = online.nickname.unwrap_or_default();
        self.online.allow_relay = online.allow_relay;

        let external = DomainExternalConfig::load();
        self.external.presets = external
            .servers
            .into_iter()
            .map(|server| PresetServer {
                label: server.label,
                value: server.value,
            })
            .collect();
        self.external.server = self
            .external
            .presets
            .first()
            .map(|server| server.value.clone())
            .unwrap_or_default();

        let jdk = jdk_config::read();
        match jdk.selection {
            JdkSelection::Auto => {
                self.jdk.auto = true;
                self.jdk.path = None;
            }
            JdkSelection::Manual { path } => {
                self.jdk.auto = false;
                self.jdk.path = Some(path);
            }
        }
        self.jdk.scanned = jdk_config::read_cache().jdks;
    }

    fn save_ui(&self) {
        let _ = persist::save("settings_version", &1u32);
        let _ = persist::save("update_notifications", &self.update_notifications);
        for (key, value) in [
            ("locale", &self.locale),
            ("theme", &self.theme),
            ("theme_mode", &self.theme_mode),
            ("auth_mode", &self.auth_mode),
        ] {
            if let Some(value) = value {
                let _ = persist::save(key, value);
            } else {
                let _ = persist::remove(key);
            }
        }
        if self.custom_themes.is_empty() {
            let _ = persist::remove("custom_themes");
        } else {
            let _ = persist::save("custom_themes", &self.custom_themes);
        }
        let _ = persist::save("external_server", &self.external.server);
        let _ = persist::save("close_action", &self.launch.close_action);
    }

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

    fn save_domain(&self) {
        let dirs = self
            .game_dirs
            .iter()
            .map(|dir| game_dirs_config::GameDir {
                name: dir.name.clone(),
                path: dir.path.clone(),
            })
            .collect();
        let _ = game_dirs_config::save_dirs(dirs);

        let mut download = persist::downloader_config();
        download.concurrency = self.download.concurrency;
        download.max_speed = u64::from(self.download.max_speed_kb) * 1024;
        download.game_source_mode = match self.download.source_mode.as_str() {
            "official_only" => DownloadSourceMode::OfficialOnly,
            "mirror_only" => DownloadSourceMode::MirrorOnly,
            _ => DownloadSourceMode::Auto,
        };
        download.community_source_mode = match self.download.community_mode.as_str() {
            "official_only" => DownloadSourceMode::OfficialOnly,
            "mirror_only" => DownloadSourceMode::MirrorOnly,
            _ => DownloadSourceMode::Auto,
        };
        download.jdk_source_mode = match self.download.jdk_mode.as_str() {
            "official_only" => JdkSourceMode::OfficialOnly,
            "mirror_only" => JdkSourceMode::MirrorOnly,
            _ => JdkSourceMode::Auto,
        };
        download.network_mode = match self.download.network_mode.as_str() {
            "system" => NetworkMode::System,
            "direct" => NetworkMode::Direct,
            _ => NetworkMode::Auto,
        };
        download.translate_display = self.download.translate_mode.clone();
        download.show_release_only = self.download.show_release_only;
        if let Some(active) = self.active_dir.as_ref().filter(|path| !path.is_empty()) {
            download.minecraft_dir = active.clone();
        }
        let _ = persist::save_downloader_config(&download);
        fetcher::set_speed_limit(download.max_speed);

        let _ = persist::save_online_config(&DomainOnlineConfig {
            public_nodes: self.online.nodes.clone(),
            advertise_motd: Some(self.online.broadcast.trim().to_string())
                .filter(|text| !text.is_empty()),
            nickname: Some(self.online.nickname.trim().to_string()).filter(|text| !text.is_empty()),
            allow_relay: self.online.allow_relay,
        });

        let selection = if self.jdk.auto {
            JdkSelection::Auto
        } else {
            JdkSelection::Manual {
                path: self.jdk.path.clone().unwrap_or_default(),
            }
        };
        let _ = jdk_config::save(&JdkOptions { selection });
        let _ = jdk_config::save_cache(&JdkScanCache {
            jdks: self.jdk.scanned.clone(),
        });

        let external = DomainExternalConfig {
            servers: self
                .external
                .presets
                .iter()
                .map(|server| ExternalServer {
                    label: server.label.clone(),
                    value: server.value.clone(),
                })
                .collect(),
        };
        let _ = persist::save(SECT_EXTERNAL, &external);

        let _ = persist::save_launch_options(&self.to_launch_options());
    }

    pub fn save(&self) {
        self.save_ui();
        self.save_domain();
    }

    pub fn locale(&self) -> &str {
        self.locale.as_deref().unwrap_or("zh-CN")
    }

    pub fn set_locale(&mut self, locale: &str) {
        self.locale = Some(locale.to_string());
    }

    pub fn theme_kind(&self) -> ThemeKind {
        if let Some(theme) = self.custom_theme_id().and_then(|id| self.custom_theme(id)) {
            return theme.kind();
        }
        self.theme
            .as_deref()
            .map(ThemeKind::from_key)
            .unwrap_or(ThemeKind::Grass)
    }

    pub fn theme_palette(&self, mode: ThemeMode) -> Palette {
        if let Some(theme) = self.custom_theme_id().and_then(|id| self.custom_theme(id)) {
            return theme.palette(mode);
        }
        *self.theme_kind().palette(mode)
    }

    pub fn set_theme(&mut self, kind: ThemeKind) {
        self.theme = Some(kind.key().to_string());
    }

    pub fn custom_theme_id(&self) -> Option<&str> {
        self.theme
            .as_deref()
            .filter(|id| id.starts_with(CUSTOM_THEME_PREFIX))
    }

    pub fn custom_theme(&self, id: &str) -> Option<&CustomTheme> {
        self.custom_themes.iter().find(|theme| theme.id == id)
    }

    pub fn set_custom_theme(&mut self, id: &str) {
        self.theme = Some(id.to_string());
    }

    pub fn next_custom_theme_id(&self) -> String {
        let mut n = self
            .custom_themes
            .iter()
            .filter_map(|theme| theme.id.strip_prefix(CUSTOM_THEME_PREFIX))
            .filter_map(|suffix| suffix.parse::<usize>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        loop {
            let id = format!("{CUSTOM_THEME_PREFIX}{n}");
            if self.custom_theme(&id).is_none() {
                return id;
            }
            n += 1;
        }
    }

    /// 新建或覆盖同 id 外观；调用方负责切换当前主题并持久化。
    pub fn upsert_custom_theme(&mut self, theme: CustomTheme) {
        match self
            .custom_themes
            .iter_mut()
            .find(|existing| existing.id == theme.id)
        {
            Some(existing) => *existing = theme,
            None => self.custom_themes.push(theme),
        }
    }

    /// 删除自定义外观；若当前正在使用则回退草方块绿。
    pub fn remove_custom_theme(&mut self, id: &str) -> bool {
        let Some(index) = self.custom_themes.iter().position(|theme| theme.id == id) else {
            return false;
        };
        self.custom_themes.remove(index);
        if self.custom_theme_id() == Some(id) {
            self.set_theme(ThemeKind::Grass);
        }
        true
    }

    pub fn theme_mode(&self) -> ThemeMode {
        self.theme_mode
            .as_deref()
            .map(ThemeMode::from_key)
            .unwrap_or(ThemeMode::Light)
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.theme_mode = Some(mode.key().to_string());
    }

    /// 目录列表为空或当前路径未登记时补一条，名称取目录名。
    pub fn ensure_dir(&mut self, path: &str) {
        if self.game_dirs.iter().any(|d| d.path == path) {
            return;
        }
        let name = Path::new(path)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());
        self.game_dirs.push(GameDir {
            name,
            path: path.to_string(),
        });
        if self.active_dir.is_none() {
            self.active_dir = Some(path.to_string());
        }
    }

    /// 追加游戏目录（不替换现有列表）；名称与路径都必须唯一。
    pub fn add_dir(&mut self, name: &str, path: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(t!("errors.input.nameEmpty").to_string());
        }
        if self.game_dirs.iter().any(|d| d.name == name) {
            return Err(t!("errors.gamedirs.nameExists", name = name).to_string());
        }
        if self.game_dirs.iter().any(|d| d.path == path) {
            return Err(t!("errors.gamedirs.pathDuplicated").to_string());
        }
        self.game_dirs.push(GameDir {
            name: name.to_string(),
            path: path.to_string(),
        });
        Ok(())
    }

    /// 记录当前激活目录（重启后恢复）；调用方负责保存。
    pub fn activate_dir(&mut self, path: &str) {
        self.active_dir = Some(path.to_string());
    }

    pub fn dir_name_of(&self, path: &str) -> Option<&str> {
        self.game_dirs
            .iter()
            .find(|d| d.path == path)
            .map(|d| d.name.as_str())
    }

    /// 只改显示名，不动磁盘目录。
    pub fn rename_dir(&mut self, path: &str, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(t!("errors.input.nameEmpty").to_string());
        }
        let idx = self
            .game_dirs
            .iter()
            .position(|d| d.path == path)
            .ok_or_else(|| t!("errors.gamedirs.dirMissing").to_string())?;
        if self
            .game_dirs
            .iter()
            .enumerate()
            .any(|(i, d)| i != idx && d.name == name)
        {
            return Err(t!("errors.gamedirs.nameExists", name = name).to_string());
        }
        self.game_dirs[idx].name = name.to_string();
        Ok(())
    }

    /// 从配置移除目录（不删磁盘文件），返回是否还有剩余目录。
    pub fn remove_dir(&mut self, path: &str) {
        self.game_dirs.retain(|d| d.path != path);
        if self.active_dir.as_deref() == Some(path) {
            self.active_dir = self.game_dirs.first().map(|d| d.path.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Settings;

    #[test]
    fn add_dir_appends_instead_of_replacing() {
        let mut settings = Settings::default();
        settings.add_dir("first", "dir-one").unwrap();
        settings.add_dir("second", "dir-two").unwrap();
        assert_eq!(settings.game_dirs.len(), 2);
        assert_eq!(settings.game_dirs[0].name, "first");
        assert_eq!(settings.game_dirs[1].name, "second");
    }

    #[test]
    fn add_dir_rejects_duplicate_name_or_path() {
        let mut settings = Settings::default();
        settings.add_dir("first", "dir-one").unwrap();
        assert!(settings.add_dir("first", "dir-two").is_err());
        assert!(settings.add_dir("second", "dir-one").is_err());
        assert_eq!(settings.game_dirs.len(), 1);
    }

    #[test]
    fn activate_dir_points_at_selected_folder() {
        let mut settings = Settings::default();
        settings.add_dir("first", "dir-one").unwrap();
        settings.add_dir("second", "dir-two").unwrap();
        settings.activate_dir("dir-two");
        assert_eq!(settings.active_dir.as_deref(), Some("dir-two"));
    }
}
