//! 社区资源条目：图标、标题、来源、下载量、简介、Loader 与版本范围。
//! 所有社区分类共用；点击行为由调用方传入。

use elytra_domain::game::community::CommunitySearchResult;
use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::model::community::community_project_text;
use crate::ui::components::badge::{Badge, BadgeTone, badge};
use crate::ui::components::community_parts::{ProjectAvatarSpec, project_avatar, source_badge};
use crate::ui::components::loader_badge::loader_badge;
use crate::ui::ds::divider::Divider;
use crate::ui::ds::surface::hover_row;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::format::fmt_count;
use crate::ui::theme::*;

pub(crate) fn community_item(
    shell: &Shell,
    id: SharedString,
    project: &CommunitySearchResult,
    source: &'static str,
    show_source: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let show_zh = shell.settings.download.translate_mode == "zh";
    let text = community_project_text(
        &project.title,
        project.title_zh.as_deref(),
        &project.description,
        project.translated.as_deref(),
        show_zh,
    );
    let title = text.title;
    let english = text.english;
    let description = text.description;
    let mut loaders = div().flex().items_center().gap(px(spacing::N4));
    for loader in &project.loaders {
        loaders = loaders.child(loader_badge(shell, loader));
    }

    let row = hover_row(id, cx)
        .rounded(px(0.))
        .flex()
        .items_center()
        .w_full()
        .min_w(px(0.))
        .overflow_hidden()
        .gap(px(spacing::N12))
        .px(px(spacing::N14))
        .py(px(spacing::N8))
        .cursor_pointer()
        .on_click(on_click)
        .child(project_avatar(
            shell,
            ProjectAvatarSpec {
                url: project.icon_url.clone(),
                size: 32.,
                radius: radius::SM,
                fallback_icon: Some(IconName::Box),
                icon_size: 20.,
                fallback_bg: 0x9CA3AF33,
                fallback_fg: 0x9CA3AFFF,
            },
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .w_full()
                        .gap(px(spacing::N8))
                        .min_w(px(0.))
                        .overflow_hidden()
                        .child(
                            Text::new(title)
                                .size(TextSize::Base)
                                .weight(FontWeight::SEMIBOLD)
                                .flex_none()
                                .max_w(relative(0.5))
                                .min_w(px(0.))
                                .truncate(),
                        )
                        .children(english.map(|english| {
                            Text::new(format!(" | {english}"))
                                .size(TextSize::Xs)
                                .tone(TextTone::Tertiary)
                                .flex_none()
                                .max_w(relative(0.3))
                                .min_w(px(0.))
                                .truncate()
                        }))
                        .child(div().flex_1())
                        .children(show_source.then(|| source_badge(shell, source, cx)))
                        .child(
                            Text::new(
                                t!(
                                    "download.search.downloads",
                                    count = fmt_count(project.downloads)
                                )
                                .to_string(),
                            )
                            .size(TextSize::Xs)
                            .tone(TextTone::Tertiary)
                            .flex_none(),
                        ),
                )
                .child(
                    Text::new(description)
                        .size(TextSize::Sm)
                        .tone(TextTone::Secondary)
                        .w_full()
                        .max_w(relative(1.0))
                        .min_w(px(0.))
                        .overflow_hidden()
                        .truncate(),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .w_full()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .gap(px(spacing::N6))
                        .child(loaders)
                        .child(div().flex_1())
                        .children(project.game_version_range.clone().map(|range| {
                            badge(shell, Badge::new(range, BadgeTone::Neutral).tiny())
                        })),
                ),
        );

    div()
        .w_full()
        .min_w(px(0.))
        .child(row)
        .child(Divider::horizontal())
        .into_any_element()
}
