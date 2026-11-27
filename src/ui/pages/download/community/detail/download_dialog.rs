//! Mod 下载确认弹窗：必装/可选前置、安装状态与提交入口。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

use crate::app::Shell;
use crate::app::community_detail::format_community_error;
use crate::ui::components::button::{ButtonSize, ButtonTone, button_sized};
use crate::ui::components::feedback::loading_line;
use crate::ui::components::select::{SelectOption, drop_select};
use crate::ui::theme::*;

const RENDER_CAP: usize = 200;

pub(crate) fn community_download_dialog(shell: &Shell, cx: &mut Context<Shell>) -> AnyElement {
    let Some(state) = shell.community_download.as_ref() else {
        return div().into_any_element();
    };
    let palette = shell.palette;
    let project_name = shell
        .community_detail
        .as_ref()
        .map(|detail| detail.project.title.clone())
        .unwrap_or_else(|| state.version.filename.clone());
    let loading = state.loading;
    let updating = state.updating;
    let submitting = state.submitting;
    let plan = state.plan.as_ref();
    let required_rows: Vec<_> = plan
        .map(|plan| {
            plan.items
                .iter()
                .filter(|item| item.root_optional.is_none())
                .collect()
        })
        .unwrap_or_default();
    let optional_rows: Vec<_> = plan
        .map(|plan| {
            plan.items
                .iter()
                .filter(|item| item.root_optional.is_some())
                .collect()
        })
        .unwrap_or_default();
    let optional_roots: Vec<_> = optional_rows
        .iter()
        .filter(|item| item.root_optional.as_deref() == Some(item.project_id.as_str()))
        .collect();
    let plan_errors = plan.map(|plan| plan.errors.clone()).unwrap_or_default();
    let required_error = !plan_errors.is_empty()
        || required_rows
            .iter()
            .any(|item| item.error.as_ref().is_some_and(|error| !error.is_empty()));
    let can_download = plan.is_some()
        && !loading
        && !updating
        && !submitting
        && state.error.is_none()
        && !required_error;

    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(spacing::N10))
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scrollbar();
    body = body.child(
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N4))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .bg(rgba(palette.surface_page))
            .child(
                div()
                    .text_size(px(font::BASE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(palette.text_primary))
                    .child(project_name.clone()),
            )
            .child(meta_row(
                shell,
                t!("download.detail.modDepsInstanceLabel").to_string(),
                plan.map(|plan| format!("{} / {}", plan.instance_mc, plan.instance_loader))
                    .unwrap_or_else(|| format!("{} / {}", state.target_mc, state.target_loader)),
            ))
            .child(meta_row(
                shell,
                t!("download.detail.modDepsVersionLabel").to_string(),
                state.version.version_number.clone(),
            ))
            .child(meta_row(
                shell,
                t!("download.detail.modDepsFilenameLabel").to_string(),
                state.version.filename.clone(),
            )),
    );

    if loading || updating {
        body = body.child(loading_line(
            shell,
            t!(if updating {
                "download.detail.modDepsUpdating"
            } else {
                "download.detail.modDepsLoading"
            })
            .to_string(),
        ));
    } else if let Some(error) = &state.error {
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N4))
                .p(px(spacing::N12))
                .rounded(px(radius::SM))
                .bg(rgba(palette.danger_bg))
                .border_1()
                .border_color(rgba(palette.danger))
                .child(
                    div()
                        .text_size(px(font::SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.danger))
                        .child(t!("download.detail.depsLoadFailed").to_string()),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(palette.danger))
                        .child(format_community_error(error)),
                )
                .child(
                    div()
                        .id("cd-dialog-retry")
                        .mt(px(spacing::N2))
                        .text_size(px(font::XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.brand))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.resolve_community_download_plan(true, cx);
                        }))
                        .child(t!("download.detail.clickToRetry").to_string()),
                ),
        );
    } else if plan.is_some() {
        if !plan_errors.is_empty() {
            let mut errors = div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .p(px(spacing::N8))
                .rounded(px(radius::SM))
                .bg(rgba(palette.danger_bg));
            for error in &plan_errors {
                errors = errors.child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(palette.danger))
                        .child(format_community_error(error)),
                );
            }
            body = body.child(errors);
        }
        if !required_rows.is_empty() || !optional_rows.is_empty() {
            body = body.child(
                div()
                    .text_size(px(font::XS))
                    .line_height(relative(font::LH_TIGHT))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("download.detail.modDepsVersionHint").to_string()),
            );
        }
        if required_rows.is_empty() && optional_rows.is_empty() {
            body = body.child(
                div()
                    .py(px(spacing::N24))
                    .text_size(px(font::BASE))
                    .text_color(rgba(palette.text_tertiary))
                    .text_align(TextAlign::Center)
                    .child(t!("download.detail.modDepsEmpty").to_string()),
            );
        }
        if !required_rows.is_empty() {
            body = body.child(section_header(
                shell,
                t!("download.detail.modDepsRequired").to_string(),
                required_rows.len(),
                None,
            ));
            for row in required_rows.iter().take(RENDER_CAP) {
                body = body.child(dependency_row(shell, row, false, cx));
            }
        }
        if !optional_rows.is_empty() {
            body = body.child(section_header(
                shell,
                t!("download.detail.modDepsOptional").to_string(),
                optional_roots.len(),
                Some(cx),
            ));
            for row in optional_rows.iter().take(RENDER_CAP) {
                body = body.child(dependency_row(shell, row, true, cx));
            }
        }
        if required_rows.len() > RENDER_CAP || optional_rows.len() > RENDER_CAP {
            body = body.child(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_tertiary))
                    .child(
                        t!(
                            "download.detail.modDepsHidden",
                            shown = RENDER_CAP.to_string(),
                            total = (required_rows.len() + optional_rows.len()).to_string()
                        )
                        .to_string(),
                    ),
            );
        }
    }

    let cancel = button_sized(
        shell,
        "cd-dialog-cancel",
        ButtonTone::Secondary,
        ButtonSize::Sm,
        submitting,
        cx,
    )
    .on_click(cx.listener(|this, _, _, cx| {
        this.close_community_download(cx);
    }))
    .child(t!("download.detail.modDepsCancel").to_string());
    let main_only = button_sized(
        shell,
        "cd-dialog-main-only",
        ButtonTone::Secondary,
        ButtonSize::Sm,
        submitting || loading || updating || plan.is_none(),
        cx,
    )
    .on_click(cx.listener(|this, _, _, cx| {
        this.start_community_mod_files(true, cx);
    }))
    .child(t!("download.detail.modDepsMainOnly").to_string());
    let download = button_sized(
        shell,
        "cd-dialog-download",
        ButtonTone::Primary,
        ButtonSize::Sm,
        !can_download,
        cx,
    )
    .on_click(cx.listener(|this, _, _, cx| {
        this.start_community_mod_files(false, cx);
    }))
    .child(t!("download.detail.modDepsDownload").to_string());

    let card = div()
        .flex()
        .flex_col()
        .w(px(640.))
        .max_w(relative(0.92))
        .max_h(px(580.))
        .rounded(px(radius::LG))
        .bg(rgba(palette.surface_card))
        .shadow_lg()
        .overflow_hidden()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .px(px(spacing::N20))
                .py(px(spacing::N14))
                .border_b_1()
                .border_color(rgba(palette.border_default))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(font::LG))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.text_primary))
                        .child(
                            t!("download.detail.modDepsTitle", name = project_name.clone())
                                .to_string(),
                        ),
                )
                .children(updating.then(|| {
                    Icon::new(IconName::RefreshCw)
                        .size(px(size::ICON_SM))
                        .text_color(rgba(palette.brand))
                }))
                .child(
                    div()
                        .id("cd-dialog-close")
                        .size(px(size::ICON_ACTION))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::SM))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgba(palette.surface_hover)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_community_download(cx);
                        }))
                        .child(
                            Icon::new(IconName::X)
                                .size(px(size::ICON_MD))
                                .text_color(rgba(palette.text_tertiary)),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.))
                .px(px(spacing::N20))
                .py(px(spacing::N12))
                .child(body),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .items_center()
                .gap(px(spacing::N8))
                .px(px(spacing::N20))
                .py(px(spacing::N14))
                .border_t_1()
                .border_color(rgba(palette.border_default))
                .child(cancel)
                .child(main_only)
                .child(download),
        );

    deferred(
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(palette.overlay))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.close_community_download(cx);
                }),
            )
            .child(card),
    )
    .into_any_element()
}

fn meta_row(shell: &Shell, label: String, value: String) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .text_size(px(font::XS))
        .child(
            div()
                .flex_none()
                .text_color(rgba(shell.palette.text_tertiary))
                .child(format!("{label}:")),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_color(rgba(shell.palette.text_secondary))
                .child(value),
        )
        .into_any_element()
}

fn section_header(
    shell: &Shell,
    label: String,
    count: usize,
    actions: Option<&mut Context<Shell>>,
) -> AnyElement {
    let mut header = div()
        .flex()
        .items_center()
        .gap(px(spacing::N6))
        .pt(px(spacing::N4))
        .child(
            div()
                .text_size(px(font::SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(shell.palette.text_primary))
                .child(label),
        )
        .child(
            div()
                .text_size(px(font::XS))
                .text_color(rgba(shell.palette.text_tertiary))
                .child(count.to_string()),
        );
    if let Some(cx) = actions {
        header = header
            .child(div().flex_1())
            .child(
                div()
                    .id("cd-optional-all")
                    .text_size(px(font::XS))
                    .text_color(rgba(shell.palette.brand))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.select_all_community_optional(cx);
                    }))
                    .child(t!("download.detail.modDepsSelectAll").to_string()),
            )
            .child(
                div()
                    .id("cd-optional-none")
                    .text_size(px(font::XS))
                    .text_color(rgba(shell.palette.text_tertiary))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clear_community_optional(cx);
                    }))
                    .child(t!("download.detail.modDepsClear").to_string()),
            );
    }
    header.into_any_element()
}

fn dependency_row(
    shell: &Shell,
    item: &elytra_domain::game::community::ModDependencyItem,
    optional: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let palette = shell.palette;
    let is_root = !optional || item.root_optional.as_deref() == Some(item.project_id.as_str());
    let selected = shell
        .community_download
        .as_ref()
        .is_some_and(|state| state.selected_optional.contains(&item.project_id));
    let available = !item.installed
        && item.error.is_none()
        && !item.url.is_empty()
        && !item.filename.is_empty();
    let mut row = div()
        .id(SharedString::from(format!("cd-plan-{}", item.project_id)))
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .w_full()
        .min_w(px(0.))
        .px(px(spacing::N8))
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(if item.error.is_some() {
            palette.danger
        } else {
            color::TRANSPARENT
        }));
    if optional && !is_root {
        row = row.pl(px(spacing::N24));
    }
    if item.installed {
        row = row.opacity(0.65);
    }
    if optional && is_root {
        let project_id = item.project_id.clone();
        let checkbox_id = SharedString::from(format!("cd-opt-{}", item.project_id));
        row = row.child(
            div()
                .id(checkbox_id)
                .flex_none()
                .size(px(size::ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::XS))
                .border_1()
                .border_color(rgba(if selected {
                    palette.brand
                } else {
                    palette.border_default
                }))
                .bg(rgba(if selected {
                    palette.brand
                } else {
                    color::TRANSPARENT
                }))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if available {
                        this.toggle_community_optional(project_id.clone(), cx);
                    }
                }))
                .children(selected.then(|| {
                    Icon::new(IconName::Check)
                        .size(px(size::ICON_XS))
                        .text_color(rgba(palette.text_inverse))
                })),
        );
    } else if optional {
        row = row.child(
            div()
                .flex_none()
                .w(px(size::ICON_MD))
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_tertiary))
                .child("↳"),
        );
    }
    row = row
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
                        .child(item.name.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N4))
                        .text_size(px(font::XXS))
                        .text_color(rgba(palette.text_tertiary))
                        .child(format!("{} · {}", item.loader, item.version_label))
                        .children(item.installed.then(|| {
                            div()
                                .text_color(rgba(palette.success))
                                .child(t!("download.detail.modDepsInstalled").to_string())
                        })),
                ),
        )
        .child(version_control(shell, item, cx));
    row.into_any_element()
}

fn version_control(
    shell: &Shell,
    item: &elytra_domain::game::community::ModDependencyItem,
    cx: &mut Context<Shell>,
) -> AnyElement {
    if let Some(error) = &item.error {
        return div()
            .flex_none()
            .max_w(px(180.))
            .truncate()
            .text_size(px(font::XXS))
            .text_color(rgba(shell.palette.danger))
            .child(format_community_error(error))
            .into_any_element();
    }
    if item.installed || item.candidates.is_empty() {
        return div()
            .flex_none()
            .max_w(px(180.))
            .truncate()
            .text_size(px(font::XXS))
            .text_color(rgba(shell.palette.text_tertiary))
            .child(if item.filename.is_empty() {
                item.version_label.clone()
            } else {
                item.filename.clone()
            })
            .into_any_element();
    }
    let values: Vec<String> = item
        .candidates
        .iter()
        .map(|candidate| candidate.version_id.clone())
        .collect();
    let options: Vec<SelectOption> = item
        .candidates
        .iter()
        .map(|candidate| {
            let label = if candidate.version_type == "beta" || candidate.version_type == "alpha" {
                format!("{} · {}", candidate.version_label, candidate.version_type)
            } else {
                candidate.version_label.clone()
            };
            SelectOption::new(label)
        })
        .collect();
    let current = item
        .candidates
        .iter()
        .find(|candidate| candidate.version_id == item.version_id)
        .map(|candidate| {
            if candidate.version_type == "beta" || candidate.version_type == "alpha" {
                format!("{} · {}", candidate.version_label, candidate.version_type)
            } else {
                candidate.version_label.clone()
            }
        })
        .unwrap_or_else(|| item.version_label.clone());
    let project_id = item.project_id.clone();
    div()
        .flex_none()
        .w(px(180.))
        .child(drop_select(
            shell,
            SharedString::from(format!("cd-dep-version-{}", item.project_id)),
            current,
            options,
            Rc::new(move |index, this, cx| {
                let Some(version_id) = values.get(index).cloned() else {
                    return;
                };
                this.change_community_dependency_version(project_id.clone(), version_id, cx);
            }),
            cx,
        ))
        .into_any_element()
}
