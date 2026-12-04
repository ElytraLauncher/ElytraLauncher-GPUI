//! Mod 下载确认弹窗：主 Mod、必装/可选前置、安装状态与提交入口。
//! 版式对齐 Tauri 版：主信息卡 + 分类折叠 + 带边框分组列表 + 侧栏版本下拉。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

use crate::app::Shell;
use crate::app::community::format_community_error;
use crate::ui::components::loader_badge::loader_badge;
use crate::ui::ds::button::{ButtonSize, ButtonTone, button_sized};
use crate::ui::ds::choice::{MarkerStyle, marker};
use crate::ui::ds::divider::Divider;
use crate::ui::ds::feedback::loading_line;
use crate::ui::ds::select::{SelectOption, drop_select};
use crate::ui::ds::surface::Surface;
use crate::ui::ds::tag::{Tag, TagTone};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::theme::*;

mod rows;

use rows::*;

const DIALOG_MIN_W: f32 = 360.0;
const DIALOG_MAX_W: f32 = 640.0;

const RENDER_CAP: usize = 200;

pub(crate) fn community_download_dialog(shell: &Shell, cx: &mut Context<Shell>) -> AnyElement {
    let Some(state) = shell.community.download.as_ref() else {
        return div().into_any_element();
    };
    let closing = shell.community.download_closing;
    let project_name = shell
        .community
        .detail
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

    let mut main_card = Surface::page()
        .flex()
        .flex_col()
        .gap(px(spacing::N8))
        .p(px(spacing::N12))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .child(
                    Text::new(project_name.clone())
                        .size(TextSize::Md)
                        .weight(FontWeight::SEMIBOLD)
                        .flex_1()
                        .min_w(px(0.))
                        .truncate(),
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
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.resolve_community_download_plan(true, cx);
                }))
                .child(
                    Surface::page()
                        .p(px(spacing::N14))
                        .border_color(rgba(Tone::Danger.color(cx)))
                        .flex()
                        .items_start()
                        .gap(px(spacing::N10))
                        .child(
                            Icon::new(IconName::CircleAlert)
                                .flex_none()
                                .size(px(size::ICON_LG))
                                .text_color(rgba(Tone::Danger.color(cx))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(spacing::N2))
                                .min_w(px(0.))
                                .child(
                                    Text::new(t!("download.detail.depsLoadFailed").to_string())
                                        .size(TextSize::Base)
                                        .weight(FontWeight::SEMIBOLD),
                                )
                                .child(
                                    Text::new(format_community_error(error))
                                        .size(TextSize::Sm)
                                        .tone(TextTone::Danger),
                                )
                                .child(
                                    Text::new(t!("download.detail.clickToRetry").to_string())
                                        .size(TextSize::Xxs)
                                        .tone(TextTone::Tertiary),
                                ),
                        ),
                ),
        );
    } else if plan.is_some() {
        if !required_rows.is_empty() || !optional_rows.is_empty() {
            body = body.child(
                Text::new(t!("download.detail.modDepsVersionHint").to_string())
                    .size(TextSize::Sm)
                    .line_height(font::LH_NORMAL)
                    .tone(TextTone::Tertiary),
            );
        }
        if !plan_errors.is_empty() {
            let mut errors = Surface::page()
                .border_color(rgba(Tone::Danger.color(cx)))
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .p(px(spacing::N8))
                .px(px(spacing::N10));
            for error in &plan_errors {
                errors = errors.child(
                    Text::new(format_community_error(error))
                        .size(TextSize::Base)
                        .line_height(font::LH_NORMAL)
                        .tone(TextTone::Danger),
                );
            }
            body = body.child(errors);
        }
        if required_rows.is_empty() && optional_rows.is_empty() {
            body = body.child(
                Text::new(t!("download.detail.modDepsEmpty").to_string())
                    .size(TextSize::Base)
                    .tone(TextTone::Secondary)
                    .text_align(TextAlign::Center)
                    .py(px(spacing::N18)),
            );
        }
        if !required_rows.is_empty() {
            body = body.child(section_header(
                "cd-required-head",
                t!("download.detail.modDepsRequired").to_string(),
                required_rows.len(),
                required_open,
                None,
                cx.listener(|this, _, _, cx| {
                    if let Some(state) = this.community.download.as_mut() {
                        state.required_open = !state.required_open;
                    }
                    cx.notify();
                }),
                cx,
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
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.select_all_community_optional(cx);
                        }))
                        .child(
                            Text::new(t!("download.detail.modDepsSelectAll").to_string())
                                .size(TextSize::Sm)
                                .tone(TextTone::Brand),
                        ),
                )
                .child(
                    div()
                        .id("cd-optional-none")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clear_community_optional(cx);
                        }))
                        .child(
                            Text::new(t!("download.detail.modDepsClear").to_string())
                                .size(TextSize::Sm)
                                .tone(TextTone::Brand),
                        ),
                )
                .into_any_element();
            body = body.child(section_header(
                "cd-optional-head",
                t!("download.detail.modDepsOptional").to_string(),
                optional_roots.len(),
                optional_open,
                Some(actions),
                cx.listener(|this, _, _, cx| {
                    if let Some(state) = this.community.download.as_mut() {
                        state.optional_open = !state.optional_open;
                    }
                    cx.notify();
                }),
                cx,
            ));
            if optional_open {
                body = body.child(dependency_list(shell, &optional_rows, true, cx));
            }
        }
    }

    let cancel = button_sized(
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

    let card_inner = Surface::card()
        .border_0()
        .rounded(px(radius::LG))
        .w_full()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.))
        .shadow_lg()
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .px(px(spacing::N20))
                .pt(px(spacing::N16))
                .pb(px(spacing::N14))
                .child(
                    Text::new(
                        t!("download.detail.modDepsTitle", name = project_name.clone()).to_string(),
                    )
                    .size(TextSize::Lg)
                    .weight(FontWeight::BOLD)
                    .tone(TextTone::Brand)
                    .flex_1()
                    .min_w(px(0.))
                    .truncate(),
                )
                .children(updating.then(|| {
                    Icon::new(IconName::RefreshCw)
                        .size(px(size::ICON_SM))
                        .text_color(rgba(Tone::Neutral.color(cx)))
                })),
        )
        .child(Divider::horizontal())
        .child(div().flex().flex_col().flex_1().min_h(px(0.)).child(body))
        .child(Divider::horizontal())
        .child(
            div()
                .flex()
                .justify_end()
                .items_center()
                .gap(px(spacing::N8))
                .px(px(spacing::N20))
                .py(px(spacing::N14))
                .child(cancel)
                .child(main_only)
                .child(download),
        );
    let card = div()
        .w(relative(0.64))
        .min_w(px(DIALOG_MIN_W))
        .max_w(px(DIALOG_MAX_W))
        .max_h(relative(0.9))
        .flex()
        .flex_col()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(card_inner);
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
                    .bg(rgba(color::OVERLAY_35))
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
