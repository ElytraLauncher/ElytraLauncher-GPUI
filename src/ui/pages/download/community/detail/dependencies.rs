//! 详情页右侧前置依赖卡：必装依赖、已安装冲突与部分加载提示。

use elytra_domain::game::community::CommunityDependencyItem;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::community_detail::format_community_error;
use crate::app::model::community::{CommunityDetailState, required_project_ids};
use crate::ui::components::button::{IconActionTone, icon_action};
use crate::ui::components::feedback::loading_line;
use crate::ui::theme::*;

pub(super) fn card(
    shell: &Shell,
    detail: &CommunityDetailState,
    required: &[&CommunityDependencyItem],
    cx: &mut Context<Shell>,
) -> AnyElement {
    let palette = shell.palette;
    let selected = detail.selected_file();
    let required_ids = selected.map(required_project_ids).unwrap_or_default();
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
            let mut warning = div()
                .flex()
                .flex_col()
                .gap(px(spacing::N4))
                .p(px(spacing::N8))
                .rounded(px(radius::SM))
                .bg(rgba(palette.warning_bg))
                .border_1()
                .border_color(rgba(palette.warning))
                .child(
                    div()
                        .text_size(px(font::XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.warning))
                        .child(
                            t!(
                                "download.detail.incompatibleTitle",
                                count = report.conflicts.len().to_string()
                            )
                            .to_string(),
                        ),
                );
            for conflict in &report.conflicts {
                warning = warning.child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(palette.warning))
                        .child(match conflict.version_label.as_str() {
                            "" => conflict.name.clone(),
                            version => format!("{} · {version}", conflict.name),
                        }),
                );
            }
            warning = warning.child(
                div()
                    .text_size(px(font::XXS))
                    .line_height(relative(font::LH_TIGHT))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("download.detail.incompatibleTip").to_string()),
            );
            body = body.child(warning);
        }
        for notice in &report.notices {
            body = body.child(
                div()
                    .text_size(px(font::XXS))
                    .line_height(relative(font::LH_TIGHT))
                    .text_color(rgba(palette.text_tertiary))
                    .child(format_community_error(notice)),
            );
        }
        if !report.errors.is_empty() {
            body = body.child(
                div()
                    .text_size(px(font::XXS))
                    .text_color(rgba(palette.danger))
                    .child(
                        t!(
                            "download.detail.conflictsPartial",
                            count = report.errors.len().to_string()
                        )
                        .to_string(),
                    ),
            );
        }
    }
    if !detail.conflicts_loading
        && let Some(error) = &detail.conflict_error
    {
        body = body.child(
            div()
                .text_size(px(font::XXS))
                .text_color(rgba(palette.danger))
                .child(format_community_error(error)),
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
                .text_size(px(font::XS))
                .text_color(rgba(palette.warning))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.load_community_detail_deps(true, cx);
                }))
                .child(
                    Icon::new(IconName::CircleAlert)
                        .size(px(size::ICON_SM))
                        .text_color(rgba(palette.warning)),
                )
                .child(t!("download.detail.depsPartial", count = missing.to_string()).to_string()),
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
                    .text_color(rgba(palette.danger)),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(palette.text_primary))
                    .child(t!("download.detail.depsLoadFailed").to_string()),
            )
            .child(
                div()
                    .text_size(px(font::XXS))
                    .text_color(rgba(palette.danger))
                    .text_align(TextAlign::Center)
                    .child(format_community_error(error)),
            )
            .child(
                div()
                    .text_size(px(font::XXS))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("download.detail.clickToRetry").to_string()),
            )
            .into_any_element()
    } else if required.is_empty() {
        div()
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .py(px(spacing::N20))
            .text_size(px(font::XS))
            .text_color(rgba(palette.text_tertiary))
            .child(t!("download.detail.noDependencies").to_string())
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

    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(248.))
        .min_h(px(0.))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(rgba(palette.border_default))
        .bg(rgba(palette.surface_card))
        .p(px(spacing::N12))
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
                        .child(t!("download.detail.dependencies").to_string()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(font::XS))
                        .text_color(rgba(palette.text_tertiary))
                        .child(format!(
                            "| {}",
                            t!("download.detail.dependencyCount", count = count.to_string())
                        )),
                )
                .child(div().flex_1())
                .child(refresh),
        )
        .child(body)
        .into_any_element()
}

fn dependency_row(
    shell: &Shell,
    dependency: &CommunityDependencyItem,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let palette = shell.palette;
    let show_zh = shell.settings.download.translate_mode == "zh";
    let description = if show_zh {
        dependency
            .translated
            .clone()
            .unwrap_or_else(|| dependency.description.clone())
    } else {
        dependency.description.clone()
    };
    let icon = dependency
        .icon_url
        .as_ref()
        .and_then(|url| shell.community_icon(url))
        .map(|image| {
            img(ImageSource::Render(image))
                .size(px(28.))
                .rounded(px(radius::XS))
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        })
        .unwrap_or_else(|| {
            div()
                .flex_none()
                .size(px(28.))
                .rounded(px(radius::XS))
                .bg(rgba(palette.surface_hover))
                .into_any_element()
        });
    let click_dependency = dependency.clone();
    let title = dependency.title.clone();
    div()
        .id(SharedString::from(format!("cd-dep-{}", dependency.id)))
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .w_full()
        .min_w(px(0.))
        .px(px(spacing::N6))
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .cursor_pointer()
        .hover(|style| style.bg(rgba(palette.surface_hover)))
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
                    div()
                        .w_full()
                        .truncate()
                        .text_size(px(font::SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgba(palette.text_primary))
                        .child(title),
                )
                .child(
                    div()
                        .w_full()
                        .truncate()
                        .text_size(px(font::XXS))
                        .text_color(rgba(palette.text_tertiary))
                        .child(description),
                ),
        )
        .into_any_element()
}
