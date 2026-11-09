//! 最小设置持久化：探针阶段落 exe 旁，正式化后改走配置目录。

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::theme::ThemeKind;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    pub locale: Option<String>,
    pub theme: Option<String>,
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
}
