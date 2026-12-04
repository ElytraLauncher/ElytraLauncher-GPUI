use super::map::fmt_download_eta;
use super::*;

impl Shell {
    pub(crate) fn tool_download_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let start = ui_button("tdl-start", ButtonTone::Primary, false, cx)
            .gap(px(spacing::N6))
            .on_click(cx.listener(|this, _, window, cx| {
                this.start_tool_download(window, cx);
            }))
            .child(Icon::new(IconName::Download).size(px(size::ICON_SM)))
            .child(t!("tools.download.start").to_string());
        let clear = self.tool_button_action(
            "tdl-clear",
            IconName::Trash,
            t!("tools.download.clearFinished").to_string(),
            false,
            std::rc::Rc::new(|this, cx| this.clear_tool_downloads(cx)),
            cx,
        );
        let pick_dir = ui_button("tdl-pick-dir", ButtonTone::Secondary, false, cx)
            .gap(px(spacing::N6))
            .px(px(spacing::N16))
            .rounded(px(radius::MD))
            .on_click(cx.listener(|this, _, window, cx| this.pick_tool_dl_dir(window, cx)))
            .child(Icon::new(IconName::FolderOpen).size(px(size::ICON_SM)))
            .child(
                Text::new(t!("tools.download.chooseDir").to_string())
                    .tone(TextTone::Secondary)
                    .size(TextSize::Sm)
                    .weight(FontWeight::MEDIUM),
            );
        let tasks: Vec<AnyElement> = self
            .tools
            .tool_dl_tasks
            .iter()
            .map(|task| self.tool_download_task_card(task, cx))
            .collect();
        let task_list: AnyElement = if tasks.is_empty() {
            empty_state(
                self,
                EmptyState::panel(t!("tools.download.empty").to_string(), 120.),
            )
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .w_full()
                .min_w(px(0.))
                .children(tasks)
                .into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(controls::text_area(
                self,
                &self.tools.tool_dl_urls_input,
                84.,
                self.download.urls_focused,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.download.saveDir").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tools.tool_dl_dir_input)),
                    )
                    .child(pick_dir),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N16))
                    .child(
                        Text::new(t!("tools.download.concurrent").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm),
                    )
                    .child(number_input(self, &self.tools.tool_dl_files_input, 56.))
                    .child(
                        Text::new(t!("tools.download.segments").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm),
                    )
                    .child(number_input(self, &self.tools.tool_dl_segments_input, 56.)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(start)
                    .child(clear),
            )
            .child(task_list)
            .into_any_element()
    }

    fn tool_download_task_card(&self, task: &ToolDlSnapshot, cx: &mut Context<Self>) -> AnyElement {
        let status = task.status;
        let (status_label, status_tone) = match status {
            ToolDlStatus::Queued => (
                t!("tools.download.statusQueued").to_string(),
                TagTone::Neutral,
            ),
            ToolDlStatus::Downloading => (
                t!("tools.download.statusDownloading").to_string(),
                TagTone::Brand,
            ),
            ToolDlStatus::Paused => (
                t!("tools.download.statusPaused").to_string(),
                TagTone::Warning,
            ),
            ToolDlStatus::Done => (
                t!("tools.download.statusDone").to_string(),
                TagTone::Success,
            ),
            ToolDlStatus::Error => (
                t!("tools.download.statusError").to_string(),
                TagTone::Danger,
            ),
            ToolDlStatus::Cancelled => (
                t!("tools.download.statusCancelled").to_string(),
                TagTone::Neutral,
            ),
        };
        let mode = match status {
            ToolDlStatus::Queued => t!("tools.download.modeWaiting").to_string(),
            ToolDlStatus::Downloading
                if task.segments == 0 || (!task.ranged && task.segments > 1) =>
            {
                t!("tools.download.modeProbing").to_string()
            }
            ToolDlStatus::Downloading if task.ranged => t!(
                "tools.download.modeSegments",
                count = task.segments.max(1).to_string()
            )
            .to_string(),
            ToolDlStatus::Downloading => t!("tools.download.modeSingle").to_string(),
            _ => String::new(),
        };
        let percent = if task.total > 0 {
            (task.downloaded as f32 / task.total as f32 * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };
        let mut meta = Vec::new();
        if task.total > 0 {
            meta.push(format!(
                "{} / {}",
                fmt_size(task.downloaded),
                fmt_size(task.total)
            ));
        } else if task.downloaded > 0 {
            meta.push(fmt_size(task.downloaded));
        }
        if task.speed > 0 {
            meta.push(format!("{}/s", fmt_size(task.speed)));
            if task.total > task.downloaded {
                let remaining = (task.total - task.downloaded) / task.speed;
                meta.push(
                    t!(
                        "tools.download.remaining",
                        eta = fmt_download_eta(remaining)
                    )
                    .to_string(),
                );
            }
        }
        let progress_tone = match status {
            ToolDlStatus::Done => ProgressTone::Success,
            ToolDlStatus::Error => ProgressTone::Danger,
            _ => ProgressTone::Brand,
        };
        let id = task.id.clone();
        let mut actions: Vec<AnyElement> = Vec::new();
        if status == ToolDlStatus::Downloading {
            let action_id = id.clone();
            actions.push(
                icon_action(
                    self,
                    SharedString::from(format!("tdl-pause-{id}")),
                    IconName::Pause,
                    IconActionTone::Neutral,
                    size::ICON_BOX,
                    cx,
                )
                .tip(t!("tools.download.pause"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pause_tool_download(&action_id, cx);
                }))
                .into_any_element(),
            );
        }
        if matches!(status, ToolDlStatus::Paused | ToolDlStatus::Error) {
            let action_id = id.clone();
            actions.push(
                icon_action(
                    self,
                    SharedString::from(format!("tdl-resume-{id}")),
                    IconName::Play,
                    IconActionTone::Neutral,
                    size::ICON_BOX,
                    cx,
                )
                .tip(t!("tools.download.resume"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.resume_tool_download(&action_id, cx);
                }))
                .into_any_element(),
            );
        }
        if matches!(status, ToolDlStatus::Queued | ToolDlStatus::Downloading) {
            let action_id = id.clone();
            actions.push(
                icon_action(
                    self,
                    SharedString::from(format!("tdl-cancel-{id}")),
                    IconName::X,
                    IconActionTone::Neutral,
                    size::ICON_BOX,
                    cx,
                )
                .tip(t!("tools.download.cancel"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cancel_tool_download(&action_id, cx);
                }))
                .into_any_element(),
            );
        }
        if status == ToolDlStatus::Done {
            let action_id = id.clone();
            actions.push(
                icon_action(
                    self,
                    SharedString::from(format!("tdl-folder-{id}")),
                    IconName::FolderOpen,
                    IconActionTone::Neutral,
                    size::ICON_BOX,
                    cx,
                )
                .tip(t!("tools.download.openFolder"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_tool_download_folder(&action_id, cx);
                }))
                .into_any_element(),
            );
        }
        if matches!(
            status,
            ToolDlStatus::Done | ToolDlStatus::Error | ToolDlStatus::Cancelled
        ) {
            let action_id = id.clone();
            actions.push(
                icon_action(
                    self,
                    SharedString::from(format!("tdl-remove-{id}")),
                    IconName::Trash,
                    IconActionTone::Neutral,
                    size::ICON_BOX,
                    cx,
                )
                .tip(t!("tools.download.remove"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.remove_tool_download(&action_id, cx);
                }))
                .into_any_element(),
            );
        }
        let mut card = Surface::card()
            .flex()
            .flex_col()
            .gap(px(spacing::N6))
            .w_full()
            .min_w(px(0.))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .w_full()
                    .min_w(px(0.))
                    .child(
                        Text::new(task.file_name.clone())
                            .tone(TextTone::Primary)
                            .size(TextSize::Sm)
                            .weight(FontWeight::MEDIUM)
                            .flex_1()
                            .min_w(px(0.))
                            .truncate(),
                    )
                    .child(Tag::tone(status_label, status_tone).tiny())
                    .children(
                        (!mode.is_empty())
                            .then(|| Text::new(mode).tone(TextTone::Tertiary).size(TextSize::Xxs)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N2))
                            .children(actions),
                    ),
            );
        if matches!(
            status,
            ToolDlStatus::Queued | ToolDlStatus::Downloading | ToolDlStatus::Paused
        ) {
            card = card.child(
                ProgressBar::new(
                    SharedString::from(format!("tdl-progress-{}", task.id)),
                    percent,
                    4.0,
                )
                .tone(progress_tone),
            );
        }
        if !meta.is_empty() {
            card = card.child(
                Text::new(meta.join(" · "))
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs)
                    .w_full()
                    .min_w(px(0.))
                    .whitespace_normal(),
            );
        }
        if let Some(error) = task.error.as_deref() {
            card = card.child(
                Text::new(crate::ui::format::format_error_text(error))
                    .tone(TextTone::Danger)
                    .size(TextSize::Xs)
                    .w_full()
                    .min_w(px(0.))
                    .whitespace_normal(),
            );
        }
        card.into_any_element()
    }
}
