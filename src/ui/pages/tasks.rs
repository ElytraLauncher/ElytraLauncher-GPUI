//! 任务中心：下载任务总览与逐任务进度（复刻 Tauri DownloadDetail 布局）。

use std::sync::atomic::Ordering;

use crate::ui::ds::icon::IconName;
use crate::ui::ds::progress::{ProgressBar, ProgressTone};
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::tag::{Tag, TagTone};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{InstallTaskState, Shell};
use crate::ui::components::badge::BadgeTone;
use crate::ui::components::button::{ButtonTone, IconActionTone, button as ui_button, icon_action};
use crate::ui::components::empty::{EmptyState, empty_state};
use crate::ui::components::task_steps::task_steps;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::format::{fmt_size, format_error_text};
use crate::ui::theme::*;

fn fmt_speed(bytes_per_second: u64) -> String {
    format!("{}/s", fmt_size(bytes_per_second))
}

fn fmt_eta(seconds: Option<u64>) -> String {
    match seconds {
        Some(seconds) => {
            let hours = seconds / 3600;
            let minutes = (seconds % 3600) / 60;
            let seconds = seconds % 60;
            if hours > 0 {
                format!("{hours}:{minutes:02}:{seconds:02}")
            } else {
                format!("{minutes}:{seconds:02}")
            }
        }
        None => "—".to_string(),
    }
}

impl Shell {
    fn task_status(&self, task: &InstallTaskState) -> (String, BadgeTone, String) {
        let error = task.error.lock().ok().and_then(|value| value.clone());
        let finished = task.done.load(Ordering::Relaxed);
        let cancelled = task.cancel.load(Ordering::Relaxed);
        if task.paused.load(Ordering::Relaxed) {
            return (
                t!("tasks.status.paused").to_string(),
                BadgeTone::Neutral,
                String::new(),
            );
        }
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

    fn task_status_badge(&self, label: String, tone: BadgeTone) -> AnyElement {
        let tone = match tone {
            BadgeTone::Brand => TagTone::Brand,
            BadgeTone::Success => TagTone::Success,
            BadgeTone::Danger => TagTone::Danger,
            BadgeTone::Neutral | BadgeTone::Color(_) => TagTone::Neutral,
        };
        Tag::tone(label, tone).into_any_element()
    }

    /// 任务总览统计块：整体进度、任务数、速度、ETA 与剩余文件数。
    fn tasks_overview(
        &self,
        total_percent: f32,
        total_done: u64,
        total_all: u64,
        total_speed: u64,
        eta: Option<u64>,
    ) -> AnyElement {
        let stat = |label: String, value: String| {
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .child(
                    Text::new(label)
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs)
                        .weight(FontWeight::SEMIBOLD),
                )
                .child(
                    Text::new(value)
                        .tone(TextTone::Primary)
                        .size(TextSize::Lg)
                        .weight(FontWeight::BOLD),
                )
                .into_any_element()
        };
        Surface::card()
            .flex()
            .items_center()
            .gap(px(spacing::N28))
            .p(px(spacing::N16))
            .px(px(spacing::N20))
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
                                Text::new(format!("{}", total_percent.floor() as u32))
                                    .tone(TextTone::Brand)
                                    .size(TextSize::Display)
                                    .weight(FontWeight::BOLD),
                            )
                            .child(
                                Text::new("%")
                                    .tone(TextTone::Brand)
                                    .size(TextSize::Md)
                                    .weight(FontWeight::BOLD),
                            ),
                    )
                    .child(
                        div().flex().flex_1().min_w(px(60.)).child(
                            ProgressBar::new("tasks-overview-progress", total_percent, 8.0)
                                .tone(ProgressTone::Brand),
                        ),
                    )
                    .child(
                        Text::new(t!(
                            "tasks.overview.count",
                            count = self.install.tasks.len().to_string()
                        ))
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Sm),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(spacing::N24))
                    .child(stat(
                        t!("tasks.overview.speed").to_string(),
                        fmt_speed(total_speed),
                    ))
                    .child(stat(t!("tasks.overview.eta").to_string(), fmt_eta(eta)))
                    .child(stat(
                        t!("tasks.overview.remainingFiles").to_string(),
                        total_all.saturating_sub(total_done).to_string(),
                    )),
            )
            .into_any_element()
    }

    pub(crate) fn tasks_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut total_done = 0u64;
        let mut total_all = 0u64;
        let mut total_speed = 0u64;
        let mut bytes_done = 0u64;
        let mut bytes_total = 0u64;
        let mut task_eta: Option<u64> = None;
        let mut percent_sum = 0.0f32;
        let mut active_count = 0u32;
        for task in &self.install.tasks {
            let inactive = task.done.load(Ordering::Relaxed)
                || task.cancel.load(Ordering::Relaxed)
                || task.paused.load(Ordering::Relaxed)
                || task.error.lock().ok().is_some_and(|error| error.is_some());
            if inactive {
                continue;
            }
            if let Ok(progress) = task.progress.lock() {
                total_done += progress.done;
                total_all += progress.total;
                total_speed += progress.speed_bps;
                bytes_done += progress.bytes_done;
                bytes_total += progress.bytes_total;
                let percent = if progress.percent > 0.0 {
                    progress.percent
                } else if progress.total > 0 {
                    progress.done as f32 / progress.total as f32 * 100.0
                } else {
                    0.0
                };
                percent_sum += percent.clamp(0.0, 100.0);
                active_count += 1;
                if progress.eta_seconds.is_some() {
                    task_eta = match task_eta {
                        Some(current) => progress.eta_seconds.map(|next| current.min(next)),
                        None => progress.eta_seconds,
                    };
                }
            }
        }
        let eta = if total_speed > 0 && bytes_total > bytes_done {
            Some((bytes_total - bytes_done) / total_speed)
        } else {
            task_eta
        };
        let total_percent = if active_count > 0 {
            percent_sum / active_count as f32
        } else {
            0.0
        };
        let has_tasks = !self.install.tasks.is_empty();
        let overview = self.tasks_overview(total_percent, total_done, total_all, total_speed, eta);
        let recovery = (!self.interrupted_tasks.is_empty()).then(|| {
            let names = self
                .interrupted_tasks
                .iter()
                .map(|job| job.name.clone())
                .collect::<Vec<_>>()
                .join(" / ");
            let resume = ui_button(
                self,
                "task-resume-interrupted",
                ButtonTone::Primary,
                self.interrupted_loading,
                cx,
            )
            .h(px(size::BUTTON_H_SM))
            .on_click(cx.listener(|this, _, _, cx| {
                this.resume_interrupted_tasks(cx);
            }))
            .child(t!("tasks.recovery.resumeAll").to_string());
            let dismiss = ui_button(
                self,
                "task-dismiss-interrupted",
                ButtonTone::Secondary,
                self.interrupted_loading,
                cx,
            )
            .h(px(size::BUTTON_H_SM))
            .on_click(cx.listener(|this, _, _, cx| {
                this.dismiss_interrupted_tasks(cx);
            }))
            .child(t!("tasks.recovery.ignoreAll").to_string());
            Surface::brand()
                .flex()
                .items_center()
                .gap(px(spacing::N10))
                .p(px(spacing::N10))
                .px(px(spacing::N14))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N2))
                        .flex_1()
                        .min_w(px(0.))
                        .child(
                            Text::new(t!(
                                "tasks.recovery.title",
                                count = self.interrupted_tasks.len().to_string()
                            ))
                            .tone(TextTone::Brand)
                            .size(TextSize::Sm)
                            .weight(FontWeight::SEMIBOLD),
                        )
                        .child(
                            Text::new(names)
                                .tone(TextTone::Secondary)
                                .size(TextSize::Xs)
                                .truncate(),
                        ),
                )
                .child(resume)
                .child(dismiss)
                .into_any_element()
        });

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
                let paused = task.paused.load(Ordering::Relaxed);
                let waiting = task.waiting.lock().ok().and_then(|value| value.clone());
                let percent = if progress.percent > 0.0 {
                    progress.percent.clamp(0.0, 100.0)
                } else if progress.total > 0 {
                    (progress.done as f32 / progress.total as f32 * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };
                let mut card = Surface::card()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N6))
                    .p(px(spacing::N11))
                    .px(px(spacing::N14))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(
                                Text::new(task.title.clone())
                                    .tone(TextTone::Primary)
                                    .size(TextSize::Md)
                                    .weight(FontWeight::SEMIBOLD)
                                    .flex_1()
                                    .min_w(px(0.))
                                    .truncate(),
                            )
                            .child(self.task_status_badge(status_text, status_tone))
                            .children(if paused {
                                Some(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(spacing::N2))
                                        .child(
                                            icon_action(
                                                self,
                                                SharedString::from(format!("task-resume-{index}")),
                                                IconName::Play,
                                                IconActionTone::Neutral,
                                                size::ICON_BOX_LG,
                                                cx,
                                            )
                                            .tip(t!("tasks.resumeDownload"))
                                            .on_click(
                                                cx.listener(move |this, _, _, cx| {
                                                    this.resume_install(index, cx);
                                                }),
                                            ),
                                        )
                                        .child(
                                            icon_action(
                                                self,
                                                SharedString::from(format!("task-dismiss-{index}")),
                                                IconName::X,
                                                IconActionTone::Neutral,
                                                size::ICON_BOX_LG,
                                                cx,
                                            )
                                            .tip(t!("tasks.dismissPaused"))
                                            .on_click(
                                                cx.listener(move |this, _, _, cx| {
                                                    this.dismiss_paused_install(index, cx);
                                                }),
                                            ),
                                        ),
                                )
                            } else if !finished && !canceled {
                                Some(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(spacing::N2))
                                        .children(
                                            (task.pausable
                                                && task.task_id.is_some()
                                                && waiting.is_none())
                                            .then(|| {
                                                icon_action(
                                                    self,
                                                    SharedString::from(format!(
                                                        "task-pause-{index}"
                                                    )),
                                                    IconName::Pause,
                                                    IconActionTone::Neutral,
                                                    size::ICON_BOX_LG,
                                                    cx,
                                                )
                                                .tip(t!("tasks.pause"))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.pause_install(index, cx);
                                                }))
                                            }),
                                        )
                                        .child(
                                            icon_action(
                                                self,
                                                SharedString::from(format!("task-cancel-{index}")),
                                                IconName::X,
                                                IconActionTone::Neutral,
                                                size::ICON_BOX_LG,
                                                cx,
                                            )
                                            .tip(t!("common.action.cancelTask"))
                                            .on_click(
                                                cx.listener(move |this, _, _, cx| {
                                                    this.cancel_install(index, cx);
                                                }),
                                            ),
                                        ),
                                )
                            } else {
                                Some(
                                    div().child(
                                        icon_action(
                                            self,
                                            SharedString::from(format!("task-close-{index}")),
                                            IconName::X,
                                            IconActionTone::Neutral,
                                            size::ICON_BOX_LG,
                                            cx,
                                        )
                                        .tip(t!("common.action.close"))
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.dismiss_task(index, cx);
                                            }),
                                        ),
                                    ),
                                )
                            }),
                    );
                if (!finished && !canceled) || paused {
                    card = card.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N4))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N8))
                                    .child(
                                        ProgressBar::new(
                                            SharedString::from(format!("task-progress-{index}")),
                                            percent,
                                            6.0,
                                        )
                                        .tone(ProgressTone::Brand),
                                    )
                                    .child(
                                        Text::new(format!("{}%", percent.floor() as u32))
                                            .tone(TextTone::Tertiary)
                                            .size(TextSize::Sm)
                                            .flex_none(),
                                    )
                                    .children((progress.speed_bps > 0).then(|| {
                                        Text::new(fmt_speed(progress.speed_bps))
                                            .tone(TextTone::Tertiary)
                                            .size(TextSize::Sm)
                                            .flex_none()
                                    })),
                            )
                            .children((!progress.current.trim().is_empty()).then(|| {
                                Text::new(progress.current.clone())
                                    .tone(TextTone::Tertiary)
                                    .size(TextSize::Xs)
                                    .w_full()
                                    .min_w(px(0.))
                                    .truncate()
                            })),
                    );
                }
                if !progress.steps.is_empty() {
                    card = card.child(task_steps(self, &progress.steps, cx));
                }
                if let Some(waiting) = waiting {
                    let retry = ui_button(
                        self,
                        SharedString::from(format!("task-retry-{index}")),
                        ButtonTone::Primary,
                        false,
                        cx,
                    )
                    .h(px(size::BUTTON_H_SM))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.decide_waiting_task(index, "retry", cx);
                    }))
                    .child(t!("tasks.waiting.retry").to_string());
                    let skip = ui_button(
                        self,
                        SharedString::from(format!("task-skip-{index}")),
                        ButtonTone::Secondary,
                        false,
                        cx,
                    )
                    .h(px(size::BUTTON_H_SM))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.decide_waiting_task(index, "skip", cx);
                    }))
                    .child(t!("tasks.waiting.skip").to_string());
                    let cancel = ui_button(
                        self,
                        SharedString::from(format!("task-waiting-cancel-{index}")),
                        ButtonTone::Secondary,
                        false,
                        cx,
                    )
                    .h(px(size::BUTTON_H_SM))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.decide_waiting_task(index, "cancel", cx);
                    }))
                    .child(t!("tasks.waiting.cancel").to_string());
                    card = card.child(
                        Surface::warning()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N6))
                            .p(px(spacing::N10))
                            .rounded(px(radius::SM))
                            .child(
                                Text::new(t!("tasks.waiting.title"))
                                    .tone(TextTone::Warning)
                                    .size(TextSize::Sm)
                                    .weight(FontWeight::SEMIBOLD),
                            )
                            .child(
                                Text::new(t!("tasks.waiting.file", name = waiting.file_name))
                                    .tone(TextTone::Primary)
                                    .size(TextSize::Sm),
                            )
                            .child(
                                Text::new(format_error_text(&waiting.error))
                                    .tone(TextTone::Danger)
                                    .size(TextSize::Xs),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N8))
                                    .child(retry)
                                    .child(skip)
                                    .child(cancel),
                            ),
                    );
                }
                if !error_text.is_empty() {
                    card = card.child(
                        Text::new(error_text)
                            .tone(TextTone::Danger)
                            .size(TextSize::Xs),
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
                .id("tasks-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scrollbar()
                .flex()
                .flex_col()
                .gap(px(spacing::N12))
                .children(cards)
                .into_any_element()
        };

        let mut page = Surface::page()
            .flex()
            .flex_col()
            .gap(px(spacing::N14))
            .flex_1()
            .h_full()
            .relative()
            .border_0()
            .rounded_b(px(radius::LG))
            .p(px(spacing::N16))
            .px(px(spacing::N20))
            .pb(px(spacing::N20))
            .overflow_hidden();
        if let Some(recovery) = recovery {
            page = page.child(recovery);
        }
        if has_tasks {
            page = page.child(overview);
        }
        page.child(body).into_any_element()
    }
}
