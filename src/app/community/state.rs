//! 社区分类搜索状态：每个资源分类独立保存筛选、页码与结果。

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::ui::ds::input::InputState;
use elytra_domain::game::community::CommunitySearchResult;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::community::detail_state::{CommunityDetailState, CommunityDownloadState};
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
