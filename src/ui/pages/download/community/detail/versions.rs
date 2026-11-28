//! 版本文件卡：本地筛选、文件选择与下载入口。

use std::rc::Rc;

use elytra_domain::game::community::CommunityVersion;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::community_detail::format_community_error;
use crate::app::model::community::{
    CommunityDetailState, display_loaders, game_filter_options, loader_filter_options,
    shown_game_versions,
};
use crate::ui::components::badge::{Badge, BadgeTone, badge};
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, button_sized, icon_action,
};
use crate::ui::components::controls;
use crate::ui::components::feedback::{Alert, AlertTone, alert, loading_line};
use crate::ui::components::loader_badge::{loader_badge, loader_label};
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::format::{fmt_datetime, fmt_size};
use crate::ui::pages::download::DownloadTab;
use crate::ui::theme::*;

pub(super) fn card(
    shell: &Shell,
    detail: &CommunityDetailState,
    versions: &[&CommunityVersion],
    cx: &mut Context<Shell>,
) -> AnyElement {
    let palette = shell.palette;
    let release_only = shell.settings.download.show_release_only;

    let mut refresh = icon_action(
        shell,
        "cd-refresh-versions",
        IconName::RefreshCw,
        IconActionTone::Neutral,
        size::ICON_BOX_XL,
        cx,
    );
    if detail.versions_loading {
        refresh = refresh.opacity(0.45).cursor_not_allowed();
    }
    let refresh = refresh.on_click(cx.listener(|this, _, _, cx| {
        this.load_community_detail_versions(true, cx);
    }));

    let has_download = detail
        .selected_file()
        .map(|file| !file.download_url.is_empty())
        .unwrap_or(false);
    let download_disabled =
        detail.selected_version.is_none() || !has_download || detail.download_busy;
    let download_tooltip = if detail.selected_version.is_none() {
        t!("download.detail.selectVersionTooltip").to_string()
    } else if !has_download {
        t!("download.detail.noDirectDownload").to_string()
    } else if detail.tab == DownloadTab::Modpack {
        t!("download.detail.installTooltip").to_string()
    } else {
        t!("download.detail.downloadTooltip").to_string()
    };
    let mut download = button_sized(
        shell,
        "cd-download-selected",
        ButtonTone::Primary,
        ButtonSize::Sm,
        download_disabled,
        cx,
    )
    .flex_none()
    .w(px(size::ICON_BOX_XL))
    .h(px(size::ICON_BOX_XL))
    .px(px(0.))
    .tip(download_tooltip);
    if download_disabled {
        download = download.cursor_not_allowed();
    } else {
        download = download.on_click(cx.listener(|this, _, _, cx| {
            this.submit_community_download(cx);
        }));
    }
    let download = download.child(
        Icon::new(IconName::Download)
            .size(px(size::ICON_MD))
            .text_color(rgba(palette.text_inverse)),
    );

    let mut loader_select: Option<AnyElement> = None;
    if detail.tab == DownloadTab::Mod {
        let mut options = vec![(String::new(), t!("download.search.allLoaders").to_string())];
        options.extend(
            loader_filter_options(&detail.versions, detail.tab)
                .into_iter()
                .map(|loader| (loader.clone(), loader_label(&loader))),
        );
        let values: Vec<String> = options.iter().map(|(value, _)| value.clone()).collect();
        let label = if detail.loader_filter.is_empty() {
            t!("download.search.allLoaders").to_string()
        } else {
            loader_label(&detail.loader_filter)
        };
        let select = controls::select_field(
            shell,
            "cd-loader-filter",
            label,
            options,
            Rc::new(move |index, this, cx| {
                let Some(value) = values.get(index).cloned() else {
                    return;
                };
                this.set_community_loader_filter(value, cx);
            }),
            cx,
        );
        loader_select = Some(
            div()
                .w(px(142.))
                .flex_none()
                .child(select)
                .into_any_element(),
        );
    }

    let mut game_options = vec![(String::new(), t!("download.search.allVersions").to_string())];
    game_options.extend(
        game_filter_options(
            &detail.versions,
            detail.tab,
            &detail.loader_filter,
            release_only,
        )
        .into_iter()
        .map(|game| (game.clone(), game)),
    );
    let game_values: Vec<String> = game_options
        .iter()
        .map(|(value, _)| value.clone())
        .collect();
    let game_label = if detail.game_filter.is_empty() {
        t!("download.search.allVersions").to_string()
    } else {
        detail.game_filter.clone()
    };
    let game_select = controls::select_field(
        shell,
        "cd-game-filter",
        game_label,
        game_options,
        Rc::new(move |index, this, cx| {
            let Some(value) = game_values.get(index).cloned() else {
                return;
            };
            this.set_community_game_filter(value, cx);
        }),
        cx,
    );
    let game_select = div()
        .w(px(132.))
        .flex_none()
        .child(game_select)
        .into_any_element();

    let count_label = t!(
        "download.detail.versionCount",
        count = versions.len().to_string()
    )
    .to_string();

    let body: AnyElement = if detail.versions_loading {
        loading_line(shell, t!("download.detail.loadingVersions").to_string())
    } else if let Some(error) = &detail.versions_error {
        let message = format_community_error(error);
        div()
            .id("cd-versions-error")
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(spacing::N8))
            .flex_1()
            .min_h(px(160.))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(palette.border_default))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.load_community_detail_versions(true, cx);
            }))
            .child(
                Icon::new(IconName::CircleAlert)
                    .size(px(size::ICON_LG))
                    .text_color(rgba(palette.danger)),
            )
            .child(
                div()
                    .text_size(px(font::BASE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(palette.text_primary))
                    .child(t!("download.detail.versionsLoadFailed").to_string()),
            )
            .child(
                div()
                    .text_size(px(font::SM))
                    .text_color(rgba(palette.danger))
                    .text_align(TextAlign::Center)
                    .child(message),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("download.detail.clickToRetry").to_string()),
            )
            .into_any_element()
    } else if detail.versions.is_empty() {
        empty_text(
            shell,
            t!(if detail.raw_version_count > 0 {
                "download.detail.noFilesForTab"
            } else {
                "download.detail.noVersions"
            })
            .to_string(),
        )
    } else if versions.is_empty() {
        empty_text(shell, t!("download.detail.noMatchingVersions").to_string())
    } else {
        let mut rows: Vec<AnyElement> = Vec::with_capacity(versions.len() * 2);
        for (index, version) in versions.iter().enumerate() {
            if index > 0 {
                rows.push(
                    div()
                        .w_full()
                        .h(px(1.))
                        .flex_none()
                        .bg(rgba(palette.border_default))
                        .into_any_element(),
                );
            }
            rows.push(version_row(shell, detail, version, cx));
        }
        div()
            .id("cd-version-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scrollbar()
            .children(rows)
            .into_any_element()
    };

    let missing_download = detail
        .selected_file()
        .is_some_and(|file| file.download_url.is_empty());
    let warning = missing_download.then(|| {
        alert(
            shell,
            Alert::banner(
                AlertTone::Warning,
                t!("download.detail.noDirectDownload").to_string(),
            ),
        )
    });

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.))
        .min_h(px(0.))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(rgba(palette.border_default))
        .bg(rgba(palette.surface_card))
        .p(px(spacing::N12))
        .px(px(spacing::N16))
        .gap(px(spacing::N8))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .w_full()
                .pb(px(spacing::N8))
                .border_b_1()
                .border_color(rgba(palette.border_default))
                .child(
                    div()
                        .flex_none()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.text_primary))
                        .child(t!("download.detail.versionFiles").to_string()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(font::XS))
                        .text_color(rgba(palette.text_tertiary))
                        .child(format!("| {count_label}")),
                )
                .children(loader_select)
                .child(game_select)
                .child(div().flex_1())
                .child(refresh)
                .child(download),
        )
        .children(warning)
        .child(shell.switch_in(
            SharedString::from(format!(
                "cd-versions-{}-{}-{}",
                detail.loader_filter, detail.game_filter, release_only as u8
            )),
            div().flex().flex_col().flex_1().min_h_0().child(body),
        ))
        .into_any_element()
}

fn empty_text(shell: &Shell, text: String) -> AnyElement {
    div()
        .flex()
        .flex_1()
        .min_h(px(160.))
        .items_center()
        .justify_center()
        .p(px(spacing::N24))
        .text_size(px(font::BASE))
        .text_color(rgba(shell.palette.text_tertiary))
        .child(text)
        .into_any_element()
}

fn version_row(
    shell: &Shell,
    detail: &CommunityDetailState,
    version: &CommunityVersion,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let palette = shell.palette;
    let selected = detail.selected_version.as_deref() == Some(version.version_id.as_str());
    let loaders = display_loaders(detail.tab, &version.loaders);
    let mut loader_row = div().flex().items_center().gap(px(spacing::N4));
    for loader in &loaders {
        loader_row = loader_row.child(loader_badge(shell, loader));
    }
    let release_only = shell.settings.download.show_release_only;
    let game_tags: Vec<AnyElement> = if let Some(range) = &version.game_version_range {
        vec![badge(
            shell,
            Badge::new(range.clone(), BadgeTone::Neutral).tiny(),
        )]
    } else {
        let shown = shown_game_versions(&version.game_versions, release_only);
        let mut tags: Vec<AnyElement> = shown
            .iter()
            .take(3)
            .map(|game| badge(shell, Badge::new(game.clone(), BadgeTone::Neutral).tiny()))
            .collect();
        if shown.len() > 3 {
            tags.push(badge(
                shell,
                Badge::new(format!("+{}", shown.len() - 3), BadgeTone::Neutral).tiny(),
            ));
        }
        tags
    };
    let mut name_row = div()
        .flex()
        .items_center()
        .gap(px(spacing::N6))
        .w_full()
        .min_w(px(0.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_size(px(font::SM))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba(palette.text_primary))
                .child(version.filename.clone()),
        );
    if version.version_type == "alpha" {
        name_row = name_row.child(badge(shell, Badge::new("alpha", BadgeTone::Danger).tiny()));
    } else if version.version_type == "beta" {
        name_row = name_row.child(badge(
            shell,
            Badge::new("beta", BadgeTone::Color(palette.warning)).tiny(),
        ));
    }

    let version_id = version.version_id.clone();
    let mut row = div()
        .id(SharedString::from(format!("cd-version-{version_id}")))
        .flex()
        .items_center()
        .gap(px(spacing::N10))
        .w_full()
        .min_w(px(0.))
        .px(px(spacing::N10))
        .py(px(spacing::N8))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(if selected {
            palette.brand
        } else {
            color::TRANSPARENT
        }))
        .cursor_pointer()
        .hover(|style| style.bg(rgba(palette.surface_hover)))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.select_community_version(version_id.clone(), cx);
        }));
    if selected {
        row = row.bg(rgba(palette.brand_bg));
    }
    row.child(
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N3))
            .flex_1()
            .min_w(px(0.))
            .child(name_row)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N4))
                    .w_full()
                    .min_w(px(0.))
                    .child(loader_row)
                    .child(div().flex_1())
                    .children(game_tags),
            ),
    )
    .child(
        div()
            .flex()
            .flex_col()
            .items_end()
            .gap(px(spacing::N3))
            .flex_none()
            .child(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_tertiary))
                    .child(fmt_datetime(&version.date_published)),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_tertiary))
                    .child(fmt_size(version.file_size)),
            ),
    )
    .into_any_element()
}
