use crate::ui::ds::icon::IconName;
use rust_i18n::t;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum DownloadTab {
    Vanilla,
    Mod,
    Modpack,
    Datapack,
    Resourcepack,
    Shaderpack,
    Worlds,
}

impl DownloadTab {
    pub(crate) fn community() -> [DownloadTab; 6] {
        [
            DownloadTab::Mod,
            DownloadTab::Modpack,
            DownloadTab::Datapack,
            DownloadTab::Resourcepack,
            DownloadTab::Shaderpack,
            DownloadTab::Worlds,
        ]
    }

    pub(crate) fn is_community(self) -> bool {
        !matches!(self, DownloadTab::Vanilla)
    }

    pub(crate) fn community_category(self) -> &'static str {
        match self {
            DownloadTab::Mod => "mod",
            DownloadTab::Modpack => "modpack",
            DownloadTab::Datapack => "datapack",
            DownloadTab::Resourcepack => "resourcepack",
            DownloadTab::Shaderpack => "shader",
            DownloadTab::Worlds => "worlds",
            DownloadTab::Vanilla => "",
        }
    }

    pub(crate) fn community_index(self) -> Option<usize> {
        Self::community().iter().position(|tab| *tab == self)
    }

    pub(crate) fn label(self) -> String {
        t!(match self {
            DownloadTab::Vanilla => "download.tabs.vanilla",
            DownloadTab::Mod => "download.tabs.mod",
            DownloadTab::Modpack => "download.tabs.modpack",
            DownloadTab::Datapack => "download.tabs.datapack",
            DownloadTab::Resourcepack => "download.tabs.resourcepack",
            DownloadTab::Shaderpack => "download.tabs.shader",
            DownloadTab::Worlds => "download.tabs.worlds",
        })
        .to_string()
    }

    pub(crate) fn icon(self) -> IconName {
        match self {
            DownloadTab::Vanilla => IconName::Box,
            DownloadTab::Mod => IconName::Puzzle,
            DownloadTab::Modpack => IconName::Archive,
            DownloadTab::Datapack => IconName::CodeXml,
            DownloadTab::Resourcepack => IconName::Layers,
            DownloadTab::Shaderpack => IconName::Sun,
            DownloadTab::Worlds => IconName::Map,
        }
    }
}
