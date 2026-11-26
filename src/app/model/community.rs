//! 社区分类搜索状态：每个资源分类独立保存筛选、页码与结果。

use elytra_domain::game::community::CommunitySearchResult;
use gpui_kit::component::input::InputState;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::pages::download::DownloadTab;

pub(crate) struct CommunityItem {
    pub project: CommunitySearchResult,
    pub source: &'static str,
}

pub(crate) struct CommunityCategoryState {
    pub input: Entity<InputState>,
    pub source: String,
    pub game_version: String,
    pub loader: String,
    pub tag: String,
    pub sort: String,
    pub page: u32,
    pub total: u64,
    pub results: Vec<CommunityItem>,
    pub searching: bool,
    pub searched: bool,
    pub error: Option<String>,
    pub partial_error: Option<String>,
    pub search_seq: u64,
}

impl CommunityCategoryState {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Shell>, tab: DownloadTab) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("community.searchPlaceholder").to_string())
        });
        Self {
            input,
            source: if tab == DownloadTab::Worlds {
                "curseforge".into()
            } else {
                "all".into()
            },
            game_version: String::new(),
            loader: if tab == DownloadTab::Mod {
                "all".into()
            } else {
                String::new()
            },
            tag: String::new(),
            sort: "relevance".into(),
            page: 1,
            total: 0,
            results: Vec::new(),
            searching: false,
            searched: false,
            error: None,
            partial_error: None,
            search_seq: 0,
        }
    }
}
