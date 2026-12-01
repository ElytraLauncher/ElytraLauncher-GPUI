//! 社区分类搜索：单源或双源聚合，结果按分类状态独立保存。

use std::time::Duration;

use super::*;
use crate::app::model::community::{
    CommunityAggregateState, CommunityCategoryState, CommunityItem, merge_community_page,
    sort_community_items,
};
use crate::ui::pages::download::DownloadTab;
use elytra_domain::game::community::{CommunitySearchPage, SearchQuery, search_community};
use futures::StreamExt;

const AGG_PAGE_SIZE: usize = 40;

#[derive(Clone)]
struct AggregateParams {
    query: String,
    game_version: String,
    loader: Option<String>,
    tag: Option<String>,
    sort: String,
    category: String,
}

impl AggregateParams {
    fn query(&self, offset: u64, page_size: u32) -> SearchQuery {
        SearchQuery {
            query: self.query.clone(),
            game_version: (!self.game_version.is_empty()).then(|| self.game_version.clone()),
            loader: self.loader.clone(),
            category: Some(self.category.clone()),
            tag: self.tag.clone(),
            sort: Some(self.sort.clone()),
            offset,
            page_size,
        }
    }
}

struct SearchOutcome {
    items: Vec<CommunityItem>,
    total: u64,
    partial: bool,
    aggregate: Option<CommunityAggregateState>,
    has_more: bool,
}

async fn aggregate_page(
    mut state: CommunityAggregateState,
    params: &AggregateParams,
    page: usize,
    translate: bool,
) -> Result<(CommunityAggregateState, Vec<CommunityItem>, bool), String> {
    let mut last_error = None;
    let mut stale = 0u8;
    while state.needs_more(page, AGG_PAGE_SIZE) {
        let before = state.items.len();
        let done = state.done;
        let offsets = state.offsets;
        let cf = async {
            if done[0] {
                None
            } else {
                let query = params.query(offsets[0], AGG_PAGE_SIZE as u32);
                Some((
                    0usize,
                    search_community("curseforge", &query, translate)
                        .await
                        .map_err(|error| error.to_string()),
                ))
            }
        };
        let mr = async {
            if done[1] {
                None
            } else {
                let query = params.query(offsets[1], AGG_PAGE_SIZE as u32);
                Some((
                    1usize,
                    search_community("modrinth", &query, translate)
                        .await
                        .map_err(|error| error.to_string()),
                ))
            }
        };
        let (cf, mr) = tokio::join!(cf, mr);
        let mut batch = Vec::new();
        for (index, result) in [cf, mr].into_iter().flatten() {
            match result {
                Ok(page) => {
                    state.totals[index] = page.total;
                    state.offsets[index] += page.items.len() as u64;
                    if page.items.is_empty() || state.offsets[index] >= state.totals[index] {
                        state.done[index] = true;
                    }
                    let source = if index == 0 { "curseforge" } else { "modrinth" };
                    batch.extend(
                        page.items
                            .into_iter()
                            .map(|project| CommunityItem { project, source }),
                    );
                }
                Err(error) => {
                    state.done[index] = true;
                    state.partial = true;
                    last_error = Some(error);
                }
            }
        }
        if !batch.is_empty() {
            state.merge_batch(batch);
            sort_community_items(&mut state.items, &params.query, &params.sort);
        }
        if state.items.len() == before {
            stale += 1;
            if stale >= 3 {
                break;
            }
        } else {
            stale = 0;
        }
    }
    if state.items.is_empty()
        && state.done[0]
        && state.done[1]
        && let Some(error) = last_error
    {
        return Err(error);
    }
    let items = state.page_items(page as u32, AGG_PAGE_SIZE);
    let partial = state.partial;
    Ok((state, items, partial))
}

impl Shell {
    pub(crate) fn community_state(&self, tab: DownloadTab) -> Option<&CommunityCategoryState> {
        tab.community_index()
            .and_then(|index| self.community_searches.get(index))
    }

    pub(crate) fn search_community_category(&mut self, tab: DownloadTab, cx: &mut Context<Self>) {
        let Some(index) = tab.community_index() else {
            return;
        };
        let Some(state) = self.community_searches.get(index) else {
            return;
        };
        // 查询、筛选、翻页都回到列表顶部，固定分页条不跟着旧位置跳动。
        self.download_scroll.set_offset(point(px(0.), px(0.)));
        // 不因上一次请求未返回而丢弃新筛选：序号会淘汰旧响应；否则连点筛选会一直等旧查询。
        let query = state.input.read(cx).value().trim().to_string();
        let source = if tab == DownloadTab::Worlds {
            "curseforge".to_string()
        } else {
            state.source.clone()
        };
        let game_version = state.game_version.clone();
        let loader = if tab == DownloadTab::Mod && state.loader != "all" {
            Some(state.loader.clone())
        } else {
            None
        };
        let tag = if state.tag.is_empty() {
            None
        } else {
            Some(state.tag.clone())
        };
        let sort = state.sort.clone();
        let page = state.page.max(1);
        let reset_dedup = page == 1 || page <= state.dedup_page;
        let is_all = source == "all";
        let aggregate = if is_all {
            if page == 1 {
                CommunityAggregateState::default()
            } else {
                state.aggregate.clone()
            }
        } else {
            CommunityAggregateState::default()
        };
        let params = AggregateParams {
            query,
            game_version,
            loader,
            tag,
            sort,
            category: tab.community_category().to_string(),
        };
        let seq = state.search_seq.wrapping_add(1);
        let translate = self.settings.download.translate_mode == "zh";
        if let Some(state) = self.community_searches.get_mut(index) {
            state.searching = true;
            state.searched = true;
            state.error = None;
            state.partial_error = None;
            state.search_seq = seq;
        }
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = elytra_domain::util::block_on(async move {
                if is_all {
                    let (aggregate, items, partial) =
                        aggregate_page(aggregate, &params, page as usize, translate).await?;
                    let total = aggregate.known_total();
                    let has_more = aggregate.has_more();
                    Ok(SearchOutcome {
                        items,
                        total,
                        partial,
                        aggregate: Some(aggregate),
                        has_more,
                    })
                } else {
                    let offset = (page as u64 - 1) * 30;
                    let page: CommunitySearchPage =
                        search_community(&source, &params.query(offset, 30), translate)
                            .await
                            .map_err(|error| error.to_string())?;
                    let source_label = if source == "curseforge" {
                        "curseforge"
                    } else {
                        "modrinth"
                    };
                    let has_more = page
                        .items
                        .len()
                        .checked_add(offset as usize)
                        .is_some_and(|loaded| loaded < page.total as usize);
                    Ok(SearchOutcome {
                        items: page
                            .items
                            .into_iter()
                            .map(|project| CommunityItem {
                                project,
                                source: source_label,
                            })
                            .collect(),
                        total: page.total,
                        partial: false,
                        aggregate: None,
                        has_more,
                    })
                }
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.network").to_string()));
            this.update(cx, |this, cx| {
                let mut icon_urls = Vec::new();
                if let Some(state) = this.community_searches.get_mut(index)
                    && state.search_seq == seq
                {
                    state.searching = false;
                    match result {
                        Ok(SearchOutcome {
                            items,
                            total,
                            partial,
                            aggregate,
                            has_more,
                        }) => {
                            let items = if let Some(aggregate) = aggregate {
                                state.aggregate = aggregate;
                                state.dedup_seen.clear();
                                state.dedup_page = page;
                                items
                            } else {
                                if reset_dedup {
                                    state.dedup_seen.clear();
                                }
                                let items = merge_community_page(&mut state.dedup_seen, items);
                                state.dedup_page = page;
                                items
                            };
                            icon_urls = items
                                .iter()
                                .filter_map(|item| item.project.icon_url.clone())
                                .collect();
                            state.results = items;
                            state.total = total;
                            state.has_more = has_more;
                            state.error = None;
                            state.partial_error =
                                partial.then(|| t!("download.search.partialSource").to_string());
                        }
                        Err(error) => {
                            state.results.clear();
                            state.dedup_seen.clear();
                            state.dedup_page = 0;
                            state.aggregate = CommunityAggregateState::default();
                            state.has_more = false;
                            state.total = 0;
                            state.error = Some(error);
                            state.partial_error = None;
                        }
                    }
                }
                if !icon_urls.is_empty() {
                    this.load_community_icons(icon_urls, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn reset_community_category(
        &mut self,
        tab: DownloadTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = tab.community_index() else {
            return;
        };
        if let Some(state) = self.community_searches.get_mut(index) {
            state
                .input
                .update(cx, |input, cx| input.set_value("", window, cx));
            state.source = if tab == DownloadTab::Worlds {
                "curseforge".into()
            } else {
                "all".into()
            };
            state.game_version.clear();
            state.loader = if tab == DownloadTab::Mod {
                "all".into()
            } else {
                String::new()
            };
            state.tag.clear();
            state.sort = "relevance".into();
            state.page = 1;
            state.total = 0;
            state.results.clear();
            state.dedup_seen.clear();
            state.dedup_page = 0;
            state.aggregate = CommunityAggregateState::default();
            state.has_more = false;
            state.searching = false;
            state.searched = false;
            state.error = None;
            state.partial_error = None;
            state.search_seq = state.search_seq.wrapping_add(1);
        }
        self.search_community_category(tab, cx);
        cx.notify();
    }
}

fn decode_icon(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let image = image::load_from_memory(bytes).ok()?;
    let rgba = image.to_rgba8();
    let width = rgba.width().min(64);
    let height = rgba.height().min(64);
    let rgba = image::imageops::resize(&rgba, width, height, image::imageops::FilterType::Triangle);
    let mut raw = rgba.into_raw();
    for pixel in raw.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let buffer = image::RgbaImage::from_raw(width, height, raw)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// 内存图标上限：64×64 RGBA 约 16 KiB/张，256 张约 4 MiB。
const COMMUNITY_ICON_CACHE_MAX: usize = 256;

impl Shell {
    /// 命中缓存时同步刷新 LRU；渲染阶段只读 Shell，因此顺序用 RefCell 维护。
    pub(crate) fn community_icon(&self, url: &str) -> Option<Arc<RenderImage>> {
        let image = self.community_icons.get(url)?.clone();
        self.touch_community_icon(url);
        Some(image)
    }

    fn touch_community_icon(&self, url: &str) {
        let mut order = self.community_icon_lru.borrow_mut();
        if order.back().is_some_and(|entry| entry == url) {
            return;
        }
        if let Some(index) = order.iter().position(|entry| entry == url) {
            order.remove(index);
        }
        order.push_back(url.to_string());
    }

    fn cache_community_icon(&mut self, url: String, image: Arc<RenderImage>) {
        self.community_icons.insert(url.clone(), image);
        self.touch_community_icon(&url);
        while self.community_icon_lru.borrow().len() > COMMUNITY_ICON_CACHE_MAX {
            let evicted = self.community_icon_lru.borrow_mut().pop_front();
            let Some(evicted) = evicted else {
                break;
            };
            self.community_icons.remove(&evicted);
        }
    }
}

impl Shell {
    /// 加载社区结果图标：仅进程内缓存，并发抓取；每完成一张就立即通知重绘。
    pub(crate) fn load_community_icons(&mut self, urls: Vec<String>, cx: &mut Context<Self>) {
        let mut pending = Vec::new();
        for url in urls {
            if url.is_empty()
                || !url.starts_with("http")
                || self.community_icons.contains_key(&url)
                || self.community_icon_pending.contains(&url)
            {
                continue;
            }
            self.community_icon_pending.insert(url.clone());
            pending.push(url);
        }
        if pending.is_empty() {
            return;
        }
        let (tx, mut rx) = futures::channel::mpsc::unbounded();
        std::thread::spawn(move || {
            elytra_domain::util::block_on(async move {
                let fetches = futures::stream::iter(pending.into_iter().map(|url| {
                    let tx = tx.clone();
                    async move {
                        // 与 Tauri IconImage 探针一致：单次 5s，超时或失败再试一次。
                        let mut bytes = None;
                        for _ in 0..2 {
                            let attempt = async {
                                let response = elytra_domain::downloader::fetcher::http()
                                    .get(&url)
                                    .send()
                                    .await
                                    .ok()?;
                                if !response.status().is_success() {
                                    return None;
                                }
                                response.bytes().await.ok()
                            };
                            if let Ok(data) =
                                tokio::time::timeout(Duration::from_secs(5), attempt).await
                                && let Some(data) = data
                            {
                                bytes = Some(data);
                                break;
                            }
                        }
                        let image = bytes.as_deref().and_then(decode_icon);
                        let _ = tx.unbounded_send((url, image));
                    }
                }))
                .buffer_unordered(6);
                fetches.for_each(|_| async {}).await;
            });
        });
        cx.spawn(async move |this, cx| {
            while let Some((url, image)) = rx.next().await {
                this.update(cx, |this, cx| {
                    this.community_icon_pending.remove(&url);
                    if let Some(image) = image {
                        this.cache_community_icon(url, image);
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }
}
