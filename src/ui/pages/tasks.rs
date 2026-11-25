//! 任务中心：下载任务总览与逐任务进度（复刻 Tauri DownloadDetail 布局）。

use std::sync::atomic::Ordering;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{InstallTaskState, Shell};
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::theme::*;

impl Shell {
    fn task_status(&self, task: &InstallTaskState) -> (String, u32, String) {
        let error = task.error.lock().ok().and_then(|value| value.clone());
        let finished = task.done.load(Ordering::Relaxed);
        let cancelled = task.cancel.load(Ordering::Relaxed);
        if let Some(error) = error {
            return (
                t!("tasks.status.failed").to_string(),
                self.palette.danger,
                error.lines().next().unwrap_or("").to_string(),
            );
        }
        if finished {
            return (
                t!("tasks.status.done").to_string(),
                self.palette.success,
                String::new(),
            );
        }
        if cancelled {
            return (
                t!("tasks.status.cancelled").to_string(),
                self.palette.text_tertiary,
                String::new(),
            );
        }
        (
            t!("tasks.status.running").to_string(),
            self.palette.brand,
            String::new(),
        )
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

        let overview = div()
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
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(60.))
                            .h(px(8.))
                            .rounded(px(radius::XS))
                            .bg(rgba(palette.surface_hover))
                            .overflow_hidden()
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(total_percent / 100.0))
                                    .rounded(px(radius::XS))
                                    .bg(rgba(palette.brand)),
                            ),
                    )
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
            );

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
                let (status_text, status_color, error_text) = self.task_status(task);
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
                            .child(
                                div()
                                    .px(px(spacing::N7))
                                    .py(px(spacing::N2))
                                    .rounded(px(radius::XS))
                                    .bg(rgba(palette.surface_hover))
                                    .text_size(px(font::XS))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgba(status_color))
                                    .child(status_text),
                            )
                            .children(if !finished && !canceled {
                                Some(
                                    ui_button(
                                        self,
                                        SharedString::from(format!("task-cancel-{index}")),
                                        ButtonTone::Ghost,
                                        false,
                                        cx,
                                    )
                                    .size(px(size::ICON_BOX_LG))
                                    .px(px(0.))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.cancel_install(index, cx);
                                    }))
                                    .child(Icon::new(IconName::X).size(px(size::ICON_SM))),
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
                            .child(
                                div()
                                    .flex_1()
                                    .h(px(6.))
                                    .rounded(px(radius::XXS))
                                    .bg(rgba(palette.surface_hover))
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .h_full()
                                            .w(relative(percent / 100.0))
                                            .rounded(px(radius::XXS))
                                            .bg(rgba(palette.brand)),
                                    ),
                            )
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
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spacing::N8))
                .child(
                    Icon::new(IconName::Download)
                        .size(px(44.))
                        .text_color(rgba(palette.text_tertiary)),
                )
                .child(
                    div()
                        .text_size(px(font::MD))
                        .text_color(rgba(palette.text_secondary))
                        .child(t!("tasks.empty").to_string()),
                )
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(palette.text_tertiary))
                        .child(t!("tasks.emptyHint").to_string()),
                )
                .into_any_element()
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
