//! 社区分类搜索：单源或双源聚合，结果按分类状态独立保存。

use std::time::Duration;

use super::*;
use crate::app::model::community::{CommunityCategoryState, CommunityItem, merge_community_page};
use crate::ui::pages::download::DownloadTab;
use elytra_domain::game::community::{CommunitySearchPage, SearchQuery, search_community};
use futures::StreamExt;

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
        if state.searching {
            return;
        }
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
        let sort = Some(state.sort.clone());
        let page = state.page.max(1);
        let reset_dedup = page == 1 || page <= state.dedup_page;
        let seq = state.search_seq.wrapping_add(1);
        let category = tab.community_category().to_string();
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
                let base = |source_offset: u64, page_size: u32| SearchQuery {
                    query: query.clone(),
                    game_version: if game_version.is_empty() {
                        None
                    } else {
                        Some(game_version.clone())
                    },
                    loader: loader.clone(),
                    category: Some(category.clone()),
                    tag: tag.clone(),
                    sort: sort.clone(),
                    offset: source_offset,
                    page_size,
                };
                if source == "all" {
                    let offset = (page as u64 - 1) * 15;
                    let q_modrinth = base(offset, 15);
                    let q_curseforge = base(offset, 15);
                    let (a, b) = tokio::join!(
                        search_community("modrinth", &q_modrinth, translate),
                        search_community("curseforge", &q_curseforge, translate),
                    );
                    let mut items = Vec::new();
                    let mut total = 0;
                    let mut last_error = None;
                    match a {
                        Ok(page) => {
                            total += page.total;
                            items.extend(page.items.into_iter().map(|project| CommunityItem {
                                project,
                                source: "modrinth",
                            }));
                        }
                        Err(error) => last_error = Some(error.to_string()),
                    }
                    match b {
                        Ok(page) => {
                            total += page.total;
                            items.extend(page.items.into_iter().map(|project| CommunityItem {
                                project,
                                source: "curseforge",
                            }));
                        }
                        Err(error) => last_error = Some(error.to_string()),
                    }
                    if items.is_empty()
                        && let Some(error) = last_error
                    {
                        return Err(error);
                    }
                    let partial = (last_error.is_some())
                        .then(|| t!("download.search.partialSource").to_string());
                    items.sort_by_key(|item| std::cmp::Reverse(item.project.downloads));
                    Ok((items, total, partial))
                } else {
                    let offset = (page as u64 - 1) * 30;
                    let page: CommunitySearchPage =
                        search_community(&source, &base(offset, 30), translate)
                            .await
                            .map_err(|error| error.to_string())?;
                    let source_label = if source == "curseforge" {
                        "curseforge"
                    } else {
                        "modrinth"
                    };
                    Ok((
                        page.items
                            .into_iter()
                            .map(|project| CommunityItem {
                                project,
                                source: source_label,
                            })
                            .collect(),
                        page.total,
                        None,
                    ))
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
                        Ok((items, total, partial)) => {
                            if reset_dedup {
                                state.dedup_seen.clear();
                            }
                            let mut items = merge_community_page(&mut state.dedup_seen, items);
                            items.sort_by_key(|item| std::cmp::Reverse(item.project.downloads));
                            state.dedup_page = page;
                            icon_urls = items
                                .iter()
                                .filter_map(|item| item.project.icon_url.clone())
                                .collect();
                            state.results = items;
                            state.total = total;
                            state.error = None;
                            state.partial_error = partial;
                        }
                        Err(error) => {
                            state.results.clear();
                            state.dedup_seen.clear();
                            state.dedup_page = 0;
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
            state.searching = false;
            state.searched = false;
            state.error = None;
            state.partial_error = None;
            state.search_seq = state.search_seq.wrapping_add(1);
        }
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
