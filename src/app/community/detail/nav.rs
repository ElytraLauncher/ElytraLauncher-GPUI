use super::*;

impl Shell {
    pub(crate) fn community_detail_title(&self) -> Option<String> {
        let detail = self.community.detail.as_ref()?;
        let show_zh = self.settings.download.translate_mode == "zh";
        Some(match (show_zh, detail.project.title_zh.as_deref()) {
            (true, Some(title_zh)) => format!("{title_zh} ({})", detail.project.title),
            _ => detail.project.title.clone(),
        })
    }

    pub(crate) fn open_community_detail(
        &mut self,
        project: CommunitySearchResult,
        source: &'static str,
        tab: DownloadTab,
        loader: String,
        game_version: String,
        cx: &mut Context<Self>,
    ) {
        let loader = if tab == DownloadTab::Mod && loader != "all" {
            loader
        } else {
            String::new()
        };
        let game_filter = if game_version.is_empty() {
            String::new()
        } else {
            major_version(&game_version)
        };
        let icon = project.icon_url.clone();
        self.community.download = None;
        self.community.detail = Some(CommunityDetailState::new(
            project,
            source,
            tab,
            loader,
            game_filter,
        ));
        if let Some(icon) = icon {
            self.load_community_icons(vec![icon], cx);
        }
        self.load_community_detail_versions(false, cx);
        cx.notify();
    }

    pub(crate) fn open_community_dependency(
        &mut self,
        dependency: &CommunityDependencyItem,
        cx: &mut Context<Self>,
    ) {
        let Some(detail) = self.community.detail.as_ref() else {
            return;
        };
        let source = detail.source;
        let tab = detail.tab;
        let loader = detail.loader_filter.clone();
        let game = detail.game_filter.clone();
        let mut history = detail.history.clone();
        history.push(detail.snapshot());
        let project = CommunitySearchResult {
            id: dependency.id.clone(),
            title: dependency.title.clone(),
            title_zh: None,
            mcmod_id: None,
            description: dependency.description.clone(),
            translated: dependency.translated.clone(),
            loaders: dependency.loaders.clone(),
            game_version_range: None,
            author: String::new(),
            downloads: 0,
            updated_at: None,
            icon_url: dependency.icon_url.clone(),
            page_url: String::new(),
            category: Some(tab.community_category().to_string()),
        };
        let icon = dependency.icon_url.clone();
        let mut next = CommunityDetailState::new(project, source, tab, loader, game);
        next.history = history;
        self.community.download = None;
        self.community.detail = Some(next);
        if let Some(icon) = icon {
            self.load_community_icons(vec![icon], cx);
        }
        self.load_community_detail_versions(false, cx);
        cx.notify();
    }

    pub(crate) fn community_detail_back(&mut self, cx: &mut Context<Self>) {
        if self.community.download.is_some() {
            self.close_community_download(cx);
            return;
        }
        let Some(mut detail) = self.community.detail.take() else {
            return;
        };
        if let Some(snapshot) = detail.history.pop() {
            detail.restore(snapshot);
            self.community.detail = Some(detail);
        }
        cx.notify();
    }

    pub(crate) fn select_community_version(&mut self, version_id: String, cx: &mut Context<Self>) {
        let Some(detail) = self.community.detail.as_mut() else {
            return;
        };
        if detail.selected_version.as_deref() == Some(version_id.as_str()) {
            return;
        }
        detail.selected_version = Some(version_id);
        detail.deps.clear();
        detail.deps_error = None;
        detail.deps_loading = false;
        detail.deps_seq = detail.deps_seq.wrapping_add(1);
        detail.conflicts = None;
        detail.conflict_error = None;
        detail.conflicts_loading = false;
        detail.conflict_seq = detail.conflict_seq.wrapping_add(1);
        self.load_community_detail_deps(false, cx);
        self.load_community_detail_conflicts(false, cx);
        cx.notify();
    }

    pub(crate) fn set_community_loader_filter(&mut self, loader: String, cx: &mut Context<Self>) {
        if let Some(detail) = self.community.detail.as_mut() {
            detail.loader_filter = loader;
            cx.notify();
        }
    }

    pub(crate) fn set_community_game_filter(&mut self, game: String, cx: &mut Context<Self>) {
        if let Some(detail) = self.community.detail.as_mut() {
            detail.game_filter = game;
            cx.notify();
        }
    }

    pub(crate) fn community_target(&self) -> Option<(String, String, String)> {
        self.selected
            .and_then(|index| self.versions.get(index))
            .map(|version| {
                (
                    version.id.clone(),
                    version.mc_version.clone(),
                    version.loader.clone(),
                )
            })
    }
}
