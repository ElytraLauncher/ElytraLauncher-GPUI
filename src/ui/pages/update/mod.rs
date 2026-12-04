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

mod rows;
mod status;

use rows::*;
use status::*;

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
