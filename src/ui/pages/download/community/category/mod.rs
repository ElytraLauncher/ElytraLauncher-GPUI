//! 社区分类页：通用搜索表单 + 结果列表（Mod / 整合包 / 数据包 / 资源包 / 光影 / 地图）。

use super::tags::{
    DATAPACK_TAGS, MOD_TAGS, MODPACK_TAGS, RESOURCEPACK_TAGS, SHADER_TAGS, TagOption, WORLD_TAGS,
};
use super::*;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::community_item::community_item;
use crate::ui::components::controls;
use crate::ui::ds::button::{ButtonSize, ButtonTone, action_button, button as ui_button};
use crate::ui::ds::feedback::{Alert, AlertTone, alert};
use crate::ui::ds::field::{FieldRow, field_row};
use crate::ui::ds::icon::IconName;
use crate::ui::ds::scroll::{Scrollbar, ScrollbarAxis};
use crate::ui::ds::state::{EmptyState, empty_state};
use crate::ui::ds::state::{StateView, error_state};
use crate::ui::ds::surface::{Surface, border_color};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::format::{format_error_full, format_error_text};

mod filters;
mod pager;

use filters::*;
use pager::*;

const FILTER_BUTTON_MIN_W: f32 = 88.0;
const PAGER_MIN_H: f32 = 46.0;

pub(crate) fn page(
    shell: &Shell,
    tab: DownloadTab,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let Some(state) = shell.community_state(tab) else {
        return shell.download_placeholder(tab);
    };
    let viewport_w = f32::from(window.viewport_size().width);
    let nav_w =
        (viewport_w * size::PAGE_NAV_RATIO).clamp(size::PAGE_NAV_MIN_W, size::PAGE_NAV_MAX_W);
    let available = (viewport_w - nav_w - spacing::N24 * 2.0).max(320.);
    let label = tab.label();
    let title = t!("download.search.title", category = label).to_string();

    let mut source_options = vec![("all".to_string(), t!("download.search.all").to_string())];
    if tag_supports(&state.tag, "curseforge") {
        source_options.push(("curseforge".to_string(), "CurseForge".to_string()));
    }
    if tag_supports(&state.tag, "modrinth") {
        source_options.push(("modrinth".to_string(), "Modrinth".to_string()));
    }
    let source_label = match state.source.as_str() {
        "curseforge" => "CurseForge".to_string(),
        "modrinth" => "Modrinth".to_string(),
        _ => t!("download.search.all").to_string(),
    };
    let source_select = bound_select(
        shell,
        "cs-source",
        FilterKey::Source,
        source_label,
        source_options,
        tab,
        cx,
    );

    let version_options: Vec<(String, String)> =
        std::iter::once((String::new(), t!("download.search.allVersions").to_string()))
            .chain(
                shell
                    .install
                    .vanilla_versions
                    .iter()
                    .filter(|version| version.r#type == "release")
                    .map(|version| (version.id.clone(), version.id.clone())),
            )
            .collect();
    let version_label = if state.game_version.is_empty() {
        t!("download.search.allVersions").to_string()
    } else {
        state.game_version.clone()
    };
    let version_select = bound_select(
        shell,
        "cs-version",
        FilterKey::Version,
        version_label,
        version_options,
        tab,
        cx,
    );

    let loader_select = if tab == DownloadTab::Mod {
        let loader_options = vec![
            (
                "all".to_string(),
                t!("download.search.allLoaders").to_string(),
            ),
            ("fabric".to_string(), "Fabric".to_string()),
            ("quilt".to_string(), "Quilt".to_string()),
            ("forge".to_string(), "Forge".to_string()),
            ("neoforge".to_string(), "NeoForge".to_string()),
        ];
        let loader_label = if state.loader == "all" {
            t!("download.search.allLoaders").to_string()
        } else {
            state.loader.clone()
        };
        Some(bound_select(
            shell,
            "cs-loader",
            FilterKey::Loader,
            loader_label,
            loader_options,
            tab,
            cx,
        ))
    } else {
        None
    };

    let tag_options: Vec<(String, String)> = tags_for(tab)
        .iter()
        .map(|tag| (tag.value.to_string(), t!(tag.label_key).to_string()))
        .collect();
    let tag_label = tags_for(tab)
        .iter()
        .find(|tag| tag.value == state.tag)
        .map(|tag| t!(tag.label_key).to_string())
        .unwrap_or_else(|| t!("download.search.all").to_string());
    let tag_select = bound_select(
        shell,
        "cs-tag",
        FilterKey::Tag,
        tag_label,
        tag_options,
        tab,
        cx,
    );

    let sort_options = vec![
        (
            "relevance".to_string(),
            t!("download.search.sortRelevance").to_string(),
        ),
        (
            "downloads".to_string(),
            t!("download.search.sortDownloads").to_string(),
        ),
        (
            "updated".to_string(),
            t!("download.search.sortUpdated").to_string(),
        ),
    ];
    let sort_label = match state.sort.as_str() {
        "downloads" => t!("download.search.sortDownloads").to_string(),
        "updated" => t!("download.search.sortUpdated").to_string(),
        _ => t!("download.search.sortRelevance").to_string(),
    };
    let sort_select = bound_select(
        shell,
        "cs-sort",
        FilterKey::Sort,
        sort_label,
        sort_options,
        tab,
        cx,
    );

    let search_button = ui_button("cs-search", ButtonTone::Primary, state.searching, cx)
        .h(px(size::CONTROL_H))
        .min_w(px(FILTER_BUTTON_MIN_W))
        .px(px(spacing::N16))
        .justify_center()
        .flex_none()
        .activate(cx, move |this, _, cx| {
            if let Some(state) = this
                .community
                .searches
                .get_mut(tab.community_index().unwrap_or(0))
            {
                state.page = 1;
            }
            this.search_community_category(tab, cx);
            cx.notify();
        })
        .child(if state.searching {
            t!("download.search.searching").to_string()
        } else {
            t!("download.search.submit").to_string()
        });
    let reset_button = ui_button("cs-reset", ButtonTone::Secondary, false, cx)
        .h(px(size::CONTROL_H))
        .min_w(px(FILTER_BUTTON_MIN_W))
        .px(px(spacing::N16))
        .justify_center()
        .flex_none()
        .activate(cx, move |this, window, cx| {
            this.reset_community_category(tab, window, cx);
        })
        .child(t!("download.search.reset").to_string());
    let import_button = (tab == DownloadTab::Modpack).then(|| {
        action_button(
            "cs-import-local",
            Some(IconName::FolderOpen),
            t!("download.search.importLocal").to_string(),
            ButtonTone::Secondary,
            ButtonSize::Md,
            false,
            cx,
        )
        .h(px(size::CONTROL_H))
        .min_w(px(FILTER_BUTTON_MIN_W))
        .px(px(spacing::N16))
        .justify_center()
        .flex_none()
        .activate(cx, |this, window, cx| {
            let game_dir = this.game_dir.clone();
            this.import_modpack(game_dir, window, cx);
        })
    });

    let mut source_holder = Some(source_select);
    let mut sort_holder = Some(sort_select);
    let mut name_row = div()
        .flex()
        .items_center()
        .min_w(px(0.))
        .gap(px(spacing::N8))
        .child(filter_field(
            shell,
            t!("download.search.name").to_string(),
            controls::text_field(shell, &state.input),
            3.0,
        ));
    if tab == DownloadTab::Mod {
        if let Some(source) = source_holder.take() {
            name_row = name_row.child(filter_field(
                shell,
                t!("download.search.source").to_string(),
                source,
                1.0,
            ));
        }
        if let Some(sort) = sort_holder.take() {
            name_row = name_row.child(filter_field(
                shell,
                t!("download.search.sort").to_string(),
                sort,
                1.0,
            ));
        }
    }
    let mut filter_row = div()
        .flex()
        .items_center()
        .w_full()
        .min_w(px(0.))
        .gap(px(spacing::N8));
    if tab != DownloadTab::Worlds
        && tab != DownloadTab::Mod
        && let Some(source) = source_holder.take()
    {
        filter_row = filter_row.child(filter_field(
            shell,
            t!("download.search.source").to_string(),
            source,
            1.0,
        ));
    }
    filter_row = filter_row.child(filter_field(
        shell,
        t!("download.search.version").to_string(),
        version_select,
        1.0,
    ));
    if let Some(loader) = loader_select {
        filter_row = filter_row.child(filter_field(
            shell,
            t!("download.search.loader").to_string(),
            loader,
            1.0,
        ));
    }
    filter_row = filter_row.child(filter_field(
        shell,
        t!("download.search.tag").to_string(),
        tag_select,
        1.0,
    ));
    if tab != DownloadTab::Mod
        && let Some(sort) = sort_holder.take()
    {
        filter_row = filter_row.child(filter_field(
            shell,
            t!("download.search.sort").to_string(),
            sort,
            1.0,
        ));
    }

    let search_section = div()
        .flex()
        .flex_col()
        .flex_none()
        .w_full()
        .min_w(px(0.))
        .border_b_1()
        .border_color(border_color(cx))
        .child(
            div().px(px(spacing::N16)).py(px(spacing::N12)).child(
                Text::new(title)
                    .size(TextSize::Md)
                    .weight(FontWeight::SEMIBOLD),
            ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .p(px(spacing::N12))
                .child(name_row)
                .child(filter_row)
                .child({
                    let mut actions = div()
                        .flex()
                        .items_center()
                        .w_full()
                        .min_w(px(0.))
                        .gap(px(spacing::N10));
                    actions = actions.justify_end();
                    if let Some(import_button) = import_button {
                        actions = actions.child(import_button);
                    }
                    actions.child(search_button).child(reset_button)
                }),
        );

    let fills_body =
        state.error.is_some() || state.searching || !state.searched || state.results.is_empty();
    let source_all = state.source == "all";

    let result_body: AnyElement = if let Some(error) = &state.error {
        error_state(shell, format_error_full(error))
    } else if state.searching {
        StateView::loading(t!("download.search.searchingHint", category = tab.label()).to_string())
            .into_any_element()
    } else if !state.searched {
        empty_state(
            shell,
            EmptyState::text(t!("download.search.idleHint", category = tab.label()).to_string())
                .icon(tab.icon()),
        )
    } else if state.results.is_empty() {
        empty_state(
            shell,
            EmptyState::text(t!("download.search.emptyHint", category = tab.label()).to_string())
                .icon(tab.icon()),
        )
    } else {
        let loader = state.loader.clone();
        let game_version = state.game_version.clone();
        let rows: Vec<AnyElement> = state
            .results
            .iter()
            .map(|item| {
                let project = item.project.clone();
                let source = item.source;
                let loader = loader.clone();
                let game_version = game_version.clone();
                community_item(
                    shell,
                    SharedString::from(format!("cs-item-{}-{}", tab.label(), item.project.id)),
                    &item.project,
                    item.source,
                    source_all,
                    cx.listener(move |this, _, _, cx| {
                        this.open_community_detail(
                            project.clone(),
                            source,
                            tab,
                            loader.clone(),
                            game_version.clone(),
                            cx,
                        );
                    }),
                    cx,
                )
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w(px(0.))
            .gap(px(spacing::N2))
            .p(px(spacing::N6))
            .children(rows)
            .into_any_element()
    };

    let footer = (!fills_body).then(|| {
        let total_pages = state.total.div_ceil(30).max(1) as u32;
        let pager_el = if source_all {
            pager(
                shell,
                tab,
                state.page,
                total_pages,
                true,
                state.has_more,
                cx,
            )
        } else {
            pager(
                shell,
                tab,
                state.page,
                total_pages,
                false,
                state.page < total_pages,
                cx,
            )
        };
        let count_label = t!(
            if source_all {
                "download.search.resultCountAtLeast"
            } else {
                "download.search.resultCountExact"
            },
            count = state.total
        )
        .to_string();
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w_full()
            .min_h(px(PAGER_MIN_H))
            .px(px(spacing::N16))
            .py(px(spacing::N8))
            .border_t_1()
            .border_color(border_color(cx))
            .child(pager_el)
            .child(
                div().absolute().right(px(spacing::N16)).child(
                    Text::new(count_label)
                        .size(TextSize::Sm)
                        .tone(TextTone::Tertiary),
                ),
            )
            .into_any_element()
    });

    let partial_banner = state.partial_error.as_ref().map(|message| {
        alert(
            shell,
            Alert::banner(AlertTone::Warning, format_error_text(message)).bordered(),
        )
    });

    let mut results_section = div()
        .flex()
        .flex_col()
        .w_full()
        .min_w(px(0.))
        .children(partial_banner)
        .child(result_body);
    if fills_body {
        results_section = results_section.flex_1();
    }

    Surface::card()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w(px(available))
        .min_w(px(0.))
        .overflow_hidden()
        .child(search_section)
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .child(
                    div()
                        .id("community-list-scroll")
                        .track_scroll(&shell.download.scroll)
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_none()
                                .w_full()
                                .min_h_full()
                                .pr(px(spacing::N16))
                                .child(results_section),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .child(
                            Scrollbar::new(&shell.download.scroll)
                                .id("community-list-bar")
                                .axis(ScrollbarAxis::Vertical)
                                .viewport_from_layout(),
                        ),
                ),
        )
        .children(footer)
        .into_any_element()
}

/// 结果分页：上一页 / 页码 / 下一页；聚合模式只知道是否还有更多。
/// 分页按钮可用性：首/尾页与聚合模式的 has_more 共同决定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PagerControls {
    prev_disabled: bool,
    next_disabled: bool,
}
