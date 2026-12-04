use std::collections::HashSet;

use crate::ui::pages::download::DownloadTab;
use elytra_domain::game::community::{
    CommunityDependencyItem, CommunitySearchResult, CommunityVersion, ModConflictReport,
    ModDependencyPlan,
};

/// 详情历史快照：依赖链跳转时压栈，返回直接恢复已加载数据，避免重复请求。
#[derive(Clone)]
pub(crate) struct CommunityDetailSnapshot {
    pub project: CommunitySearchResult,
    pub source: &'static str,
    pub tab: DownloadTab,
    pub loader_filter: String,
    pub game_filter: String,
    pub selected_version: Option<String>,
    pub versions: Vec<CommunityVersion>,
    pub versions_error: Option<String>,
    pub deps: Vec<CommunityDependencyItem>,
    pub deps_error: Option<String>,
    pub conflicts: Option<ModConflictReport>,
    pub conflict_error: Option<String>,
}

/// 社区资源详情的本地筛选、版本文件与 Mod 依赖状态。
pub(crate) struct CommunityDetailState {
    pub project: CommunitySearchResult,
    pub source: &'static str,
    pub tab: DownloadTab,
    pub history: Vec<CommunityDetailSnapshot>,
    pub versions: Vec<CommunityVersion>,
    /// 类型过滤前的原始条数：用于区分“没有文件”和“没有适用于当前入口的文件”。
    pub raw_version_count: usize,
    pub versions_loading: bool,
    pub versions_error: Option<String>,
    pub versions_seq: u64,
    pub loader_filter: String,
    pub game_filter: String,
    pub inherited_game_filter: Option<String>,
    pub selected_version: Option<String>,
    pub deps: Vec<CommunityDependencyItem>,
    pub deps_loading: bool,
    pub deps_error: Option<String>,
    pub deps_seq: u64,
    pub conflicts: Option<ModConflictReport>,
    pub conflicts_loading: bool,
    pub conflict_error: Option<String>,
    pub conflict_seq: u64,
    pub download_busy: bool,
}

impl CommunityDetailState {
    pub(crate) fn new(
        project: CommunitySearchResult,
        source: &'static str,
        tab: DownloadTab,
        loader_filter: String,
        game_filter: String,
    ) -> Self {
        let inherited = (!game_filter.is_empty()).then(|| game_filter.clone());
        Self {
            project,
            source,
            tab,
            history: Vec::new(),
            versions: Vec::new(),
            raw_version_count: 0,
            versions_loading: false,
            versions_error: None,
            versions_seq: 0,
            loader_filter,
            game_filter,
            inherited_game_filter: inherited,
            selected_version: None,
            deps: Vec::new(),
            deps_loading: false,
            deps_error: None,
            deps_seq: 0,
            conflicts: None,
            conflicts_loading: false,
            conflict_error: None,
            conflict_seq: 0,
            download_busy: false,
        }
    }

    pub(crate) fn selected_file(&self) -> Option<&CommunityVersion> {
        self.selected_version.as_deref().and_then(|id| {
            self.versions
                .iter()
                .find(|version| version.version_id == id)
        })
    }

    pub(crate) fn snapshot(&self) -> CommunityDetailSnapshot {
        CommunityDetailSnapshot {
            project: self.project.clone(),
            source: self.source,
            tab: self.tab,
            loader_filter: self.loader_filter.clone(),
            game_filter: self.game_filter.clone(),
            selected_version: self.selected_version.clone(),
            versions: self.versions.clone(),
            versions_error: self.versions_error.clone(),
            deps: self.deps.clone(),
            deps_error: self.deps_error.clone(),
            conflicts: self.conflicts.clone(),
            conflict_error: self.conflict_error.clone(),
        }
    }

    pub(crate) fn restore(&mut self, snapshot: CommunityDetailSnapshot) {
        self.project = snapshot.project;
        self.source = snapshot.source;
        self.tab = snapshot.tab;
        self.loader_filter = snapshot.loader_filter;
        self.game_filter = snapshot.game_filter;
        self.inherited_game_filter =
            (!self.game_filter.is_empty()).then(|| self.game_filter.clone());
        self.selected_version = snapshot.selected_version;
        self.versions = snapshot.versions;
        self.raw_version_count = self.versions.len();
        self.versions_loading = false;
        self.versions_error = snapshot.versions_error;
        self.versions_seq = self.versions_seq.wrapping_add(1);
        self.deps = snapshot.deps;
        self.deps_loading = false;
        self.deps_error = snapshot.deps_error;
        self.deps_seq = self.deps_seq.wrapping_add(1);
        self.conflicts = snapshot.conflicts;
        self.conflicts_loading = false;
        self.conflict_error = snapshot.conflict_error;
        self.conflict_seq = self.conflict_seq.wrapping_add(1);
        self.download_busy = false;
    }
}

/// Mod 下载确认弹窗：解析后的前置计划与用户勾选的可选前置。
pub(crate) struct CommunityDownloadState {
    pub version: CommunityVersion,
    pub target_version: String,
    pub target_mc: String,
    pub target_loader: String,
    pub plan: Option<ModDependencyPlan>,
    pub loading: bool,
    pub updating: bool,
    pub submitting: bool,
    pub error: Option<String>,
    pub selected_optional: HashSet<String>,
    pub overrides: std::collections::HashMap<String, String>,
    pub required_open: bool,
    pub optional_open: bool,
    pub seq: u64,
}
