//! 任务中心：下载任务总览与逐任务进度（复刻 Tauri DownloadDetail 布局）。

use std::sync::atomic::Ordering;

use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{InstallTaskState, Shell};
use crate::ui::components::badge::{Badge, BadgeTone, badge};
use crate::ui::components::button::{IconActionTone, icon_action};
use crate::ui::components::empty::{EmptyState, empty_state};
use crate::ui::components::progress::{ProgressBar, progress_bar};
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::format::format_error_text;
use crate::ui::theme::*;

impl Shell {
    fn task_status(&self, task: &InstallTaskState) -> (String, BadgeTone, String) {
        let error = task.error.lock().ok().and_then(|value| value.clone());
        let finished = task.done.load(Ordering::Relaxed);
        let cancelled = task.cancel.load(Ordering::Relaxed);
        if let Some(error) = error {
            return (
                t!("tasks.status.failed").to_string(),
                BadgeTone::Danger,
                format_error_text(&error),
            );
        }
        if finished {
            return (
                t!("tasks.status.done").to_string(),
                BadgeTone::Success,
                String::new(),
            );
        }
        if cancelled {
            return (
                t!("tasks.status.cancelled").to_string(),
                BadgeTone::Neutral,
                String::new(),
            );
        }
        (
            t!("tasks.status.running").to_string(),
            BadgeTone::Brand,
            String::new(),
        )
    }

    /// 任务总览统计块：整体进度、任务数与剩余文件数。
    fn tasks_overview(&self, total_percent: f32, total_done: u64, total_all: u64) -> AnyElement {
        let palette = self.palette;
        div()
            .flex()
            .items_center()
            .gap(px(spacing::N28))
            .p(px(spacing::N16))
            .px(px(spacing::N20))
            .rounded(px(radius::MD))
            .border_1()
            .border_color(rgba(palette.border_default))
            .bg(rgba(palette.surface_card))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N14))
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N2))
                            .child(
                                div()
                                    .text_size(px(font::DISPLAY))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgba(palette.brand))
                                    .child(format!("{}", total_percent.floor() as u32)),
                            )
                            .child(
                                div()
                                    .text_size(px(font::MD))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgba(palette.brand))
                                    .child("%"),
                            ),
                    )
                    .child(div().flex().flex_1().min_w(px(60.)).child(progress_bar(
                        self,
                        ProgressBar {
                            percent: total_percent,
                            height: 8.0,
                            fill: palette.brand,
                            track: Some(palette.surface_hover),
                        },
                    )))
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.text_tertiary))
                            .child(
                                t!(
                                    "tasks.overview.count",
                                    count = self.install.tasks.len().to_string()
                                )
                                .to_string(),
                            ),
                    ),
            )
            .child(
                div().flex().gap(px(spacing::N24)).child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N2))
                        .child(
                            div()
                                .text_size(px(font::XS))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba(palette.text_tertiary))
                                .child(t!("tasks.overview.remainingFiles").to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(font::LG))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgba(palette.text_primary))
                                .child(format!("{}", total_all.saturating_sub(total_done))),
                        ),
                ),
            )
            .into_any_element()
    }

    pub(crate) fn tasks_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let mut total_done = 0u64;
        let mut total_all = 0u64;
        for task in &self.install.tasks {
            if let Ok(progress) = task.progress.lock() {
                total_done += progress.done;
                total_all += progress.total;
            }
        }
        let total_percent = if total_all > 0 {
            (total_done as f32 / total_all as f32 * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };
        let has_tasks = !self.install.tasks.is_empty();
        let overview = self.tasks_overview(total_percent, total_done, total_all);

        let cards: Vec<AnyElement> = self
            .install
            .tasks
            .iter()
            .enumerate()
            .map(|(index, task)| {
                let progress = task
                    .progress
                    .lock()
                    .map(|value| value.clone())
                    .unwrap_or_default();
                let (status_text, status_tone, error_text) = self.task_status(task);
                let canceled = task.cancel.load(Ordering::Relaxed);
                let finished = task.done.load(Ordering::Relaxed);
                let percent = if progress.total > 0 {
                    (progress.done as f32 / progress.total as f32 * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };
                let mut card = div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N6))
                    .p(px(spacing::N14))
                    .px(px(spacing::N16))
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .bg(rgba(palette.surface_card))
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
                                    .child(task.title.clone()),
                            )
                            .child(badge(self, Badge::new(status_text, status_tone)))
                            .children(if !finished && !canceled {
                                Some(
                                    icon_action(
                                        self,
                                        SharedString::from(format!("task-cancel-{index}")),
                                        IconName::X,
                                        IconActionTone::Neutral,
                                        size::ICON_BOX_LG,
                                        cx,
                                    )
                                    .tip(t!("common.action.cancelTask"))
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.cancel_install(index, cx);
                                        },
                                    )),
                                )
                            } else {
                                None
                            }),
                    );
                if !finished && !canceled {
                    card = card.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(progress_bar(
                                self,
                                ProgressBar {
                                    percent,
                                    height: 6.0,
                                    fill: palette.brand,
                                    track: Some(palette.surface_hover),
                                },
                            ))
                            .child(
                                div()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(palette.text_tertiary))
                                    .child(format!("{}%", percent.floor() as u32)),
                            )
                            .child(
                                div()
                                    .max_w(px(220.))
                                    .truncate()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(palette.text_tertiary))
                                    .child(progress.current.clone()),
                            ),
                    );
                }
                if !error_text.is_empty() {
                    card = card.child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.danger))
                            .child(error_text),
                    );
                }
                card.into_any_element()
            })
            .collect();

        let body: AnyElement = if !has_tasks {
            empty_state(
                self,
                EmptyState::page(t!("tasks.empty").to_string())
                    .icon(IconName::Download)
                    .icon_size(44.)
                    .hint(t!("tasks.emptyHint").to_string())
                    .grow(),
            )
        } else {
            div()
                .flex_1()
                .min_h(px(0.))
                .overflow_hidden()
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .children(cards)
                .into_any_element()
        };

        let mut page = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N14))
            .flex_1()
            .h_full()
            .bg(rgba(palette.surface_page))
            .p(px(spacing::N16))
            .px(px(spacing::N20))
            .pb(px(spacing::N20))
            .overflow_hidden();
        if has_tasks {
            page = page.child(overview);
        }
        page.child(body).into_any_element()
    }
}
