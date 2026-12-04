use crate::ui::ds::button::Button as DsButton;
use crate::ui::ds::divider::Divider;
use crate::ui::ds::hover::{self, HoverRoot};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::icon_button::{IconButton, IconButtonTone};
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::surface::{Surface, page_container};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::ds::transition;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::model::versions::{VersionEntry, version_icon};
use crate::app::{Nav, Shell};
use crate::ui::components::community_file_row::{CommunityFileRowSpec, community_file_row};
use crate::ui::components::list_row::{ResourceRow, resource_row};
use crate::ui::components::nav::{NavColumn, NavItemSpec, nav_column, nav_item_spec};
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::ds::feedback::loading_line;
use crate::ui::ds::state::{EmptyState, empty_state};
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::format::{fmt_size, fmt_unix};
use crate::ui::theme::{font, radius, size, spacing};

mod detail;
mod launch;
mod settings;

mod settings_tabs;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DetailTab {
    Mods,
    Upgrade,
    Saves,
    Resourcepacks,
    Shaderpacks,
    Datapacks,
    Server,
    LaunchOptions,
    AutoTasks,
    Misc,
    Logs,
    Export,
}

/// 启动页右侧版本卡的精简资源 tab；完整 12 项只在实例设置页出现。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LaunchTab {
    Saves,
    Mods,
    Resourcepacks,
    Datapacks,
    Shaderpacks,
}

impl LaunchTab {
    /// 可见 tab（顺序对齐旧版：存档 → 光影 → 资源包 → 数据包 → Mod）。
    pub(crate) fn available(version: &VersionEntry) -> Vec<LaunchTab> {
        let mut tabs = vec![
            LaunchTab::Saves,
            LaunchTab::Shaderpacks,
            LaunchTab::Resourcepacks,
        ];
        if version.supports_datapacks() {
            tabs.push(LaunchTab::Datapacks);
        }
        if version.is_mod_loader() {
            tabs.push(LaunchTab::Mods);
        }
        tabs
    }

    pub(crate) fn icon(self) -> IconName {
        match self {
            LaunchTab::Saves => IconName::Map,
            LaunchTab::Mods => IconName::Puzzle,
            LaunchTab::Resourcepacks => IconName::Palette,
            LaunchTab::Datapacks => IconName::Database,
            LaunchTab::Shaderpacks => IconName::Sun,
        }
    }

    pub(crate) fn dir_name(self) -> &'static str {
        match self {
            LaunchTab::Saves => "saves",
            LaunchTab::Mods => "mods",
            LaunchTab::Resourcepacks => "resourcepacks",
            LaunchTab::Datapacks => "datapacks",
            LaunchTab::Shaderpacks => "shaderpacks",
        }
    }

    pub(crate) fn empty(self) -> String {
        match self {
            LaunchTab::Saves => t!("launch.version.emptyWorlds").to_string(),
            LaunchTab::Mods => t!("launch.version.emptyMods").to_string(),
            LaunchTab::Resourcepacks => t!("launch.version.emptyResourcepacks").to_string(),
            LaunchTab::Datapacks => t!("launch.version.emptyDatapacks").to_string(),
            LaunchTab::Shaderpacks => t!("launch.version.emptyShaderpacks").to_string(),
        }
    }
}

impl DetailTab {
    fn all() -> [DetailTab; 12] {
        [
            DetailTab::Mods,
            DetailTab::Upgrade,
            DetailTab::Saves,
            DetailTab::Resourcepacks,
            DetailTab::Shaderpacks,
            DetailTab::Datapacks,
            DetailTab::Server,
            DetailTab::LaunchOptions,
            DetailTab::AutoTasks,
            DetailTab::Misc,
            DetailTab::Logs,
            DetailTab::Export,
        ]
    }

    fn label(self) -> String {
        t!(match self {
            DetailTab::Mods => "settings.version.setup.tabs.mods",
            DetailTab::Upgrade => "settings.version.setup.tabs.upgrade",
            DetailTab::Saves => "settings.version.setup.tabs.saves",
            DetailTab::Resourcepacks => "settings.version.setup.tabs.resourcepacks",
            DetailTab::Shaderpacks => "settings.version.setup.tabs.shaderpacks",
            DetailTab::Datapacks => "settings.version.setup.tabs.datapacks",
            DetailTab::Server => "settings.version.setup.tabs.server",
            DetailTab::LaunchOptions => "settings.version.setup.tabs.launchOptions",
            DetailTab::AutoTasks => "settings.version.setup.tabs.autoTasks",
            DetailTab::Misc => "settings.version.setup.tabs.misc",
            DetailTab::Logs => "settings.version.setup.tabs.logs",
            DetailTab::Export => "settings.version.setup.tabs.export",
        })
        .to_string()
    }

    fn icon(self) -> IconName {
        match self {
            DetailTab::Mods => IconName::Puzzle,
            DetailTab::Upgrade => IconName::ArrowUp,
            DetailTab::Saves => IconName::Map,
            DetailTab::Resourcepacks => IconName::Palette,
            DetailTab::Shaderpacks => IconName::Sun,
            DetailTab::Datapacks => IconName::Database,
            DetailTab::Server => IconName::Server,
            DetailTab::LaunchOptions => IconName::SlidersHorizontal,
            DetailTab::AutoTasks => IconName::Play,
            DetailTab::Misc => IconName::ImagePlus,
            DetailTab::Logs => IconName::FileText,
            DetailTab::Export => IconName::Upload,
        }
    }

    pub(crate) fn dir_name(self) -> &'static str {
        match self {
            DetailTab::Mods => "mods",
            DetailTab::Saves => "saves",
            DetailTab::Resourcepacks => "resourcepacks",
            DetailTab::Datapacks => "datapacks",
            DetailTab::Shaderpacks => "shaderpacks",
            _ => "",
        }
    }
}

pub(crate) fn loader_icon_path(loader: &str) -> &'static str {
    match loader {
        "fabric" => "assets/loader/fabric.png",
        "forge" => "assets/loader/forge.png",
        "neoforge" => "assets/loader/neoforge.png",
        "optifine" => "assets/loader/optifine.png",
        "quilt" => "assets/loader/quilt.png",
        _ => "assets/loader/vanilla.png",
    }
}

/// 自定义图标走文件；没有自定义图标时使用嵌入的 loader 图标，
/// 避免 release 从任意工作目录启动时默认实例图标失效。
pub(crate) fn version_icon_source(version_dir: &std::path::Path, loader: &str) -> ImageSource {
    version_icon(version_dir)
        .map(ImageSource::from)
        .unwrap_or_else(|| ImageSource::from(loader_icon_path(loader)))
}
