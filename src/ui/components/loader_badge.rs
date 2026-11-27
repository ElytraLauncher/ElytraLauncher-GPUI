//! ModLoader 徽标与主题色：社区搜索列表与详情版本文件共用。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::components::badge::{Badge, BadgeStyle, BadgeTone, badge};
use crate::ui::theme::ThemeMode;

pub(crate) fn loader_color(name: &str, dark: bool) -> u32 {
    match (name.to_ascii_lowercase().as_str(), dark) {
        ("fabric", false) => 0xD97706FF,
        ("fabric", true) => 0xFBBF24FF,
        ("forge", false) => 0xDC2626FF,
        ("forge", true) => 0xF87171FF,
        ("neoforge", false) => 0x16A34AFF,
        ("neoforge", true) => 0x34D399FF,
        ("quilt", false) => 0x7C3AEDFF,
        ("quilt", true) => 0xC4B5FDFF,
        ("optifine", false) => 0x0284C7FF,
        ("optifine", true) => 0x38BDF8FF,
        ("iris", false) => 0x0EA5E9FF,
        ("iris", true) => 0x38BDF8FF,
        _ => 0x059669FF,
    }
}

pub(crate) fn loader_label(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub(crate) fn loader_badge(shell: &Shell, name: &str) -> AnyElement {
    let dark = shell.effective_theme_mode() == ThemeMode::Dark;
    badge(
        shell,
        Badge::new(name.to_string(), BadgeTone::Color(loader_color(name, dark)))
            .style(BadgeStyle::Tint)
            .tiny(),
    )
}
