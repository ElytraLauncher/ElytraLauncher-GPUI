//! 社区分类页：通用搜索表单 + 结果列表（Mod / 整合包 / 数据包 / 资源包 / 光影 / 地图）。

use super::tags::{
    DATAPACK_TAGS, MOD_TAGS, MODPACK_TAGS, RESOURCEPACK_TAGS, SHADER_TAGS, TagOption, WORLD_TAGS,
};
use super::*;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::components::community_item::community_item;
use crate::ui::components::controls;
use crate::ui::format::format_error_text;

fn tag_supports(tag: &str, source: &str) -> bool {
    if tag.is_empty() || source == "all" {
        return true;
    }
    let (curseforge, modrinth) = tag.split_once('/').unwrap_or((tag, ""));
    match source {
        "curseforge" => !curseforge.is_empty(),
        "modrinth" => !modrinth.is_empty(),
        _ => true,
    }
}

fn tags_for(tab: DownloadTab) -> &'static [TagOption] {
    match tab {
        DownloadTab::Mod => MOD_TAGS,
        DownloadTab::Modpack => MODPACK_TAGS,
        DownloadTab::Datapack => DATAPACK_TAGS,
        DownloadTab::Resourcepack => RESOURCEPACK_TAGS,
        DownloadTab::Shaderpack => SHADER_TAGS,
        DownloadTab::Worlds => WORLD_TAGS,
        DownloadTab::Vanilla => &[],
    }
}

pub(crate) fn page(
    shell: &Shell,
    tab: DownloadTab,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let Some(state) = shell.community_state(tab) else {
        return shell.download_placeholder(tab);
    };
    let palette = shell.palette;
    let available =
        (f32::from(window.viewport_size().width) - size::DOWNLOAD_NAV_W - spacing::N24 * 2.0)
            .max(320.);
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
    let source_values: Vec<String> = source_options
        .iter()
        .map(|(value, _)| value.clone())
        .collect();
    let source_select = controls::select_field(
        shell,
        "cs-source",
        source_label,
        source_options,
        std::rc::Rc::new(move |index, this, cx| {
            if let Some(value) = source_values.get(index) {
                if let Some(state) = this
                    .community_searches
                    .get_mut(tab.community_index().unwrap_or(0))
                {
                    state.source = value.clone();
                    state.page = 1;
                }
                this.search_community_category(tab, cx);
            }
        }),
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
    let version_values: Vec<String> = version_options
        .iter()
        .map(|(value, _)| value.clone())
        .collect();
    let version_select = controls::select_field(
        shell,
        "cs-version",
        version_label,
        version_options,
        std::rc::Rc::new(move |index, this, cx| {
            if let Some(value) = version_values.get(index) {
                if let Some(state) = this
                    .community_searches
                    .get_mut(tab.community_index().unwrap_or(0))
                {
                    state.game_version = value.clone();
                    state.page = 1;
                }
                this.search_community_category(tab, cx);
            }
        }),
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
        let loader_values: Vec<String> = loader_options
            .iter()
            .map(|(value, _)| value.clone())
            .collect();
        Some(controls::select_field(
            shell,
            "cs-loader",
            loader_label,
            loader_options,
            std::rc::Rc::new(move |index, this, cx| {
                if let Some(value) = loader_values.get(index) {
                    if let Some(state) = this
                        .community_searches
                        .get_mut(tab.community_index().unwrap_or(0))
                    {
                        state.loader = value.clone();
                        state.page = 1;
                    }
                    this.search_community_category(tab, cx);
                }
            }),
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
    let tag_values: Vec<String> = tag_options.iter().map(|(value, _)| value.clone()).collect();
    let tag_select = controls::select_field(
        shell,
        "cs-tag",
        tag_label,
        tag_options,
        std::rc::Rc::new(move |index, this, cx| {
            if let Some(value) = tag_values.get(index) {
                if let Some(state) = this
                    .community_searches
                    .get_mut(tab.community_index().unwrap_or(0))
                {
                    state.tag = value.clone();
                    if !tag_supports(&state.tag, &state.source) {
                        state.source = "all".to_string();
                    }
                    state.page = 1;
                }
                this.search_community_category(tab, cx);
            }
        }),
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
    let sort_values: Vec<String> = sort_options
        .iter()
        .map(|(value, _)| value.clone())
        .collect();
    let sort_select = controls::select_field(
        shell,
        "cs-sort",
        sort_label,
        sort_options,
        std::rc::Rc::new(move |index, this, cx| {
            if let Some(value) = sort_values.get(index) {
                if let Some(state) = this
                    .community_searches
                    .get_mut(tab.community_index().unwrap_or(0))
                {
                    state.sort = value.clone();
                    state.page = 1;
                }
                this.search_community_category(tab, cx);
            }
        }),
        cx,
    );

    let search_button = ui_button(shell, "cs-search", ButtonTone::Primary, state.searching, cx)
        .h(px(size::INPUT_H))
        .px(px(spacing::N16))
        .flex_none()
        .activate(cx, move |this, _, cx| {
            if let Some(state) = this
                .community_searches
                .get_mut(tab.community_index().unwrap_or(0))
            {
                state.page = 1;
            }
            this.search_community_category(tab, cx);
            cx.notify();
        })
        .child(t!("download.search.submit").to_string());
    let reset_button = ui_button(shell, "cs-reset", ButtonTone::Secondary, false, cx)
        .h(px(size::INPUT_H))
        .px(px(spacing::N16))
        .flex_none()
        .activate(cx, move |this, window, cx| {
            this.reset_community_category(tab, window, cx);
        })
        .child(t!("download.search.reset").to_string());

    let field_label = |label: String| {
        div()
            .flex_none()
            .text_size(px(font::SM))
            .text_color(rgba(palette.text_secondary))
            .child(label)
    };
    let mut source_holder = Some(source_select);
    let mut sort_holder = Some(sort_select);
    let mut name_row = div()
        .flex()
        .items_center()
        .min_w(px(0.))
        .gap(px(spacing::N8))
        .child(field_label(t!("download.search.name").to_string()))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(controls::text_field(shell, &state.input)),
        );
    if tab == DownloadTab::Mod {
        name_row = name_row
            .child(field_label(t!("download.search.source").to_string()))
            .child(
                div().w(px(130.)).child(
                    source_holder
                        .take()
                        .unwrap_or_else(|| div().into_any_element()),
                ),
            )
            .child(field_label(t!("download.search.sort").to_string()))
            .child(
                div().w(px(100.)).child(
                    sort_holder
                        .take()
                        .unwrap_or_else(|| div().into_any_element()),
                ),
            );
    }
    let mut filter_row = div()
        .flex()
        .items_center()
        .w_full()
        .min_w(px(0.))
        .gap(px(spacing::N8));
    if tab != DownloadTab::Worlds && tab != DownloadTab::Mod {
        filter_row = filter_row
            .child(field_label(t!("download.search.source").to_string()))
            .child(
                div().flex_1().min_w(px(0.)).child(
                    source_holder
                        .take()
                        .unwrap_or_else(|| div().into_any_element()),
                ),
            );
    }
    filter_row = filter_row
        .child(field_label(t!("download.search.version").to_string()))
        .child(div().flex_1().min_w(px(0.)).child(version_select));
    if let Some(loader) = loader_select {
        filter_row = filter_row
            .child(field_label(t!("download.search.loader").to_string()))
            .child(div().flex_1().min_w(px(0.)).child(loader));
    }
    filter_row = filter_row
        .child(field_label(t!("download.search.tag").to_string()))
        .child(div().flex_1().min_w(px(0.)).child(tag_select));
    if tab != DownloadTab::Mod {
        filter_row = filter_row
            .child(field_label(t!("download.search.sort").to_string()))
            .child(
                div().flex_1().min_w(px(0.)).child(
                    sort_holder
                        .take()
                        .unwrap_or_else(|| div().into_any_element()),
                ),
            );
    }

    let search_card = div()
        .flex()
        .flex_col()
        .w(px(available))
        .min_w(px(0.))
        .rounded(px(radius::MD))
        .bg(rgba(palette.surface_card))
        .border_1()
        .border_color(rgba(palette.border_default))
        .overflow_hidden()
        .child(
            div()
                .px(px(spacing::N16))
                .py(px(spacing::N12))
                .text_size(px(font::MD))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(palette.text_primary))
                .child(title),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .p(px(spacing::N12))
                .child(name_row)
                .child(filter_row)
                .child(
                    div()
                        .flex()
                        .min_w(px(0.))
                        .justify_end()
                        .gap(px(spacing::N10))
                        .child(search_button)
                        .child(reset_button),
                ),
        );

    let result_body: AnyElement = if let Some(error) = &state.error {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(spacing::N8))
            .py(px(spacing::N32))
            .text_size(px(font::SM))
            .text_color(rgba(palette.danger))
            .child(Icon::new(IconName::Info).size(px(32.)))
            .child(format_error_text(error))
            .into_any_element()
    } else if state.searching {
        div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(spacing::N8))
            .py(px(spacing::N32))
            .child(gpui_kit::component::spinner::Spinner::new())
            .child(
                div()
                    .text_size(px(font::SM))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("download.search.searchingHint", category = tab.label()).to_string()),
            )
            .into_any_element()
    } else if !state.searched {
        empty_state(
            tab,
            t!("download.search.idleHint", category = tab.label()).to_string(),
            palette,
        )
    } else if state.results.is_empty() {
        empty_state(
            tab,
            t!("download.search.emptyHint", category = tab.label()).to_string(),
            palette,
        )
    } else {
        let source_all = state.source == "all";
        let rows: Vec<AnyElement> = state
            .results
            .iter()
            .map(|item| {
                let url = item.project.page_url.clone();
                community_item(
                    shell,
                    SharedString::from(format!("cs-item-{}-{}", tab.label(), item.project.id)),
                    &item.project,
                    item.source,
                    source_all,
                    cx.listener(move |_this, _, _, cx| {
                        cx.open_url(&url);
                        cx.notify();
                    }),
                )
            })
            .collect();
        let total_pages = state.total.div_ceil(30).max(1) as u32;
        let pager = if total_pages > 1 {
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(spacing::N8))
                .px(px(spacing::N12))
                .py(px(spacing::N8))
                .child(
                    ui_button(shell, "cs-prev", ButtonTone::Secondary, state.page <= 1, cx)
                        .h(px(size::BUTTON_H_SM))
                        .activate(cx, move |this, _, cx| {
                            if let Some(state) = this
                                .community_searches
                                .get_mut(tab.community_index().unwrap_or(0))
                            {
                                state.page = state.page.saturating_sub(1).max(1);
                            }
                            this.search_community_category(tab, cx);
                        })
                        .child(t!("download.search.prev").to_string()),
                )
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(palette.text_tertiary))
                        .child(format!("{} / {}", state.page, total_pages)),
                )
                .child(
                    ui_button(
                        shell,
                        "cs-next",
                        ButtonTone::Secondary,
                        state.page >= total_pages,
                        cx,
                    )
                    .h(px(size::BUTTON_H_SM))
                    .activate(cx, move |this, _, cx| {
                        if let Some(state) = this
                            .community_searches
                            .get_mut(tab.community_index().unwrap_or(0))
                        {
                            state.page = state.page.saturating_add(1);
                        }
                        this.search_community_category(tab, cx);
                    })
                    .child(t!("download.search.next").to_string()),
                )
                .into_any_element()
        } else {
            div().into_any_element()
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
        let footer = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .min_h(px(46.))
            .px(px(spacing::N16))
            .py(px(spacing::N8))
            .child(pager)
            .child(
                div()
                    .absolute()
                    .right(px(spacing::N16))
                    .text_size(px(font::SM))
                    .text_color(rgba(palette.text_tertiary))
                    .child(count_label),
            );
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w(px(0.))
            .gap(px(spacing::N2))
            .p(px(spacing::N6))
            .children(rows)
            .child(footer)
            .into_any_element()
    };

    let partial_banner = state.partial_error.as_ref().map(|message| {
        div()
            .px(px(spacing::N16))
            .py(px(spacing::N8))
            .border_b_1()
            .border_color(rgba(palette.border_default))
            .bg(rgba(palette.warning_bg))
            .text_size(px(font::SM))
            .text_color(rgba(palette.warning))
            .child(message.clone())
            .into_any_element()
    });

    div()
        .flex()
        .flex_col()
        .gap(px(spacing::N12))
        .w(px(available))
        .min_w(px(0.))
        .overflow_hidden()
        .child(search_card)
        .child(
            div()
                .flex()
                .flex_col()
                .w(px(available))
                .min_w(px(0.))
                .rounded(px(radius::MD))
                .bg(rgba(palette.surface_card))
                .border_1()
                .border_color(rgba(palette.border_default))
                .overflow_hidden()
                .children(partial_banner)
                .child(result_body),
        )
        .into_any_element()
}

fn empty_state(tab: DownloadTab, hint: String, palette: Palette) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(spacing::N10))
        .py(px(spacing::N32))
        .child(
            Icon::new(tab.icon())
                .size(px(40.))
                .text_color(rgba(palette.text_tertiary)),
        )
        .child(
            div()
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_tertiary))
                .child(hint),
        )
        .into_any_element()
}
