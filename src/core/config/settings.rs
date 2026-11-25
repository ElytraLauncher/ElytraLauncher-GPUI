//! 最小设置持久化：探针阶段落 exe 旁，正式化后改走配置目录。

use crate::core::account::auth::ExternalAccount;
use std::path::Path;
use std::path::PathBuf;

use rust_i18n::t;
use serde::{Deserialize, Serialize};

use crate::core::jdk::JdkInfo;
use crate::ui::theme::{ThemeKind, ThemeMode};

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
}

impl Default for LaunchConfig {
    fn default() -> Self {
        Self {
            window_title: String::new(),
            priority: "normal".into(),
            win_mode: "Default".into(),
            win_w: 854,
            win_h: 480,
            game_lang: "auto".into(),
            verify_ssl: false,
            mem_mode: "Auto".into(),
            mem_mb: 4096,
            min_mem: None,
            mem_optimize: false,
            jvm_args: String::new(),
            game_args: String::new(),
            gc: "tuned_g1".into(),
            disable_wrapper: false,
            disable_agent: false,
            high_gpu: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PresetServer {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExternalConfig {
    pub server: String,
    pub presets: Vec<PresetServer>,
    #[serde(default)]
    pub accounts: Vec<ExternalAccount>,
    #[serde(default)]
    pub active: Option<usize>,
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

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    pub locale: Option<String>,
    pub theme: Option<String>,
    #[serde(default)]
    pub theme_mode: Option<String>,
    #[serde(default)]
    pub game_dirs: Vec<GameDir>,
    #[serde(default)]
    pub active_dir: Option<String>,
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

fn settings_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_default()
        .join("gpui-settings.toml")
}

impl Settings {
    pub fn load() -> Self {
        std::fs::read_to_string(settings_path())
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Ok(text) = toml::to_string_pretty(self) {
            let _ = std::fs::write(settings_path(), text);
        }
    }

    pub fn locale(&self) -> &str {
        self.locale.as_deref().unwrap_or("zh-CN")
    }

    pub fn set_locale(&mut self, locale: &str) {
        self.locale = Some(locale.to_string());
    }

    pub fn theme_kind(&self) -> ThemeKind {
        self.theme
            .as_deref()
            .map(ThemeKind::from_key)
            .unwrap_or(ThemeKind::Grass)
    }

    pub fn set_theme(&mut self, kind: ThemeKind) {
        self.theme = Some(kind.key().to_string());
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
            return Err(t!("errors.version.nameEmpty").to_string());
        }
        let idx = self
            .game_dirs
            .iter()
            .position(|d| d.path == path)
            .ok_or_else(|| t!("errors.version.folderMissing").to_string())?;
        if self
            .game_dirs
            .iter()
            .enumerate()
            .any(|(i, d)| i != idx && d.name == name)
        {
            return Err(t!("errors.version.nameExists", name = name.to_string()).to_string());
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
