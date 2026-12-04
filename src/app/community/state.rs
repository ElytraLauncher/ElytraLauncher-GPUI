//! 社区分类搜索状态：每个资源分类独立保存筛选、页码与结果。

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::ui::ds::input::InputState;
use elytra_domain::game::community::{
    CommunityDependencyItem, CommunitySearchResult, CommunityVersion, ModConflictReport,
    ModDependencyPlan,
};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::pages::download::DownloadTab;

/// 社区页的 UI 状态：各分类搜索、详情、下载确认与图标缓存。
pub(crate) struct CommunityState {
    pub searches: Vec<CommunityCategoryState>,
    pub detail: Option<CommunityDetailState>,
    pub download: Option<CommunityDownloadState>,
    pub download_closing: bool,
    pub icons: HashMap<String, Arc<RenderImage>>,
    pub icon_lru: RefCell<VecDeque<String>>,
    pub icon_pending: HashSet<String>,
}

#[derive(Clone)]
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
    /// 本查询已见过的跨源合并结果；翻页时用来避免同一项目跨页重复。
    pub dedup_seen: Vec<CommunityItem>,
    pub dedup_page: u32,
    pub aggregate: CommunityAggregateState,
    pub has_more: bool,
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
            dedup_seen: Vec::new(),
            dedup_page: 0,
            aggregate: CommunityAggregateState::default(),
            has_more: false,
            searching: false,
            searched: false,
            error: None,
            partial_error: None,
            search_seq: 0,
        }
    }
}

/// 双源聚合的累积状态：items 为已合并全集，shown 用于跨页去重。
#[derive(Clone, Default)]
pub(crate) struct CommunityAggregateState {
    pub items: Vec<CommunityItem>,
    pub shown: HashSet<String>,
    pub shown_count: usize,
    /// [curseforge, modrinth]
    pub offsets: [u64; 2],
    pub totals: [u64; 2],
    pub done: [bool; 2],
    pub partial: bool,
    /// 已展示页快照：返回旧页时直接复用，避免重复请求/空页。
    pub page_cache: HashMap<u32, Vec<CommunityItem>>,
}

impl CommunityAggregateState {
    pub(crate) fn merge_batch(&mut self, batch: Vec<CommunityItem>) {
        for incoming in batch {
            if let Some(existing) = self
                .items
                .iter_mut()
                .find(|existing| same_community_project(existing, &incoming))
            {
                let was_shown = community_item_aliases(existing)
                    .iter()
                    .any(|alias| self.shown.contains(alias));
                merge_community_item(existing, incoming);
                if was_shown {
                    for alias in community_item_aliases(existing) {
                        self.shown.insert(alias);
                    }
                }
            } else {
                self.items.push(incoming);
            }
        }
    }

    pub(crate) fn page_items(&mut self, page: u32, page_size: usize) -> Vec<CommunityItem> {
        if let Some(cached) = self.page_cache.get(&page) {
            return cached.clone();
        }
        let mut items = Vec::with_capacity(page_size);
        for item in &self.items {
            if items.len() >= page_size {
                break;
            }
            let aliases = community_item_aliases(item);
            if aliases.iter().any(|alias| self.shown.contains(alias)) {
                continue;
            }
            for alias in aliases {
                self.shown.insert(alias);
            }
            items.push(item.clone());
        }
        self.shown_count += items.len();
        self.page_cache.insert(page, items.clone());
        items
    }

    pub(crate) fn has_more(&self) -> bool {
        self.items.len() > self.shown_count || !(self.done[0] && self.done[1])
    }

    pub(crate) fn known_total(&self) -> u64 {
        self.totals[0].max(self.totals[1])
    }

    pub(crate) fn needs_more(&self, page: usize, page_size: usize) -> bool {
        if self.done[0] && self.done[1] {
            return false;
        }
        let target = page.saturating_mul(page_size);
        if self.items.len() < target {
            return true;
        }
        if (0..2).any(|index| !self.done[index] && self.offsets[index] < target as u64) {
            return true;
        }
        self.items.len().saturating_sub(self.shown_count) < page_size
    }
}

fn community_item_aliases(item: &CommunityItem) -> Vec<String> {
    let mut aliases = Vec::with_capacity(3);
    if let Some(id) = item.project.mcmod_id {
        aliases.push(format!("id:{id}"));
    }
    let title = normalize_community_title(&item.project.title);
    if !title.is_empty() {
        aliases.push(format!("title:{title}"));
    }
    aliases.push(format!("key:{}:{}", item.source, item.project.id));
    aliases
}

/// 与 Tauri 聚合排序一致：综合分、下载量、稳定 key 依次降序/升序。
pub(crate) fn sort_community_items(items: &mut [CommunityItem], query: &str, sort: &str) {
    items.sort_by(|left, right| {
        community_score(right, query, sort)
            .partial_cmp(&community_score(left, query, sort))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| right.project.downloads.cmp(&left.project.downloads))
            .then_with(|| item_key(left).cmp(&item_key(right)))
    });
}

fn item_key(item: &CommunityItem) -> String {
    format!("{}:{}", item.source, item.project.id)
}

fn community_score(item: &CommunityItem, query: &str, sort: &str) -> f64 {
    if sort == "downloads" {
        return item.project.downloads as f64;
    }
    if sort == "updated" {
        return item
            .project
            .updated_at
            .as_deref()
            .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
            .map(|time| time.timestamp_millis() as f64)
            .unwrap_or(0.0);
    }
    if query.is_empty() {
        return item.project.downloads as f64;
    }
    title_relevance(&item.project.title, item.project.title_zh.as_deref(), query)
        + (item.project.downloads.max(1) as f64).log10() / 10.0
        + if item.project.mcmod_id.is_none() {
            0.0
        } else {
            0.1
        }
}

fn title_relevance(title: &str, title_zh: Option<&str>, query: &str) -> f64 {
    let query_norm = normalize_community_title(query);
    if query_norm.is_empty() {
        return 0.0;
    }
    let query_tokens = tokenize_community_text(query);
    let mut best: f64 = 0.0;
    for candidate in [Some(title), title_zh].into_iter().flatten() {
        let normalized = normalize_community_title(candidate);
        if normalized.is_empty() {
            continue;
        }
        if normalized == query_norm {
            return 1.0;
        }
        if normalized.contains(&query_norm) {
            best = best.max(0.9);
        }
        if query_tokens.len() > 1 {
            let tokens = tokenize_community_text(candidate);
            let mut matched = 0usize;
            let mut position = 0usize;
            for token in &query_tokens {
                if let Some(index) = tokens[position..]
                    .iter()
                    .position(|candidate| candidate == token)
                {
                    matched += 1;
                    position += index + 1;
                }
            }
            best = best.max(0.65 * matched as f64 / query_tokens.len() as f64);
        }
    }
    best
}

fn tokenize_community_text(value: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in value.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() {
            current.push(ch);
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// 合并当前页结果到查询级已见列表；返回本页应展示的条目。
/// 与 Tauri 聚合器一致：mcmod_id 精确优先，缺失时用归一化标题兜底；下载量更高的一侧作为主体。
pub(crate) fn merge_community_page(
    seen: &mut Vec<CommunityItem>,
    items: Vec<CommunityItem>,
) -> Vec<CommunityItem> {
    let mut page = Vec::new();
    for incoming in items {
        let existing_index = seen
            .iter()
            .position(|existing| same_community_project(existing, &incoming));
        if let Some(index) = existing_index {
            let page_index = page
                .iter()
                .position(|existing| same_community_project(existing, &incoming));
            merge_community_item(&mut seen[index], incoming);
            if let Some(page_index) = page_index {
                page[page_index] = seen[index].clone();
            }
        } else {
            seen.push(incoming.clone());
            page.push(incoming);
        }
    }
    page
}

fn same_community_project(left: &CommunityItem, right: &CommunityItem) -> bool {
    if let (Some(left_id), Some(right_id)) = (left.project.mcmod_id, right.project.mcmod_id) {
        return left_id == right_id;
    }
    let left_title = normalize_community_title(&left.project.title);
    if left_title.is_empty() {
        return false;
    }
    left_title == normalize_community_title(&right.project.title)
}

fn merge_community_item(existing: &mut CommunityItem, incoming: CommunityItem) {
    let incoming_wins = incoming.project.downloads > existing.project.downloads
        || (incoming.project.downloads == existing.project.downloads
            && incoming.source == "curseforge"
            && existing.source == "modrinth");
    if incoming_wins {
        let mut merged = incoming;
        fill_missing_metadata(&existing.project, &mut merged.project);
        *existing = merged;
    } else {
        fill_missing_metadata(&incoming.project, &mut existing.project);
    }
}

fn fill_missing_metadata(from: &CommunitySearchResult, to: &mut CommunitySearchResult) {
    if to.mcmod_id.is_none() {
        to.mcmod_id = from.mcmod_id;
    }
    if to.title_zh.is_none() {
        to.title_zh = from.title_zh.clone();
    }
    if to.translated.is_none() {
        to.translated = from.translated.clone();
    }
}

/// 归一化：小写并去掉所有非字母数字字符；中文等 Unicode 字母保留。
fn normalize_community_title(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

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

/// 快照/预发布判定：与 Tauri 详情页的筛选口径一致。
pub(crate) fn is_snapshot_version(version: &str) -> bool {
    let lower = version.to_ascii_lowercase();
    if lower.contains("snapshot")
        || lower.contains("candidate")
        || lower.contains("pre")
        || lower.contains("rc")
    {
        return true;
    }
    let bytes = lower.as_bytes();
    bytes.windows(4).any(|window| {
        window[0].is_ascii_digit()
            && window[1].is_ascii_digit()
            && window[2] == b'w'
            && window[3].is_ascii_digit()
    })
}

/// 主版本归类："1.20.4" → "1.20"；无 major.minor 前缀（快照等）原样保留。
pub(crate) fn major_version(version: &str) -> String {
    let prefix: String = version
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    let mut parts = prefix.split('.');
    match (parts.next(), parts.next()) {
        (Some(major), Some(minor)) if !major.is_empty() && !minor.is_empty() => {
            format!("{major}.{minor}")
        }
        _ => version.to_string(),
    }
}

fn release_segments(version: &str) -> Option<Vec<u32>> {
    if is_snapshot_version(version) {
        return None;
    }
    let prefix: String = version
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    if prefix.is_empty() {
        return None;
    }
    Some(
        prefix
            .split('.')
            .filter(|part| !part.is_empty())
            .map(|part| part.parse::<u32>().unwrap_or(0))
            .collect(),
    )
}

fn compare_segments_desc(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
    let len = a.len().max(b.len());
    for index in 0..len {
        let left = a.get(index).copied().unwrap_or(0);
        let right = b.get(index).copied().unwrap_or(0);
        match right.cmp(&left) {
            std::cmp::Ordering::Equal => {}
            other => return other,
        }
    }
    std::cmp::Ordering::Equal
}

fn highest_release_version(version: &CommunityVersion, release_only: bool) -> Option<Vec<u32>> {
    version
        .game_versions
        .iter()
        .filter(|game| !release_only || !is_snapshot_version(game))
        .filter_map(|game| release_segments(game))
        .max_by(|a, b| compare_segments_desc(a, b).reverse())
}

/// 版本文件声明的 MC 版本；开启“仅正式版”时剔除快照/预发布。
pub(crate) fn shown_game_versions(versions: &[String], release_only: bool) -> Vec<String> {
    versions
        .iter()
        .filter(|version| !release_only || !is_snapshot_version(version))
        .cloned()
        .collect()
}

fn loader_family(loader: &str) -> Option<&'static str> {
    match loader.to_ascii_lowercase().as_str() {
        "fabric" | "forge" | "neoforge" | "quilt" => Some("mod"),
        "bukkit" | "paper" | "purpur" | "spigot" | "folia" | "velocity" | "bungeecord"
        | "waterfall" => Some("plugin"),
        "datapack" => Some("datapack"),
        "iris" | "optifine" | "canvas" | "vanilla" => Some("shader"),
        "minecraft" => Some("resourcepack"),
        _ => None,
    }
}

fn allowed_family(tab: DownloadTab, family: &str) -> bool {
    match tab {
        DownloadTab::Mod => family == "mod",
        DownloadTab::Datapack => family == "datapack",
        DownloadTab::Resourcepack => family == "resourcepack" || family == "shader",
        DownloadTab::Shaderpack => family == "shader" || family == "resourcepack",
        DownloadTab::Modpack => family == "mod",
        DownloadTab::Vanilla | DownloadTab::Worlds => true,
    }
}

/// 版本文件是否属于当前下载入口；空/未知 loader 保留，避免误杀旧文件。
pub(crate) fn version_matches_tab(tab: DownloadTab, loaders: &[String]) -> bool {
    if loaders.is_empty() || matches!(tab, DownloadTab::Vanilla | DownloadTab::Worlds) {
        return true;
    }
    let families: Vec<Option<&'static str>> =
        loaders.iter().map(|loader| loader_family(loader)).collect();
    if families
        .iter()
        .flatten()
        .any(|family| allowed_family(tab, family))
    {
        return true;
    }
    families.iter().all(Option::is_none)
}

/// 社区项目标题/简介的本地化口径：列表与详情共用，受翻译开关控制。
pub(crate) struct CommunityProjectText {
    pub title: String,
    pub english: Option<String>,
    pub description: String,
}

pub(crate) fn community_project_text(
    title: &str,
    title_zh: Option<&str>,
    description: &str,
    translated: Option<&str>,
    show_zh: bool,
) -> CommunityProjectText {
    if !show_zh {
        return CommunityProjectText {
            title: title.to_string(),
            english: None,
            description: description.to_string(),
        };
    }
    CommunityProjectText {
        title: title_zh
            .filter(|value| !value.is_empty())
            .unwrap_or(title)
            .to_string(),
        english: title_zh
            .filter(|value| !value.is_empty())
            .map(|_| title.to_string()),
        description: translated
            .filter(|value| !value.is_empty())
            .unwrap_or(description)
            .to_string(),
    }
}

#[cfg(test)]
mod project_text_tests {
    use super::community_project_text;

    #[test]
    fn translation_off_uses_original_text() {
        let text = community_project_text(
            "Just Enough Items",
            Some("JEI物品管理器"),
            "Items",
            Some("物品"),
            false,
        );
        assert_eq!(text.title, "Just Enough Items");
        assert_eq!(text.english, None);
        assert_eq!(text.description, "Items");
    }

    #[test]
    fn translation_on_prefers_chinese_with_english_suffix() {
        let text = community_project_text(
            "Just Enough Items",
            Some("JEI物品管理器"),
            "Items",
            Some("物品"),
            true,
        );
        assert_eq!(text.title, "JEI物品管理器");
        assert_eq!(text.english.as_deref(), Some("Just Enough Items"));
        assert_eq!(text.description, "物品");
    }

    #[test]
    fn missing_translation_falls_back_to_original() {
        let text = community_project_text("Sodium", None, "Rendering", None, true);
        assert_eq!(text.title, "Sodium");
        assert_eq!(text.english, None);
        assert_eq!(text.description, "Rendering");
    }
}

/// 详情行展示的 loader：Mod 只显示 mod 族，光影只显示 shader 族。
pub(crate) fn display_loaders(tab: DownloadTab, loaders: &[String]) -> Vec<String> {
    match tab {
        DownloadTab::Mod | DownloadTab::Modpack => loaders
            .iter()
            .filter(|loader| loader_family(loader) == Some("mod"))
            .cloned()
            .collect(),
        DownloadTab::Shaderpack => loaders
            .iter()
            .filter(|loader| loader_family(loader) == Some("shader"))
            .cloned()
            .collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn is_mod_loader(loader: &str) -> bool {
    loader_family(loader) == Some("mod")
}

/// Quilt 实例兼容 Fabric 文件；其余精确匹配。
pub(crate) fn loader_accepts(target: &str, file_loader: &str) -> bool {
    let target = target.to_ascii_lowercase();
    let file_loader = file_loader.to_ascii_lowercase();
    file_loader == target || (target == "quilt" && file_loader == "fabric")
}

pub(crate) fn version_applies_to_target(
    version: &CommunityVersion,
    target_mc: &str,
    target_loader: &str,
) -> bool {
    let loader_ok = version.loaders.is_empty()
        || version
            .loaders
            .iter()
            .any(|loader| loader_accepts(target_loader, loader));
    let mc_ok =
        version.game_versions.is_empty() || version.game_versions.iter().any(|mc| mc == target_mc);
    loader_ok && mc_ok
}

pub(crate) fn has_declared_incompat(version: &CommunityVersion) -> bool {
    version
        .dependencies
        .iter()
        .any(|dependency| dependency.relation == "incompatible")
}

pub(crate) fn required_project_ids(version: &CommunityVersion) -> Vec<String> {
    let mut seen = HashSet::new();
    version
        .dependencies
        .iter()
        .filter(|dependency| dependency.relation == "required" && !dependency.project_id.is_empty())
        .filter(|dependency| seen.insert(dependency.project_id.clone()))
        .map(|dependency| dependency.project_id.clone())
        .collect()
}

/// 依赖项目是否适用于目标实例；文件自身不适用时按声明原样展示。
pub(crate) fn dependency_applies_to_target(
    dependency: &CommunityDependencyItem,
    version: &CommunityVersion,
    target_mc: &str,
    target_loader: &str,
) -> bool {
    if target_loader.is_empty()
        || dependency.loaders.is_empty()
        || !version_applies_to_target(version, target_mc, target_loader)
    {
        return true;
    }
    dependency
        .loaders
        .iter()
        .any(|loader| loader_accepts(target_loader, loader))
}

/// 详情页本地筛选 + 排序：最高正式 MC 版本降序 → release/beta/alpha → 发布时间降序。
pub(crate) fn sorted_versions<'a>(
    versions: &'a [CommunityVersion],
    tab: DownloadTab,
    loader_filter: &str,
    game_filter: &str,
    release_only: bool,
) -> Vec<&'a CommunityVersion> {
    let mut rows: Vec<(&CommunityVersion, Option<Vec<u32>>)> = versions
        .iter()
        .filter(|version| version_matches_tab(tab, &version.loaders))
        .filter(|version| {
            loader_filter.is_empty()
                || version
                    .loaders
                    .iter()
                    .any(|loader| loader_accepts(loader_filter, loader))
        })
        .filter(|version| {
            game_filter.is_empty()
                || shown_game_versions(&version.game_versions, release_only)
                    .iter()
                    .any(|game| major_version(game) == game_filter)
        })
        .map(|version| (version, highest_release_version(version, release_only)))
        .collect();
    rows.sort_by(|(left, left_mc), (right, right_mc)| {
        match (left_mc, right_mc) {
            (Some(left_mc), Some(right_mc)) => {
                let by_game = compare_segments_desc(left_mc, right_mc);
                if by_game != std::cmp::Ordering::Equal {
                    return by_game;
                }
            }
            (None, Some(_)) => return std::cmp::Ordering::Greater,
            (Some(_), None) => return std::cmp::Ordering::Less,
            (None, None) => {}
        }
        let type_order = |kind: &str| match kind {
            "release" => 0,
            "beta" => 1,
            "alpha" => 2,
            _ => 3,
        };
        type_order(&left.version_type)
            .cmp(&type_order(&right.version_type))
            .then_with(|| right.date_published.cmp(&left.date_published))
    });
    rows.into_iter().map(|(version, _)| version).collect()
}

pub(crate) fn loader_filter_options(
    versions: &[CommunityVersion],
    tab: DownloadTab,
) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for version in versions {
        for loader in display_loaders(tab, &version.loaders) {
            if !values.contains(&loader) {
                values.push(loader);
            }
        }
    }
    let order = |loader: &str| match loader {
        "fabric" => 0,
        "forge" => 1,
        "neoforge" => 2,
        "quilt" => 3,
        "iris" => 4,
        "optifine" => 5,
        _ => 6,
    };
    values.sort_by_key(|loader| order(loader));
    values
}

pub(crate) fn game_filter_options(
    versions: &[CommunityVersion],
    tab: DownloadTab,
    loader_filter: &str,
    release_only: bool,
) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for version in versions {
        if !version_matches_tab(tab, &version.loaders) {
            continue;
        }
        if !loader_filter.is_empty()
            && !version
                .loaders
                .iter()
                .any(|loader| loader_accepts(loader_filter, loader))
        {
            continue;
        }
        for game in shown_game_versions(&version.game_versions, release_only) {
            let major = major_version(&game);
            if !values.contains(&major) {
                values.push(major);
            }
        }
    }
    values.sort_by(|a, b| {
        let left = release_segments(a).unwrap_or_default();
        let right = release_segments(b).unwrap_or_default();
        compare_segments_desc(&left, &right)
    });
    values
}

#[cfg(test)]
mod detail_tests {
    use super::{
        display_loaders, is_snapshot_version, major_version, sorted_versions,
        version_applies_to_target, version_matches_tab,
    };
    use crate::ui::pages::download::DownloadTab;
    use elytra_domain::game::community::CommunityVersion;

    fn version(id: &str, mc: &str, loader: &str, kind: &str, date: &str) -> CommunityVersion {
        CommunityVersion {
            version_id: id.into(),
            version_number: id.into(),
            game_versions: vec![mc.into()],
            game_version_range: None,
            loaders: vec![loader.into()],
            filename: format!("{id}.jar"),
            download_url: String::new(),
            file_size: 0,
            sha1: None,
            date_published: date.into(),
            downloads: 0,
            version_type: kind.into(),
            dependencies: Vec::new(),
        }
    }

    #[test]
    fn major_version_keeps_snapshot_without_prefix() {
        assert_eq!(major_version("1.20.4"), "1.20");
        assert_eq!(major_version("26.3-snapshot-8"), "26.3");
        assert!(is_snapshot_version("24w14a"));
        assert!(is_snapshot_version("26.3-snapshot-8"));
        assert!(!is_snapshot_version("26.3"));
    }

    #[test]
    fn tab_filter_keeps_matching_and_unknown_loaders() {
        assert!(version_matches_tab(DownloadTab::Mod, &["neoforge".into()]));
        assert!(!version_matches_tab(DownloadTab::Mod, &["iris".into()]));
        assert!(version_matches_tab(DownloadTab::Mod, &[]));
        assert!(version_matches_tab(DownloadTab::Mod, &["custom".into()]));
        assert_eq!(
            display_loaders(DownloadTab::Mod, &["neoforge".into(), "iris".into()]),
            vec!["neoforge"]
        );
    }

    #[test]
    fn target_compat_accepts_quilt_fabric_and_exact_mc() {
        let file = version("a", "1.20.4", "fabric", "release", "2024-01-01");
        assert!(version_applies_to_target(&file, "1.20.4", "quilt"));
        assert!(version_applies_to_target(&file, "1.20.4", "fabric"));
        assert!(!version_applies_to_target(&file, "1.20.1", "fabric"));
        assert!(!version_applies_to_target(&file, "1.20.4", "forge"));
    }

    #[test]
    fn sorting_prefers_highest_release_then_stable_then_newest() {
        let versions = vec![
            version("old", "1.20.1", "fabric", "release", "2024-01-01"),
            version("snapshot", "24w14a", "fabric", "release", "2025-01-01"),
            version("new-beta", "1.21", "fabric", "beta", "2025-02-01"),
            version("new-release", "1.21", "fabric", "release", "2024-12-01"),
            version("newer", "1.21.1", "fabric", "alpha", "2025-03-01"),
        ];
        let ids: Vec<&str> = sorted_versions(&versions, DownloadTab::Mod, "", "", true)
            .iter()
            .map(|version| version.version_id.as_str())
            .collect();
        assert_eq!(
            ids,
            vec!["newer", "new-release", "new-beta", "old", "snapshot"]
        );

        let filtered: Vec<&str> = sorted_versions(&versions, DownloadTab::Mod, "", "1.21", true)
            .iter()
            .map(|version| version.version_id.as_str())
            .collect();
        assert_eq!(filtered, vec!["newer", "new-release", "new-beta"]);
    }
}

#[cfg(test)]
mod search_dedup_tests {
    use super::{CommunityItem, merge_community_page};
    use elytra_domain::game::community::CommunitySearchResult;

    fn project(
        id: &str,
        title: &str,
        mcmod_id: Option<u32>,
        downloads: u64,
    ) -> CommunitySearchResult {
        CommunitySearchResult {
            id: id.into(),
            title: title.into(),
            title_zh: None,
            mcmod_id,
            description: String::new(),
            translated: None,
            loaders: Vec::new(),
            game_version_range: None,
            author: String::new(),
            downloads,
            updated_at: None,
            icon_url: None,
            page_url: String::new(),
            category: None,
        }
    }

    #[test]
    fn merges_by_mcmod_id_and_keeps_richer_metadata() {
        let mut cf = project("cf", "Fresh Animations", Some(42), 100);
        cf.title_zh = Some("新鲜动画".into());
        let mut mr = project("mr", "Fresh Animations", Some(42), 200);
        mr.translated = Some("translated".into());
        let mut seen = Vec::new();
        let page = merge_community_page(
            &mut seen,
            vec![
                CommunityItem {
                    project: cf,
                    source: "curseforge",
                },
                CommunityItem {
                    project: mr,
                    source: "modrinth",
                },
            ],
        );
        assert_eq!(page.len(), 1);
        assert_eq!(page[0].source, "modrinth");
        assert_eq!(page[0].project.downloads, 200);
        assert_eq!(page[0].project.title_zh.as_deref(), Some("新鲜动画"));
        assert_eq!(page[0].project.translated.as_deref(), Some("translated"));
    }

    #[test]
    fn merges_normalized_title_without_ids() {
        let mut seen = Vec::new();
        let page = merge_community_page(
            &mut seen,
            vec![
                CommunityItem {
                    project: project("a", "Fresh Animations", None, 10),
                    source: "curseforge",
                },
                CommunityItem {
                    project: project("b", "fresh-animations!", None, 20),
                    source: "modrinth",
                },
            ],
        );
        assert_eq!(page.len(), 1);
        assert_eq!(page[0].source, "modrinth");
    }

    #[test]
    fn different_mcmod_ids_are_not_merged_by_title() {
        let mut seen = Vec::new();
        let page = merge_community_page(
            &mut seen,
            vec![
                CommunityItem {
                    project: project("a", "Same Name", Some(1), 10),
                    source: "curseforge",
                },
                CommunityItem {
                    project: project("b", "Same Name", Some(2), 20),
                    source: "modrinth",
                },
            ],
        );
        assert_eq!(page.len(), 2);
    }

    #[test]
    fn duplicate_already_seen_on_previous_page_is_not_repeated() {
        let mut seen = Vec::new();
        let first = merge_community_page(
            &mut seen,
            vec![CommunityItem {
                project: project("a", "Fresh Animations", None, 10),
                source: "curseforge",
            }],
        );
        assert_eq!(first.len(), 1);
        let second = merge_community_page(
            &mut seen,
            vec![CommunityItem {
                project: project("b", "fresh animations", None, 20),
                source: "modrinth",
            }],
        );
        assert!(second.is_empty());
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].source, "modrinth");
    }
}

#[cfg(test)]
mod aggregate_tests {
    use super::{CommunityAggregateState, CommunityItem, sort_community_items};
    use elytra_domain::game::community::CommunitySearchResult;

    fn item(id: &str, title: &str, downloads: u64, source: &'static str) -> CommunityItem {
        CommunityItem {
            project: CommunitySearchResult {
                id: id.into(),
                title: title.into(),
                title_zh: None,
                mcmod_id: None,
                description: String::new(),
                translated: None,
                loaders: Vec::new(),
                game_version_range: None,
                author: String::new(),
                downloads,
                updated_at: None,
                icon_url: None,
                page_url: String::new(),
                category: None,
            },
            source,
        }
    }

    #[test]
    fn aggregate_dedups_and_pages_without_repeats() {
        let mut state = CommunityAggregateState::default();
        state.merge_batch(vec![
            item("a", "Fresh Animations", 10, "curseforge"),
            item("b", "fresh-animations", 20, "modrinth"),
            item("c", "Other Pack", 5, "curseforge"),
        ]);
        assert_eq!(state.items.len(), 2);
        state.done = [true, true];
        state.totals = [2, 2];

        let first = state.page_items(1, 1);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].project.id, "b");
        assert!(state.has_more());
        let second = state.page_items(2, 1);
        assert_eq!(second.len(), 1);
        assert_ne!(second[0].project.id, first[0].project.id);
        assert!(!state.has_more());
        assert_eq!(state.page_items(1, 1)[0].project.id, first[0].project.id);
    }

    #[test]
    fn aggregate_needs_source_window_before_next_page() {
        let mut state = CommunityAggregateState::default();
        state.merge_batch(vec![
            item("a", "A", 1, "curseforge"),
            item("b", "B", 2, "modrinth"),
        ]);
        state.shown_count = 1;
        state.offsets = [1, 1];
        assert!(state.needs_more(2, 1));
        state.offsets = [2, 2];
        assert!(!state.needs_more(2, 1));
    }

    #[test]
    fn relevance_sort_prefers_exact_title_over_downloads() {
        let mut items = vec![
            item("many", "Other Mod", 1_000_000, "curseforge"),
            item("exact", "Fresh Animations", 10, "modrinth"),
        ];
        sort_community_items(&mut items, "Fresh Animations", "relevance");
        assert_eq!(items[0].project.id, "exact");
    }
}
