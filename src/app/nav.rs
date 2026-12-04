//! 主导航枚举：图标、最小宽度与详情语义。

use gpui_kit::assets::IconName;
use rust_i18n::t;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Nav {
    Launch,
    Download,
    Tasks,
    Settings,
    Tools,
    InstanceManage,
    Skins,
}

impl Nav {
    pub(crate) fn all() -> [Nav; 4] {
        [Nav::Launch, Nav::Download, Nav::Tasks, Nav::Settings]
    }

    pub(crate) fn label(self) -> String {
        match self {
            Nav::Launch => t!("nav.launch").to_string(),
            Nav::Download => t!("nav.download").to_string(),
            Nav::Tasks => t!("nav.downloadDetail").to_string(),
            Nav::Settings => t!("nav.settings").to_string(),
            Nav::Tools => t!("tools.tabs.title").to_string(),
            Nav::InstanceManage => t!("launch.action.selectVersion").to_string(),
            Nav::Skins => t!("skin.studio.title").to_string(),
        }
    }

    pub(crate) fn is_detail(self) -> bool {
        matches!(self, Nav::Tools | Nav::InstanceManage | Nav::Skins)
    }

    pub(crate) fn icon(self) -> IconName {
        match self {
            Nav::Launch => IconName::Play,
            Nav::Download => IconName::Download,
            Nav::Tasks => IconName::ListChecks,
            Nav::Settings => IconName::Settings,
            Nav::Tools => IconName::Wrench,
            Nav::InstanceManage => IconName::LayoutGrid,
            Nav::Skins => IconName::User,
        }
    }

    pub(crate) fn min_width(self) -> f32 {
        match self {
            Nav::Launch => 94.0,
            Nav::Download => 112.0,
            Nav::Tasks => 102.0,
            Nav::Settings => 82.0,
            Nav::Tools | Nav::InstanceManage | Nav::Skins => 100.0,
        }
    }
}
