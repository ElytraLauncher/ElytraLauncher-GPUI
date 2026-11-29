//! Mod 下载确认弹窗：主 Mod、必装/可选前置、安装状态与提交入口。
//! 版式对齐 Tauri 版：主信息卡 + 分类折叠 + 带边框分组列表 + 侧栏版本下拉。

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
use crate::ui::components::loader_badge::loader_badge;
use crate::ui::components::select::{SelectOption, drop_select};
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::theme::*;

const RENDER_CAP: usize = 200;

pub(crate) fn community_download_dialog(shell: &Shell, cx: &mut Context<Shell>) -> AnyElement {
    let Some(state) = shell.community_download.as_ref() else {
        return div().into_any_element();
    };
    let palette = shell.palette;
    let closing = shell.community_download_closing;
    let project_name = shell
        .community_detail
        .as_ref()
        .map(|detail| detail.project.title.clone())
        .unwrap_or_else(|| state.version.filename.clone());
    let loading = state.loading;
    let updating = state.updating;
    let submitting = state.submitting;
    let plan = state.plan.as_ref();
    let required_open = state.required_open;
    let optional_open = state.optional_open;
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
        .px(px(spacing::N20))
        .py(px(spacing::N18))
        .overflow_y_scrollbar();

    let mut main_card = div()
        .flex()
        .flex_col()
        .gap(px(spacing::N8))
        .p(px(spacing::N12))
        .rounded(px(radius::MD))
        .bg(rgba(palette.surface_page))
        .border_1()
        .border_color(rgba(palette.border_default))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(font::MD))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.text_primary))
                        .child(project_name.clone()),
                )
                .children(if state.version.loaders.is_empty() {
                    None
                } else {
                    Some(
                        div()
                            .flex()
                            .flex_wrap()
                            .justify_end()
                            .gap(px(spacing::N4))
                            .children(
                                state
                                    .version
                                    .loaders
                                    .iter()
                                    .map(|loader| loader_badge(shell, loader)),
                            ),
                    )
                }),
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
        ));
    // 主信息卡底部留白由外层 gap 控制，保持与旧版一致的 14px 间距。
    main_card = main_card.mb(px(spacing::N4));
    body = body.child(main_card);

    if loading || updating {
        body = body.child(
            div()
                .py(px(spacing::N18))
                .text_align(TextAlign::Center)
                .child(loading_line(
                    shell,
                    t!(if updating {
                        "download.detail.modDepsUpdating"
                    } else {
                        "download.detail.modDepsLoading"
                    })
                    .to_string(),
                )),
        );
    } else if let Some(error) = &state.error {
        body = body.child(
            div()
                .id("cd-dialog-retry")
                .flex()
                .items_start()
                .gap(px(spacing::N10))
                .p(px(spacing::N14))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(palette.danger))
                .bg(rgba(palette.surface_page))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.resolve_community_download_plan(true, cx);
                }))
                .child(
                    Icon::new(IconName::CircleAlert)
                        .flex_none()
                        .size(px(size::ICON_LG))
                        .text_color(rgba(palette.danger)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N2))
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_size(px(font::BASE))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba(palette.text_primary))
                                .child(t!("download.detail.depsLoadFailed").to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(font::SM))
                                .text_color(rgba(palette.danger))
                                .child(format_community_error(error)),
                        )
                        .child(
                            div()
                                .text_size(px(font::XXS))
                                .text_color(rgba(palette.text_tertiary))
                                .child(t!("download.detail.clickToRetry").to_string()),
                        ),
                ),
        );
    } else if plan.is_some() {
        if !required_rows.is_empty() || !optional_rows.is_empty() {
            body = body.child(
                div()
                    .text_size(px(font::SM))
                    .line_height(relative(font::LH_NORMAL))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("download.detail.modDepsVersionHint").to_string()),
            );
        }
        if !plan_errors.is_empty() {
            let mut errors = div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .p(px(spacing::N8))
                .px(px(spacing::N10))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(palette.danger))
                .bg(rgba(palette.surface_page));
            for error in &plan_errors {
                errors = errors.child(
                    div()
                        .text_size(px(font::BASE))
                        .line_height(relative(font::LH_NORMAL))
                        .text_color(rgba(palette.danger))
                        .child(format_community_error(error)),
                );
            }
            body = body.child(errors);
        }
        if required_rows.is_empty() && optional_rows.is_empty() {
            body = body.child(
                div()
                    .py(px(spacing::N18))
                    .text_size(px(font::BASE))
                    .text_color(rgba(palette.text_secondary))
                    .text_align(TextAlign::Center)
                    .child(t!("download.detail.modDepsEmpty").to_string()),
            );
        }
        if !required_rows.is_empty() {
            body = body.child(section_header(
                shell,
                "cd-required-head",
                t!("download.detail.modDepsRequired").to_string(),
                required_rows.len(),
                required_open,
                None,
                cx.listener(|this, _, _, cx| {
                    if let Some(state) = this.community_download.as_mut() {
                        state.required_open = !state.required_open;
                    }
                    cx.notify();
                }),
            ));
            if required_open {
                body = body.child(dependency_list(shell, &required_rows, false, cx));
            }
        }
        if !optional_rows.is_empty() {
            let actions = div()
                .flex()
                .items_center()
                .gap(px(spacing::N10))
                .child(
                    div()
                        .id("cd-optional-all")
                        .text_size(px(font::SM))
                        .text_color(rgba(palette.brand))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.select_all_community_optional(cx);
                        }))
                        .child(t!("download.detail.modDepsSelectAll").to_string()),
                )
                .child(
                    div()
                        .id("cd-optional-none")
                        .text_size(px(font::SM))
                        .text_color(rgba(palette.brand))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clear_community_optional(cx);
                        }))
                        .child(t!("download.detail.modDepsClear").to_string()),
                )
                .into_any_element();
            body = body.child(section_header(
                shell,
                "cd-optional-head",
                t!("download.detail.modDepsOptional").to_string(),
                optional_roots.len(),
                optional_open,
                Some(actions),
                cx.listener(|this, _, _, cx| {
                    if let Some(state) = this.community_download.as_mut() {
                        state.optional_open = !state.optional_open;
                    }
                    cx.notify();
                }),
            ));
            if optional_open {
                body = body.child(dependency_list(shell, &optional_rows, true, cx));
            }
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
        .w(px(560.))
        .max_w(relative(0.92))
        .max_h(relative(0.9))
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
                .pt(px(spacing::N16))
                .pb(px(spacing::N14))
                .border_b_1()
                .border_color(rgba(palette.border_default))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(font::XL))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgba(palette.brand))
                        .child(
                            t!("download.detail.modDepsTitle", name = project_name.clone())
                                .to_string(),
                        ),
                )
                .children(updating.then(|| {
                    Icon::new(IconName::RefreshCw)
                        .size(px(size::ICON_SM))
                        .text_color(rgba(palette.text_tertiary))
                })),
        )
        .child(div().flex().flex_col().flex_1().min_h(px(0.)).child(body))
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
    let card = card.with_animation(
        SharedString::from(if closing {
            "community-download-card-out"
        } else {
            "community-download-card"
        }),
        Animation::new(motion::NORMAL).with_easing(motion::ease),
        move |el, delta| {
            let value = if closing { 1.0 - delta } else { delta };
            el.opacity(value).mt(px(8.0 * (1.0 - value)))
        },
    );

    deferred(
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .child(
                div()
                    .size_full()
                    .occlude()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgba(palette.overlay))
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.close_community_download(cx);
                        }),
                    )
                    .child(card)
                    .with_animation(
                        SharedString::from(if closing {
                            "community-download-overlay-out"
                        } else {
                            "community-download-overlay"
                        }),
                        Animation::new(motion::NORMAL).with_easing(motion::ease),
                        move |el, delta| el.opacity(if closing { 1.0 - delta } else { delta }),
                    ),
            ),
    )
    .into_any_element()
}

fn meta_row(shell: &Shell, label: String, value: String) -> AnyElement {
    div()
        .flex()
        .items_baseline()
        .gap(px(spacing::N6))
        .min_w(px(0.))
        .text_size(px(font::SM))
        .line_height(relative(font::LH_NORMAL))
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
                .text_color(rgba(shell.palette.text_primary))
                .child(value),
        )
        .into_any_element()
}

fn section_header(
    shell: &Shell,
    id: &'static str,
    label: String,
    count: usize,
    open: bool,
    actions: Option<AnyElement>,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let caret = Icon::new(IconName::ChevronDown)
        .flex_none()
        .size(px(size::ICON_SM))
        .text_color(rgba(shell.palette.text_secondary))
        .with_animation(
            SharedString::from(format!("{id}-caret-{open}")),
            Animation::new(motion::FAST).with_easing(motion::ease),
            move |icon, delta| {
                let angle = if open {
                    -std::f32::consts::FRAC_PI_2 * (1.0 - delta)
                } else {
                    -std::f32::consts::FRAC_PI_2 * delta
                };
                icon.rotate(radians(angle))
            },
        );
    let mut header = div()
        .flex()
        .items_center()
        .gap(px(spacing::N6))
        .pt(px(spacing::N4))
        .pb(px(spacing::N7))
        .child(
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .cursor_pointer()
                .text_size(px(font::BASE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(shell.palette.text_secondary))
                .on_click(on_toggle)
                .child(caret)
                .child(label)
                .child(
                    div()
                        .px(px(spacing::N6))
                        .rounded(px(radius::FULL))
                        .bg(rgba(shell.palette.surface_hover))
                        .text_size(px(font::XS))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(rgba(shell.palette.text_tertiary))
                        .child(count.to_string()),
                ),
        );
    if let Some(actions) = actions {
        header = header.child(div().flex_1()).child(actions);
    }
    header.into_any_element()
}

fn dependency_list(
    shell: &Shell,
    rows: &[&elytra_domain::game::community::ModDependencyItem],
    optional: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let palette = shell.palette;
    let mut list = div()
        .flex()
        .flex_col()
        .rounded(px(radius::MD))
        .border_1()
        .border_color(rgba(palette.border_default))
        .bg(rgba(palette.surface_page))
        .overflow_hidden();
    for (index, item) in rows.iter().take(RENDER_CAP).enumerate() {
        if index > 0 {
            list = list.child(div().w_full().h(px(1.)).bg(rgba(palette.border_default)));
        }
        list = list.child(dependency_row(shell, item, optional, cx));
    }
    if rows.len() > RENDER_CAP {
        list = list
            .child(div().w_full().h(px(1.)).bg(rgba(palette.border_default)))
            .child(
                div()
                    .px(px(spacing::N10))
                    .py(px(spacing::N8))
                    .text_size(px(font::SM))
                    .text_color(rgba(palette.text_tertiary))
                    .child(
                        t!(
                            "download.detail.modDepsHidden",
                            shown = RENDER_CAP.to_string(),
                            total = rows.len().to_string()
                        )
                        .to_string(),
                    ),
            );
    }
    list.into_any_element()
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
    let group_error = optional
        && is_root
        && shell
            .community_download
            .as_ref()
            .and_then(|state| state.plan.as_ref())
            .is_some_and(|plan| {
                plan.items.iter().any(|row| {
                    row.root_optional.as_deref() == Some(item.project_id.as_str())
                        && row.error.is_some()
                })
            });
    let available = !item.installed
        && item.error.is_none()
        && !group_error
        && !item.url.is_empty()
        && !item.filename.is_empty();
    let mut row = div()
        .id(SharedString::from(format!("cd-plan-{}", item.project_id)))
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .w_full()
        .min_w(px(0.))
        .min_h(px(34.))
        .px(px(spacing::N10))
        .py(px(spacing::N8))
        .text_size(px(font::BASE));
    if optional && !is_root {
        row = row.pl(px(34.));
    }
    if item.installed {
        row = row.bg(rgba(palette.surface_hover));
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
                } else if available {
                    palette.border_strong
                } else {
                    palette.border_default
                }))
                .bg(rgba(if selected {
                    palette.brand
                } else {
                    color::TRANSPARENT
                }))
                .opacity(if available { 1.0 } else { 0.5 })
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
                .w(px(13.))
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_tertiary))
                .child("↳"),
        );
    }

    let mut main = div()
        .flex()
        .flex_col()
        .gap(px(spacing::N2))
        .flex_1()
        .min_w(px(0.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(spacing::N6))
                .min_w(px(0.))
                .child(
                    div()
                        .min_w(px(0.))
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgba(if item.error.is_some() {
                            palette.danger
                        } else if optional && !is_root {
                            palette.text_secondary
                        } else {
                            palette.text_primary
                        }))
                        .child(item.name.clone()),
                )
                .children((!item.loader.is_empty()).then(|| loader_badge(shell, &item.loader)))
                .children(item.installed.then(|| {
                    div()
                        .id(SharedString::from(format!(
                            "cd-installed-{}",
                            item.project_id
                        )))
                        .flex_none()
                        .flex()
                        .items_center()
                        .text_color(rgba(palette.success))
                        .tip(t!("download.detail.modDepsInstalled").to_string())
                        .child(
                            Icon::new(IconName::CircleCheck)
                                .size(px(size::ICON_SM))
                                .text_color(rgba(palette.success)),
                        )
                }))
                .children(
                    (!item.installed)
                        .then_some(item.installed_version_label.as_ref())
                        .flatten()
                        .map(|version| {
                            div()
                                .id(SharedString::from(format!(
                                    "cd-installed-other-{}",
                                    item.project_id
                                )))
                                .flex_none()
                                .flex()
                                .items_center()
                                .text_color(rgba(palette.text_tertiary))
                                .tip(
                                    t!(
                                        "download.detail.modDepsInstalledOther",
                                        version = version.clone()
                                    )
                                    .to_string(),
                                )
                                .child(
                                    Icon::new(IconName::Info)
                                        .size(px(size::ICON_SM))
                                        .text_color(rgba(palette.text_tertiary)),
                                )
                        }),
                ),
        );
    if let Some(error) = &item.error {
        main = main.child(
            div()
                .text_size(px(font::SM))
                .line_height(relative(font::LH_NORMAL))
                .text_color(rgba(palette.danger))
                .child(format_community_error(error)),
        );
    }
    row = row.child(main).child(version_control(shell, item, cx));
    row.into_any_element()
}

fn version_control(
    shell: &Shell,
    item: &elytra_domain::game::community::ModDependencyItem,
    cx: &mut Context<Shell>,
) -> AnyElement {
    if item.installed || item.candidates.is_empty() {
        return div()
            .flex_none()
            .w(px(220.))
            .min_w(px(0.))
            .flex()
            .justify_end()
            .child(
                div()
                    .min_w(px(0.))
                    .truncate()
                    .text_size(px(font::SM))
                    .text_color(rgba(shell.palette.text_secondary))
                    .child(if item.filename.is_empty() {
                        item.version_label.clone()
                    } else {
                        item.filename.clone()
                    }),
            )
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
        .w(px(220.))
        .min_w(px(0.))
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
