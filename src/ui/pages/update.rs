//! 启动器更新下载对话框：安装包选择、保存目录与 tooldl 下载进度。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::update::{LauncherUpdateAsset, LauncherUpdatePlan, UpdateDownloadState};
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::controls;
use crate::ui::components::dialog;
use crate::ui::ds::button::{ButtonSize, ButtonTone, action_button, button_sized};
use crate::ui::ds::choice::{MarkerStyle, marker};
use crate::ui::ds::feedback::loading_line;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::progress::{ProgressBar, ProgressTone};
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::surface::{Surface, selectable_card};
use crate::ui::ds::tag::{Tag, TagTone};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::format::{fmt_size, format_error_full};
use crate::ui::theme::*;
use elytra_domain::tooldl::{ToolDlSnapshot, ToolDlStatus};

const DIALOG_WIDTH: f32 = 640.0;

impl Shell {
    pub(crate) fn update_download_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.update.download.open {
            return div().into_any_element();
        }
        let state = &self.update.download;
        let version = state
            .plan
            .as_ref()
            .map(|plan| plan.version.clone())
            .or_else(|| {
                self.update
                    .info
                    .as_ref()
                    .map(|info| info.latest_version.clone())
            })
            .unwrap_or_else(|| "—".to_string());
        let release_url = state
            .plan
            .as_ref()
            .map(|plan| plan.release_url.clone())
            .or_else(|| self.update.info.as_ref().map(|info| info.url.clone()))
            .unwrap_or_default();
        let has_task = state.task_id.is_some() || state.task.is_some();
        let selected_asset = state.plan.as_ref().and_then(|plan| {
            if state.selected_url.is_empty() {
                plan.assets.first()
            } else {
                plan.assets
                    .iter()
                    .find(|asset| asset.url == state.selected_url)
            }
        });
        let can_start = !has_task
            && !state.plan_loading
            && state.plan_error.is_none()
            && selected_asset.is_some();

        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N14))
            .w_full()
            .min_w(px(0.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N10))
                    .child(
                        Surface::muted()
                            .px(px(spacing::N8))
                            .py(px(spacing::N2))
                            .rounded(px(radius::FULL))
                            .child(
                                Text::new(t!(
                                    "settings.about.updateDialog.currentVersion",
                                    version = env!("CARGO_PKG_VERSION")
                                ))
                                .tone(TextTone::Secondary)
                                .size(TextSize::Sm),
                            ),
                    )
                    .child(div().flex_1())
                    .children(if release_url.is_empty() {
                        None
                    } else {
                        Some(
                            div()
                                .id("upd-open-release")
                                .flex()
                                .items_center()
                                .gap(px(spacing::N4))
                                .cursor_pointer()
                                .on_click(cx.listener(move |_this, _, _, cx| {
                                    cx.open_url(&release_url);
                                    cx.notify();
                                }))
                                .child(
                                    Text::new(
                                        t!("settings.about.updateDialog.openRelease").to_string(),
                                    )
                                    .tone(TextTone::Tertiary)
                                    .size(TextSize::Sm),
                                )
                                .child(
                                    Icon::new(IconName::ExternalLink)
                                        .size(px(size::ICON_XS))
                                        .tone(TextTone::Tertiary),
                                ),
                        )
                    }),
            );

        if state.plan_loading {
            body = body.child(
                div()
                    .py(px(spacing::N18))
                    .text_align(TextAlign::Center)
                    .child(loading_line(self, t!("common.status.loading").to_string())),
            );
        } else if let Some(error) = state.plan_error.as_ref() {
            body = body.child(
                Surface::page()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .p(px(spacing::N14))
                    .border_color(rgba(Tone::Danger.color(cx)))
                    .child(
                        Text::new(t!("settings.about.updateDialog.loadFailed").to_string())
                            .tone(TextTone::Danger)
                            .size(TextSize::Sm)
                            .weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        Text::new(error.clone())
                            .tone(TextTone::Danger)
                            .size(TextSize::Xs)
                            .line_height(font::LH_NORMAL),
                    )
                    .child(task_button(
                        "upd-plan-retry",
                        IconName::RotateCcw,
                        t!("common.action.retry").to_string(),
                        ButtonTone::Secondary,
                        cx,
                        |this, cx| this.refresh_update_plan(cx),
                    )),
            );
        } else if let Some(plan) = state.plan.as_ref() {
            body = body.child(plan_body(self, plan, state, cx));
        }

        body = body.child(
            div()
                .flex()
                .items_start()
                .gap(px(spacing::N6))
                .child(
                    Icon::new(IconName::Info)
                        .size(px(size::ICON_XS))
                        .tone(TextTone::Tertiary),
                )
                .child(
                    Text::new(t!("settings.about.updateDialog.manualHint").to_string())
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs)
                        .line_height(font::LH_NORMAL),
                ),
        );

        let mut footer = Vec::new();
        if !has_task {
            footer.push(
                button_sized(
                    "upd-start",
                    ButtonTone::Primary,
                    ButtonSize::Md,
                    !can_start,
                    cx,
                )
                .child(Icon::new(IconName::Download).size(px(size::ICON_SM)))
                .child(t!("settings.about.updateDialog.start").to_string())
                .activate(cx, |this, _, cx| this.start_update_download(cx))
                .into_any_element(),
            );
        }
        footer.push(dialog::cancel_button(
            t!("common.action.close").to_string(),
            &self.theme.palette,
            cx.listener(|this, _, _, cx| this.close_update_download_dialog(cx)),
        ));

        dialog::overlay_w(
            "update-download",
            self.update.download.closing,
            dialog::DialogSpec {
                title: t!("settings.about.updateDialog.title", version = version)
                    .to_string()
                    .into(),
                body: body.into_any_element(),
                footer,
            },
            px(DIALOG_WIDTH),
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| this.close_update_download_dialog(cx)),
        )
    }
}

fn plan_body(
    shell: &Shell,
    plan: &LauncherUpdatePlan,
    state: &UpdateDownloadState,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let visible: Vec<&LauncherUpdateAsset> = if state.show_all_platforms {
        plan.assets.iter().collect()
    } else {
        plan.assets
            .iter()
            .filter(|asset| asset.platform == plan.platform)
            .collect()
    };
    let show_all = state.show_all_platforms;
    let toggle = controls::check_toggle(
        shell,
        SharedString::from("upd-show-all"),
        show_all,
        t!("settings.about.updateDialog.showAll").to_string(),
        cx,
    )
    .on_click(cx.listener(|this, _, _, cx| {
        let value = !this.update.download.show_all_platforms;
        this.set_show_all_update_platforms(value, cx);
    }));

    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(spacing::N10))
        .w_full()
        .min_w(px(0.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(spacing::N8))
                .child(toggle)
                .child(Tag::tone(visible.len().to_string(), TagTone::Neutral).tiny()),
        );

    if visible.is_empty() {
        body = body.child(
            div()
                .py(px(spacing::N18))
                .text_align(TextAlign::Center)
                .child(
                    Text::new(t!("settings.about.updateDialog.noAssets").to_string())
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Sm),
                ),
        );
    } else {
        let rows: Vec<AnyElement> = visible
            .iter()
            .enumerate()
            .map(|(index, asset)| asset_row(shell, plan, state, asset, index, cx))
            .collect();
        body = body.child(
            div()
                .id("upd-assets")
                .flex()
                .flex_col()
                .gap(px(spacing::N6))
                .max_h(px(264.))
                .overflow_y_scrollbar()
                .children(rows),
        );
    }

    body = body.child(download_dir_row(shell, plan, cx));

    if let Some(task) = state.task.as_ref() {
        body = body.child(progress_box(shell, task, cx));
    }
    body.into_any_element()
}

fn asset_row(
    _shell: &Shell,
    plan: &LauncherUpdatePlan,
    state: &UpdateDownloadState,
    asset: &LauncherUpdateAsset,
    index: usize,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let selected = asset.url == state.selected_url;
    let url = asset.url.clone();
    let current_platform = asset.platform == plan.platform;
    let platform_label = if current_platform {
        t!("settings.about.updateDialog.currentPlatform").to_string()
    } else {
        platform_label(&asset.platform)
    };
    let row = selectable_card(format!("upd-asset-{index}"), selected, cx)
        .flex()
        .items_start()
        .gap(px(spacing::N10))
        .p(px(spacing::N10))
        .px(px(spacing::N12))
        .rounded(px(radius::MD))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.select_update_asset(url.clone(), cx);
        }))
        .child(marker(selected, size::ICON_MD, MarkerStyle::Radio, cx))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .gap(px(spacing::N4))
                .child(
                    Text::new(asset.name.clone())
                        .tone(TextTone::Primary)
                        .size(TextSize::Sm)
                        .truncate(),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N6))
                        .child(if current_platform {
                            Tag::brand(platform_label).tiny()
                        } else {
                            Tag::tone(platform_label, TagTone::Neutral).tiny()
                        })
                        .child(
                            Text::new(format!(
                                "{} · {}",
                                arch_label(&asset.arch),
                                kind_label(&asset.kind)
                            ))
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_end()
                .gap(px(spacing::N4))
                .flex_none()
                .child(
                    Text::new(if asset.size > 0 {
                        fmt_size(asset.size)
                    } else {
                        "—".to_string()
                    })
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs),
                )
                .children(asset.recommended.then(|| {
                    Tag::tone(
                        t!("settings.about.updateDialog.recommended").to_string(),
                        TagTone::Success,
                    )
                    .tiny()
                })),
        );
    row.into_any_element()
}

fn download_dir_row(
    _shell: &Shell,
    plan: &LauncherUpdatePlan,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let is_default = plan.download_dir == plan.default_download_dir;
    div()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .w_full()
        .min_w(px(0.))
        .child(
            Icon::new(IconName::FolderOpen)
                .size(px(size::ICON_SM))
                .tone(TextTone::Tertiary),
        )
        .child(
            Text::new(t!("settings.about.updateDialog.downloadDir").to_string())
                .tone(TextTone::Secondary)
                .size(TextSize::Sm)
                .flex_none(),
        )
        .child(
            Text::new(plan.download_dir.clone())
                .tone(TextTone::Primary)
                .size(TextSize::Sm)
                .flex_1()
                .min_w(px(0.))
                .truncate(),
        )
        .children(is_default.then(|| {
            Tag::tone(
                t!("settings.about.updateDialog.defaultDir").to_string(),
                TagTone::Neutral,
            )
            .tiny()
        }))
        .child(
            button_sized(
                "upd-dir-change",
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .child(t!("settings.about.updateDialog.changeDir").to_string())
            .activate(cx, |this, window, cx| {
                this.pick_update_download_dir(window, cx);
            }),
        )
        .children((!is_default).then(|| {
            button_sized(
                "upd-dir-reset",
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .child(t!("settings.about.updateDialog.resetDir").to_string())
            .activate(cx, |this, _, cx| this.reset_update_download_dir(cx))
        }))
        .into_any_element()
}

fn progress_box(_shell: &Shell, task: &ToolDlSnapshot, cx: &mut Context<Shell>) -> AnyElement {
    let status = task.status;
    let (icon, tone) = status_visual(status);
    let percent = if task.total > 0 {
        (task.downloaded as f64 / task.total as f64 * 100.0).clamp(0.0, 100.0) as f32
    } else {
        0.0
    };
    let bar_tone = match status {
        ToolDlStatus::Done => ProgressTone::Success,
        ToolDlStatus::Error | ToolDlStatus::Cancelled => ProgressTone::Danger,
        _ => ProgressTone::Brand,
    };
    let mut box_el = Surface::page()
        .flex()
        .flex_col()
        .gap(px(spacing::N8))
        .p(px(spacing::N12))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .child(Icon::new(icon).size(px(size::ICON_SM)).tone(tone))
                .child(
                    Text::new(status_label(status))
                        .tone(tone)
                        .size(TextSize::Sm)
                        .weight(FontWeight::MEDIUM),
                )
                .child(div().flex_1())
                .children((task.total > 0).then(|| {
                    Text::new(format!("{}%", percent.floor() as u32))
                        .tone(TextTone::Secondary)
                        .size(TextSize::Xs)
                })),
        )
        .children(
            (task.total > 0).then(|| ProgressBar::new("upd-progress", percent, 6.0).tone(bar_tone)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N10))
                .child(
                    Text::new(if task.total > 0 {
                        format!("{} / {}", fmt_size(task.downloaded), fmt_size(task.total))
                    } else {
                        fmt_size(task.downloaded)
                    })
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs),
                )
                .children((task.speed > 0).then(|| {
                    Text::new(format!("{}/s", fmt_size(task.speed)))
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs)
                }))
                .children(eta_text(task).map(|eta| {
                    Text::new(t!("settings.about.updateDialog.eta", eta = eta).to_string())
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs)
                })),
        );

    if status == ToolDlStatus::Error
        && let Some(error) = task.error.as_ref()
    {
        box_el = box_el.child(
            Surface::muted()
                .flex()
                .items_start()
                .gap(px(spacing::N6))
                .p(px(spacing::N8))
                .border_color(rgba(Tone::Danger.color(cx)))
                .child(
                    Icon::new(IconName::CircleAlert)
                        .size(px(size::ICON_SM))
                        .tone(TextTone::Danger),
                )
                .child(
                    Text::new(format_error_full(error))
                        .tone(TextTone::Danger)
                        .size(TextSize::Xs)
                        .line_height(font::LH_NORMAL),
                ),
        );
    }

    let mut actions = div().flex().items_center().gap(px(spacing::N6));
    if status == ToolDlStatus::Downloading {
        actions = actions.child(task_button(
            "upd-pause",
            IconName::Pause,
            t!("settings.about.updateDialog.pause").to_string(),
            ButtonTone::Secondary,
            cx,
            |this, cx| this.pause_update_download(cx),
        ));
    }
    if status == ToolDlStatus::Paused {
        actions = actions.child(task_button(
            "upd-resume",
            IconName::Play,
            t!("settings.about.updateDialog.resume").to_string(),
            ButtonTone::Primary,
            cx,
            |this, cx| this.resume_update_download(cx),
        ));
    }
    if status == ToolDlStatus::Error {
        actions = actions.child(task_button(
            "upd-retry",
            IconName::RotateCcw,
            t!("common.action.retry").to_string(),
            ButtonTone::Primary,
            cx,
            |this, cx| this.resume_update_download(cx),
        ));
    }
    if matches!(
        status,
        ToolDlStatus::Queued
            | ToolDlStatus::Downloading
            | ToolDlStatus::Paused
            | ToolDlStatus::Error
    ) {
        actions = actions.child(task_button(
            "upd-cancel",
            IconName::X,
            t!("settings.about.updateDialog.cancel").to_string(),
            ButtonTone::Secondary,
            cx,
            |this, cx| this.cancel_update_download(cx),
        ));
    }
    if status == ToolDlStatus::Done {
        actions = actions.child(task_button(
            "upd-open-folder",
            IconName::FolderOpen,
            t!("settings.about.updateDialog.openFolder").to_string(),
            ButtonTone::Secondary,
            cx,
            |this, cx| this.open_update_download_folder(cx),
        ));
    }
    box_el = box_el.child(actions);
    box_el.into_any_element()
}

fn task_button(
    id: &'static str,
    icon: IconName,
    label: String,
    tone: ButtonTone,
    cx: &mut Context<Shell>,
    handler: impl Fn(&mut Shell, &mut Context<Shell>) + 'static,
) -> AnyElement {
    action_button(id, Some(icon), label, tone, ButtonSize::Sm, false, cx)
        .activate(cx, move |this, _, cx| handler(this, cx))
        .into_any_element()
}

fn status_visual(status: ToolDlStatus) -> (IconName, TextTone) {
    match status {
        ToolDlStatus::Queued => (IconName::Clock, TextTone::Secondary),
        ToolDlStatus::Downloading => (IconName::Download, TextTone::Brand),
        ToolDlStatus::Paused => (IconName::Pause, TextTone::Warning),
        ToolDlStatus::Done => (IconName::CircleCheck, TextTone::Success),
        ToolDlStatus::Error => (IconName::CircleAlert, TextTone::Danger),
        ToolDlStatus::Cancelled => (IconName::X, TextTone::Tertiary),
    }
}

fn status_label(status: ToolDlStatus) -> String {
    let key = match status {
        ToolDlStatus::Queued => "settings.about.updateDialog.queued",
        ToolDlStatus::Downloading => "settings.about.updateDialog.downloading",
        ToolDlStatus::Paused => "settings.about.updateDialog.paused",
        ToolDlStatus::Done => "settings.about.updateDialog.done",
        ToolDlStatus::Error => "settings.about.updateDialog.failed",
        ToolDlStatus::Cancelled => "common.action.cancel",
    };
    t!(key).to_string()
}

fn platform_label(value: &str) -> String {
    let key = match value {
        "windows" => "settings.about.updateDialog.platform.windows",
        "macos" => "settings.about.updateDialog.platform.macos",
        "linux" => "settings.about.updateDialog.platform.linux",
        _ => "settings.about.updateDialog.platform.other",
    };
    t!(key).to_string()
}

fn arch_label(value: &str) -> String {
    let key = match value {
        "x64" => "settings.about.updateDialog.arch.x64",
        "arm64" => "settings.about.updateDialog.arch.arm64",
        "universal" => "settings.about.updateDialog.arch.universal",
        "x86" => "settings.about.updateDialog.arch.x86",
        _ => "settings.about.updateDialog.arch.other",
    };
    t!(key).to_string()
}

fn kind_label(value: &str) -> String {
    let key = match value {
        "setup" => "settings.about.updateDialog.kind.setup",
        "msi" => "settings.about.updateDialog.kind.msi",
        "portable" => "settings.about.updateDialog.kind.portable",
        "dmg" => "settings.about.updateDialog.kind.dmg",
        "appimage" => "settings.about.updateDialog.kind.appimage",
        "deb" => "settings.about.updateDialog.kind.deb",
        "rpm" => "settings.about.updateDialog.kind.rpm",
        "archive" => "settings.about.updateDialog.kind.archive",
        "zip" => "settings.about.updateDialog.kind.zip",
        _ => "settings.about.updateDialog.kind.other",
    };
    t!(key).to_string()
}

fn eta_text(task: &ToolDlSnapshot) -> Option<String> {
    if task.status != ToolDlStatus::Downloading || task.total == 0 || task.speed < 1024 {
        return None;
    }
    let remain = task.total.saturating_sub(task.downloaded);
    if remain == 0 {
        return None;
    }
    let seconds = remain.div_ceil(task.speed);
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;
    Some(if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    })
}
