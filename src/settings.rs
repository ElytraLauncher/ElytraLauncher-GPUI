//! 最小设置持久化：探针阶段落 exe 旁，正式化后改走配置目录。

use std::path::Path;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::theme::ThemeKind;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameDir {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    pub locale: Option<String>,
    pub theme: Option<String>,
    #[serde(default)]
    pub game_dirs: Vec<GameDir>,
    #[serde(default)]
    pub active_dir: Option<String>,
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
            return Err("名称不能为空".into());
        }
        let idx = self
            .game_dirs
            .iter()
            .position(|d| d.path == path)
            .ok_or("文件夹不存在")?;
        if self
            .game_dirs
            .iter()
            .enumerate()
            .any(|(i, d)| i != idx && d.name == name)
        {
            return Err(format!("名称「{name}」已存在"));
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
