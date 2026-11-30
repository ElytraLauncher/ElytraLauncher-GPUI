//! 详情页右侧前置依赖卡：必装依赖、已安装冲突与部分加载提示。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::scroll::ScrollableElement;
use elytra_domain::game::community::CommunityDependencyItem;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::community_detail::format_community_error;
use crate::app::model::community::{CommunityDetailState, required_project_ids};
use crate::ui::components::button::{IconActionTone, icon_action};
use crate::ui::components::community_parts::{ProjectAvatarSpec, project_avatar};
use crate::ui::components::feedback::loading_line;
use crate::ui::ds::divider::Divider;
use crate::ui::ds::surface::{Surface, hover_row};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::theme::*;

pub(super) fn card(
    shell: &Shell,
    detail: &CommunityDetailState,
    required: &[&CommunityDependencyItem],
    cx: &mut Context<Shell>,
) -> AnyElement {
    let selected = detail.selected_file();
    let required_ids = selected.map_or_else(Vec::default, required_project_ids);
    let missing = required_ids.len().saturating_sub(detail.deps.len());
    let count = if detail.deps_loading {
        required_ids.len()
    } else {
        required.len()
    };
    let mut refresh = icon_action(
        shell,
        "cd-refresh-deps",
        IconName::RefreshCw,
        IconActionTone::Neutral,
        size::ICON_BOX,
        cx,
    );
    if detail.deps_loading || detail.conflicts_loading {
        refresh = refresh.opacity(0.45).cursor_not_allowed();
    }
    let refresh = refresh.on_click(cx.listener(|this, _, _, cx| {
        this.load_community_detail_deps(true, cx);
        this.load_community_detail_conflicts(true, cx);
    }));

    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(spacing::N8))
        .flex_1()
        .min_h(px(0.));
    if let Some(report) = &detail.conflicts {
        if !report.conflicts.is_empty() {
            let mut warning = Surface::warning()
                .flex()
                .flex_col()
                .gap(px(spacing::N4))
                .p(px(spacing::N8))
                .rounded(px(radius::SM))
                .child(
                    Text::new(
                        t!(
                            "download.detail.incompatibleTitle",
                            count = report.conflicts.len().to_string()
                        )
                        .to_string(),
                    )
                    .size(TextSize::Xs)
                    .weight(FontWeight::SEMIBOLD)
                    .tone(TextTone::Warning),
                );
            for conflict in &report.conflicts {
                warning = warning.child(
                    Text::new(match conflict.version_label.as_str() {
                        "" => conflict.name.clone(),
                        version => format!("{} · {version}", conflict.name),
                    })
                    .size(TextSize::Xs)
                    .tone(TextTone::Warning),
                );
            }
            warning = warning.child(
                Text::new(t!("download.detail.incompatibleTip").to_string())
                    .size(TextSize::Xxs)
                    .line_height(font::LH_TIGHT)
                    .tone(TextTone::Tertiary),
            );
            body = body.child(warning);
        }
        for notice in &report.notices {
            body = body.child(
                Text::new(format_community_error(notice))
                    .size(TextSize::Xxs)
                    .line_height(font::LH_TIGHT)
                    .tone(TextTone::Tertiary),
            );
        }
        if !report.errors.is_empty() {
            body = body.child(
                Text::new(
                    t!(
                        "download.detail.conflictsPartial",
                        count = report.errors.len().to_string()
                    )
                    .to_string(),
                )
                .size(TextSize::Xxs)
                .tone(TextTone::Danger),
            );
        }
    }
    if !detail.conflicts_loading
        && let Some(error) = &detail.conflict_error
    {
        body = body.child(
            Text::new(format_community_error(error))
                .size(TextSize::Xxs)
                .tone(TextTone::Danger),
        );
    }
    if missing > 0 {
        body = body.child(
            div()
                .id("cd-deps-missing")
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.load_community_detail_deps(true, cx);
                }))
                .child(
                    Icon::new(IconName::CircleAlert)
                        .size(px(size::ICON_SM))
                        .text_color(rgba(Tone::Warning.color(cx))),
                )
                .child(
                    Text::new(
                        t!("download.detail.depsPartial", count = missing.to_string()).to_string(),
                    )
                    .size(TextSize::Xs)
                    .tone(TextTone::Warning),
                ),
        );
    }

    let content: AnyElement = if detail.conflicts_loading || detail.deps_loading {
        loading_line(shell, t!("download.detail.loadingDependencies").to_string())
    } else if let Some(error) = &detail.deps_error {
        div()
            .id("cd-deps-error")
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(spacing::N4))
            .p(px(spacing::N12))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.load_community_detail_deps(true, cx);
            }))
            .child(
                Icon::new(IconName::CircleAlert)
                    .size(px(size::ICON_LG))
                    .text_color(rgba(Tone::Danger.color(cx))),
            )
            .child(
                Text::new(t!("download.detail.depsLoadFailed").to_string())
                    .size(TextSize::Xs)
                    .weight(FontWeight::SEMIBOLD)
                    .tone(TextTone::Primary),
            )
            .child(
                Text::new(format_community_error(error))
                    .size(TextSize::Xxs)
                    .tone(TextTone::Danger)
                    .text_align(TextAlign::Center),
            )
            .child(
                Text::new(t!("download.detail.clickToRetry").to_string())
                    .size(TextSize::Xxs)
                    .tone(TextTone::Tertiary),
            )
            .into_any_element()
    } else if required.is_empty() {
        Text::new(t!("download.detail.noDependencies").to_string())
            .size(TextSize::Xs)
            .tone(TextTone::Tertiary)
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .py(px(spacing::N20))
            .into_any_element()
    } else {
        let rows: Vec<AnyElement> = required
            .iter()
            .map(|dependency| dependency_row(shell, dependency, cx))
            .collect();
        div()
            .id("cd-deps-list")
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scrollbar()
            .children(rows)
            .into_any_element()
    };

    body = body.child(content);

    Surface::card()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(248.))
        .min_h(px(0.))
        .p(px(spacing::N12))
        .gap(px(spacing::N8))
        .child(
            div()
                .w_full()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .w_full()
                        .pb(px(spacing::N8))
                        .child(
                            Text::new(t!("download.detail.dependencies").to_string())
                                .size(TextSize::Base)
                                .weight(FontWeight::SEMIBOLD)
                                .flex_none(),
                        )
                        .child(
                            Text::new(format!(
                                "| {}",
                                t!("download.detail.dependencyCount", count = count.to_string())
                            ))
                            .size(TextSize::Xs)
                            .tone(TextTone::Tertiary)
                            .flex_none(),
                        )
                        .child(div().flex_1())
                        .child(refresh),
                )
                .child(Divider::horizontal()),
        )
        .child(body)
        .into_any_element()
}

fn dependency_row(
    shell: &Shell,
    dependency: &CommunityDependencyItem,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let show_zh = shell.settings.download.translate_mode == "zh";
    let description = if show_zh {
        dependency
            .translated
            .clone()
            .unwrap_or_else(|| dependency.description.clone())
    } else {
        dependency.description.clone()
    };
    let neutral = Tone::Neutral.color(cx);
    let icon = project_avatar(
        shell,
        ProjectAvatarSpec {
            url: dependency.icon_url.clone(),
            size: 28.,
            radius: radius::XS,
            fallback_icon: None,
            icon_size: 0.,
            fallback_bg: neutral & 0xFFFFFF14,
            fallback_fg: neutral,
        },
    );
    let click_dependency = dependency.clone();
    let title = dependency.title.clone();
    hover_row(SharedString::from(format!("cd-dep-{}", dependency.id)), cx)
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .w_full()
        .min_w(px(0.))
        .px(px(spacing::N6))
        .py(px(spacing::N6))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_community_dependency(&click_dependency, cx);
        }))
        .child(icon)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .flex_1()
                .min_w(px(0.))
                .child(
                    Text::new(title)
                        .size(TextSize::Sm)
                        .weight(FontWeight::MEDIUM)
                        .tone(TextTone::Primary)
                        .w_full()
                        .truncate(),
                )
                .child(
                    Text::new(description)
                        .size(TextSize::Xxs)
                        .tone(TextTone::Tertiary)
                        .w_full()
                        .truncate(),
                ),
        )
        .into_any_element()
}
