//! 社区资源详情：版本文件、Mod 依赖/冲突与下载编排。

use std::collections::{HashMap, HashSet};

use elytra_domain::game::community::{
    CommunityDependencyItem, CommunitySearchResult, CommunityVersion, get_community_details,
    get_community_versions, resolve_mod_conflicts, resolve_mod_dependencies,
};
use elytra_domain::game::modpack::{ModpackRequest, PackSource};
use elytra_domain::task::{DownloadFileItem, DownloadFileKind};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::community::{
    CommunityDetailState, CommunityDownloadState, dependency_applies_to_target,
    has_declared_incompat, is_mod_loader, loader_accepts, major_version, required_project_ids,
    version_applies_to_target, version_matches_tab,
};
use crate::ui::format::format_error_text;
use crate::ui::pages::download::DownloadTab;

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

    /// 详情返回：弹栈恢复依赖链上一层；栈空则回到资源列表。弹窗打开时优先关闭弹窗。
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

    fn community_target(&self) -> Option<(String, String, String)> {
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

    pub(crate) fn load_community_detail_versions(&mut self, refresh: bool, cx: &mut Context<Self>) {
        let Some(detail) = self.community.detail.as_ref() else {
            return;
        };
        let source = detail.source;
        let project_id = detail.project.id.clone();
        let tab = detail.tab;
        let seq = detail.versions_seq.wrapping_add(1);
        let selected = detail.selected_version.clone();
        if let Some(detail) = self.community.detail.as_mut() {
            detail.versions_seq = seq;
            detail.versions_loading = true;
            detail.versions_error = None;
            detail.raw_version_count = 0;
            detail.versions.clear();
        }
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = elytra_domain::util::block_on(async move {
                get_community_versions(source, &project_id, None, None, refresh)
                    .await
                    .map_err(|error| error.to_string())
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.network").to_string()));
            this.update(cx, |this, cx| {
                let Some(detail) = this.community.detail.as_mut() else {
                    return;
                };
                if detail.versions_seq != seq {
                    return;
                }
                detail.versions_loading = false;
                match result {
                    Ok(all) => {
                        detail.raw_version_count = all.len();
                        detail.versions = all
                            .into_iter()
                            .filter(|version| version_matches_tab(tab, &version.loaders))
                            .collect();
                        if let Some(selected) = selected.as_deref()
                            && !detail
                                .versions
                                .iter()
                                .any(|version| version.version_id == selected)
                        {
                            detail.selected_version = None;
                            detail.deps.clear();
                            detail.deps_error = None;
                            detail.conflicts = None;
                            detail.conflict_error = None;
                        }
                    }
                    Err(error) => {
                        detail.versions_error = Some(error);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn load_community_detail_deps(&mut self, force: bool, cx: &mut Context<Self>) {
        let Some(detail) = self.community.detail.as_ref() else {
            return;
        };
        if detail.tab != DownloadTab::Mod {
            return;
        }
        let Some(file) = detail.selected_file().cloned() else {
            if let Some(detail) = self.community.detail.as_mut() {
                detail.deps.clear();
                detail.deps_loading = false;
                detail.deps_error = None;
                detail.deps_seq = detail.deps_seq.wrapping_add(1);
            }
            cx.notify();
            return;
        };
        let ids = required_project_ids(&file);
        let source = detail.source;
        let version_id = file.version_id.clone();
        let seq = detail.deps_seq.wrapping_add(1);
        let translate = self.settings.download.translate_mode == "zh";
        if let Some(detail) = self.community.detail.as_mut() {
            detail.deps_seq = seq;
            if ids.is_empty() {
                detail.deps.clear();
                detail.deps_loading = false;
                detail.deps_error = None;
                cx.notify();
                return;
            }
            detail.deps.clear();
            detail.deps_loading = true;
            detail.deps_error = None;
        }
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = elytra_domain::util::block_on(async move {
                get_community_details(source, &ids, translate, force)
                    .await
                    .map_err(|error| error.to_string())
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.network").to_string()));
            this.update(cx, |this, cx| {
                let Some(detail) = this.community.detail.as_mut() else {
                    return;
                };
                if detail.deps_seq != seq
                    || detail.selected_version.as_deref() != Some(version_id.as_str())
                {
                    return;
                }
                detail.deps_loading = false;
                match result {
                    Ok(items) => {
                        let urls = items
                            .iter()
                            .filter_map(|item| item.icon_url.clone())
                            .collect();
                        detail.deps = items;
                        detail.deps_error = None;
                        this.load_community_icons(urls, cx);
                    }
                    Err(error) => {
                        detail.deps = Vec::new();
                        detail.deps_error = Some(error);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn load_community_detail_conflicts(&mut self, _force: bool, cx: &mut Context<Self>) {
        let Some(detail) = self.community.detail.as_ref() else {
            return;
        };
        if detail.tab != DownloadTab::Mod {
            return;
        }
        let Some(file) = detail.selected_file().cloned() else {
            return;
        };
        let Some((target_version, target_mc, target_loader)) = self.community_target() else {
            if let Some(detail) = self.community.detail.as_mut() {
                detail.conflicts = None;
                detail.conflicts_loading = false;
                detail.conflict_error = None;
                detail.conflict_seq = detail.conflict_seq.wrapping_add(1);
            }
            return;
        };
        if !version_applies_to_target(&file, &target_mc, &target_loader)
            || !has_declared_incompat(&file)
        {
            if let Some(detail) = self.community.detail.as_mut() {
                detail.conflicts = None;
                detail.conflicts_loading = false;
                detail.conflict_error = None;
                detail.conflict_seq = detail.conflict_seq.wrapping_add(1);
            }
            cx.notify();
            return;
        }
        let source = detail.source;
        let project_id = detail.project.id.clone();
        let version_id = file.version_id.clone();
        let seq = detail.conflict_seq.wrapping_add(1);
        let mods_dir = self
            .game_dir
            .join("versions")
            .join(&target_version)
            .join("mods");
        if let Some(detail) = self.community.detail.as_mut() {
            detail.conflict_seq = seq;
            detail.conflicts = None;
            detail.conflict_error = None;
            detail.conflicts_loading = true;
        }
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        let version_id_thread = version_id.clone();
        std::thread::spawn(move || {
            let result = elytra_domain::util::block_on(async move {
                resolve_mod_conflicts(
                    source,
                    &project_id,
                    &version_id_thread,
                    &target_mc,
                    &target_loader,
                    &mods_dir,
                )
                .await
                .map_err(|error| error.to_string())
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.network").to_string()));
            this.update(cx, |this, cx| {
                let Some(detail) = this.community.detail.as_mut() else {
                    return;
                };
                if detail.conflict_seq != seq
                    || detail.selected_version.as_deref() != Some(version_id.as_str())
                {
                    return;
                }
                detail.conflicts_loading = false;
                match result {
                    Ok(report) => {
                        detail.conflicts = Some(report);
                        detail.conflict_error = None;
                    }
                    Err(error) => {
                        detail.conflicts = None;
                        detail.conflict_error = Some(error);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 详情页下载按钮：先做实例兼容性校验，Mod 再进入依赖解析弹窗。
    pub(crate) fn submit_community_download(&mut self, cx: &mut Context<Self>) {
        let Some(detail) = self.community.detail.as_ref() else {
            return;
        };
        if detail.download_busy {
            return;
        }
        let Some(file) = detail.selected_file().cloned() else {
            self.show_toast(t!("download.detail.selectFileFirst").to_string(), cx);
            return;
        };
        if file.download_url.is_empty() {
            self.show_toast(t!("download.detail.noDirectDownload").to_string(), cx);
            return;
        }
        let tab = detail.tab;
        if tab == DownloadTab::Modpack {
            let project = detail.project.clone();
            if let Some(detail) = self.community.detail.as_mut() {
                detail.download_busy = true;
            }
            self.start_community_modpack(file, project, cx);
            self.show_toast(t!("download.detail.modpackSubmitted").to_string(), cx);
            self.community_detail_back(cx);
            return;
        }
        let Some((target_version, target_mc, target_loader)) = self.community_target() else {
            self.show_toast(t!("download.detail.noTargetVersion").to_string(), cx);
            return;
        };
        if tab == DownloadTab::Mod {
            if !is_mod_loader(&target_loader) {
                self.show_toast(
                    t!(
                        "download.detail.modLoaderRequired",
                        loader = target_loader.clone()
                    )
                    .to_string(),
                    cx,
                );
                return;
            }
            if !version_applies_to_target(&file, &target_mc, &target_loader) {
                if !file.loaders.is_empty()
                    && !file
                        .loaders
                        .iter()
                        .any(|loader| loader_accepts(&target_loader, loader))
                {
                    self.show_toast(
                        t!(
                            "download.detail.modLoaderMismatch",
                            loader = target_loader.clone(),
                            loaders = file.loaders.join(" / ")
                        )
                        .to_string(),
                        cx,
                    );
                } else {
                    let versions = file
                        .game_versions
                        .iter()
                        .take(5)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" / ");
                    self.show_toast(
                        t!(
                            "download.detail.modGameVersionMismatch",
                            mc = target_mc.clone(),
                            versions = versions
                        )
                        .to_string(),
                        cx,
                    );
                }
                return;
            }
            self.begin_community_mod_download(file, target_version, target_mc, target_loader, cx);
            return;
        }

        let kind = match tab {
            DownloadTab::Resourcepack => Some(DownloadFileKind::ResourcePack),
            DownloadTab::Datapack => Some(DownloadFileKind::DataPack),
            DownloadTab::Shaderpack => Some(DownloadFileKind::Shader),
            DownloadTab::Worlds => Some(DownloadFileKind::World),
            DownloadTab::Mod | DownloadTab::Modpack | DownloadTab::Vanilla => None,
        };
        let Some(kind) = kind else {
            self.show_toast(t!("download.detail.unsupportedType").to_string(), cx);
            return;
        };
        let title = detail.project.title.clone();
        if let Some(detail) = self.community.detail.as_mut() {
            detail.download_busy = true;
        }
        self.start_community_file_task(
            target_version,
            vec![DownloadFileItem {
                kind,
                url: file.download_url,
                filename: file.filename,
                replace: Vec::new(),
            }],
            title,
            cx,
        );
        self.show_toast(t!("download.detail.submitted").to_string(), cx);
        self.community_detail_back(cx);
    }

    fn start_community_modpack(
        &mut self,
        file: CommunityVersion,
        project: CommunitySearchResult,
        cx: &mut Context<Self>,
    ) {
        let title = t!(
            "download.detail.modpackTaskName",
            name = project.title.clone()
        )
        .to_string();
        let request = ModpackRequest {
            name: project.title,
            source: PackSource::Online {
                url: file.download_url,
                sha1: file.sha1.unwrap_or_default(),
                size: file.file_size,
            },
            icon_url: project.icon_url,
            target: elytra_domain::game::modpack::ModpackTarget::Auto,
        };
        self.start_modpack_install(request, title, None, cx);
    }

    fn begin_community_mod_download(
        &mut self,
        version: CommunityVersion,
        target_version: String,
        target_mc: String,
        target_loader: String,
        cx: &mut Context<Self>,
    ) {
        if let Some(detail) = self.community.detail.as_mut() {
            detail.download_busy = true;
        }
        self.community.download = Some(CommunityDownloadState {
            version,
            target_version,
            target_mc,
            target_loader,
            plan: None,
            loading: false,
            updating: false,
            submitting: false,
            error: None,
            selected_optional: HashSet::new(),
            overrides: HashMap::new(),
            required_open: true,
            optional_open: true,
            seq: 0,
        });
        self.community.download_closing = false;
        self.resolve_community_download_plan(true, cx);
        cx.notify();
    }

    pub(crate) fn resolve_community_download_plan(
        &mut self,
        initial: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.community.download.as_ref() else {
            return;
        };
        if (initial && state.loading) || (!initial && state.updating) || state.submitting {
            return;
        }
        let Some(detail) = self.community.detail.as_ref() else {
            return;
        };
        let source = detail.source;
        let project_id = detail.project.id.clone();
        let version_id = state.version.version_id.clone();
        let target_version = state.target_version.clone();
        let target_mc = state.target_mc.clone();
        let target_loader = state.target_loader.clone();
        let overrides = state.overrides.clone();
        let seq = state.seq.wrapping_add(1);
        if let Some(state) = self.community.download.as_mut() {
            state.seq = seq;
            state.error = None;
            if initial {
                state.loading = true;
                state.updating = false;
                state.plan = None;
            } else {
                state.updating = true;
            }
        }
        cx.notify();

        let mods_dir = self
            .game_dir
            .join("versions")
            .join(&target_version)
            .join("mods");
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = elytra_domain::util::block_on(async move {
                resolve_mod_dependencies(
                    source,
                    &project_id,
                    &version_id,
                    &target_mc,
                    &target_loader,
                    &overrides,
                    &mods_dir,
                )
                .await
                .map_err(|error| error.to_string())
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.network").to_string()));
            this.update(cx, |this, cx| {
                let Some(state) = this.community.download.as_mut() else {
                    return;
                };
                if state.seq != seq {
                    return;
                }
                state.loading = false;
                state.updating = false;
                match result {
                    Ok(plan) => {
                        let project_ids: HashSet<String> = plan
                            .items
                            .iter()
                            .map(|item| item.project_id.clone())
                            .collect();
                        state
                            .overrides
                            .retain(|project_id, _| project_ids.contains(project_id));
                        state.plan = Some(plan);
                        state.error = None;
                    }
                    Err(error) => {
                        state.error = Some(error);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn toggle_community_optional(&mut self, project_id: String, cx: &mut Context<Self>) {
        let Some(state) = self.community.download.as_mut() else {
            return;
        };
        if !state.selected_optional.insert(project_id.clone()) {
            state.selected_optional.remove(&project_id);
        }
        cx.notify();
    }

    pub(crate) fn change_community_dependency_version(
        &mut self,
        project_id: String,
        version_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.community.download.as_mut() else {
            return;
        };
        if state.updating || state.loading || state.submitting {
            return;
        }
        state.overrides.insert(project_id, version_id);
        self.resolve_community_download_plan(false, cx);
    }

    pub(crate) fn select_all_community_optional(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.community.download.as_mut() else {
            return;
        };
        let Some(plan) = state.plan.as_ref() else {
            return;
        };
        state.selected_optional = plan
            .items
            .iter()
            .filter(|item| {
                item.root_optional.as_deref() == Some(item.project_id.as_str())
                    && !item.installed
                    && item.error.is_none()
                    && !item.url.is_empty()
                    && !item.filename.is_empty()
            })
            .map(|item| item.project_id.clone())
            .collect();
        cx.notify();
    }

    pub(crate) fn clear_community_optional(&mut self, cx: &mut Context<Self>) {
        if let Some(state) = self.community.download.as_mut() {
            state.selected_optional.clear();
            cx.notify();
        }
    }

    pub(crate) fn close_community_download(&mut self, cx: &mut Context<Self>) {
        if self.community.download_closing
            || self
                .community
                .download
                .as_ref()
                .is_some_and(|state| state.submitting)
        {
            return;
        }
        if self.community.download.is_none() {
            return;
        }
        self.community.download_closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.community.download_closing {
                    this.community.download_closing = false;
                    this.community.download = None;
                    if let Some(detail) = this.community.detail.as_mut() {
                        detail.download_busy = false;
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn start_community_mod_files(&mut self, main_only: bool, cx: &mut Context<Self>) {
        let Some(state) = self.community.download.as_ref() else {
            return;
        };
        if state.submitting {
            return;
        }
        let Some(files) = self.build_community_mod_files(main_only) else {
            return;
        };
        let target_version = state.target_version.clone();
        let title = self
            .community
            .detail
            .as_ref()
            .map(|detail| detail.project.title.clone())
            .unwrap_or_else(|| state.version.filename.clone());
        if let Some(state) = self.community.download.as_mut() {
            state.submitting = true;
        }
        self.start_community_file_task(target_version, files, title, cx);
        self.community.download = None;
        if let Some(detail) = self.community.detail.as_mut() {
            detail.download_busy = false;
        }
        self.show_toast(t!("download.detail.submitted").to_string(), cx);
        self.community_detail_back(cx);
    }

    fn build_community_mod_files(&self, main_only: bool) -> Option<Vec<DownloadFileItem>> {
        let state = self.community.download.as_ref()?;
        let plan = state.plan.as_ref()?;
        if !main_only
            && (!plan.errors.is_empty()
                || plan
                    .items
                    .iter()
                    .any(|item| item.root_optional.is_none() && item.error.is_some()))
        {
            return None;
        }
        let installed: HashMap<String, String> = plan
            .installed_files
            .iter()
            .map(|name| (normalize_mod_filename(name), name.clone()))
            .collect();
        let known: HashSet<String> = self
            .community
            .detail
            .as_ref()
            .map(|detail| {
                detail
                    .versions
                    .iter()
                    .map(|version| version.filename.clone())
                    .collect()
            })
            .unwrap_or_default();
        let mut replace = Vec::new();
        for name in known {
            if name == state.version.filename {
                continue;
            }
            if let Some(actual) = installed.get(&normalize_mod_filename(&name)) {
                replace.push(actual.clone());
            }
        }
        let mut files = vec![DownloadFileItem {
            kind: DownloadFileKind::Mod,
            url: state.version.download_url.clone(),
            filename: state.version.filename.clone(),
            replace,
        }];
        if !main_only {
            let mut seen: HashSet<String> =
                files.iter().map(|file| file.filename.clone()).collect();
            for item in &plan.items {
                if item.url.is_empty() || item.filename.is_empty() || item.error.is_some() {
                    continue;
                }
                if item.installed {
                    continue;
                }
                let included = match item.root_optional.as_deref() {
                    None => true,
                    Some(root) => state.selected_optional.contains(root),
                };
                if !included || !seen.insert(item.filename.clone()) {
                    continue;
                }
                files.push(DownloadFileItem {
                    kind: DownloadFileKind::Mod,
                    url: item.url.clone(),
                    filename: item.filename.clone(),
                    replace: item
                        .installed_files
                        .iter()
                        .filter(|name| name.as_str() != item.filename)
                        .cloned()
                        .collect(),
                });
            }
        }
        let new_names: HashSet<String> = files.iter().map(|file| file.filename.clone()).collect();
        for file in &mut files {
            file.replace
                .retain(|name| name.as_str() != file.filename && !new_names.contains(name));
            file.replace.sort();
            file.replace.dedup();
        }
        Some(files)
    }

    pub(crate) fn community_required_items(&self) -> Vec<&CommunityDependencyItem> {
        let Some(detail) = self.community.detail.as_ref() else {
            return Vec::new();
        };
        let Some(file) = detail.selected_file() else {
            return Vec::new();
        };
        let ids = required_project_ids(file);
        let target = self.community_target();
        let mut items: Vec<&CommunityDependencyItem> = detail
            .deps
            .iter()
            .filter(|dependency| ids.iter().any(|id| id == &dependency.id))
            .filter(|dependency| match &target {
                Some((_, mc, loader)) => dependency_applies_to_target(dependency, file, mc, loader),
                None => true,
            })
            .collect();
        items.sort_by_key(|dependency| {
            ids.iter()
                .position(|id| id == &dependency.id)
                .unwrap_or(usize::MAX)
        });
        items
    }
}

fn normalize_mod_filename(name: &str) -> String {
    name.to_ascii_lowercase()
        .replace(['+', '_', ' '], "-")
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

pub(crate) fn format_community_error(raw: &str) -> String {
    format_error_text(raw)
}
