use super::*;

struct NoopSink;

impl EventSink for NoopSink {
    fn send(&self, _event: &'static str, _payload: Value) {}
}

impl Shell {
    pub(crate) fn save_update_download_dir(&mut self, dir: String, cx: &mut Context<Self>) {
        let config = LauncherUpdateConfig {
            download_dir: dir.trim().to_string(),
        };
        let _ = persist::save_launcher_update_config(&config);
        if let Some(plan) = self.update_download.plan.as_mut() {
            plan.download_dir = if config.download_dir.is_empty() {
                plan.default_download_dir.clone()
            } else {
                config.download_dir
            };
        }
        cx.notify();
    }

    pub(crate) fn pick_update_download_dir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.update_download.plan.is_none() {
            return;
        }
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.first() else {
                return;
            };
            let dir = path.display().to_string();
            this.update(cx, |this, cx| this.save_update_download_dir(dir, cx))
                .ok();
        })
        .detach();
    }

    pub(crate) fn reset_update_download_dir(&mut self, cx: &mut Context<Self>) {
        self.save_update_download_dir(String::new(), cx);
    }

    pub(crate) fn start_update_download(&mut self, cx: &mut Context<Self>) {
        let (Some(plan), Some(asset)) = (
            self.update_download.plan.as_ref(),
            self.selected_update_asset(),
        ) else {
            return;
        };
        let url = asset.url.clone();
        let dir = plan.download_dir.clone();
        let sink: Arc<dyn EventSink> = Arc::new(NoopSink);
        let result =
            util::block_on(async move { tooldl::enqueue(sink, vec![url], dir, DOWNLOAD_SEGMENTS) });
        match result {
            Ok(ids) => {
                self.update_download.task_id = ids.into_iter().next();
                self.update_download.task = None;
                self.ensure_update_download_polling(cx);
            }
            Err(error) => {
                let message = format_error_text(&error.to_string());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn pause_update_download(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.update_download.task_id.clone() else {
            return;
        };
        if let Err(error) = tooldl::pause(&id) {
            let message = format_error_text(&error.to_string());
            self.show_toast(message, cx);
        }
        cx.notify();
    }

    pub(crate) fn resume_update_download(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.update_download.task_id.clone() else {
            return;
        };
        let sink: Arc<dyn EventSink> = Arc::new(NoopSink);
        let result = util::block_on(async move { tooldl::resume(sink, &id) });
        if let Err(error) = result {
            let message = format_error_text(&error.to_string());
            self.show_toast(message, cx);
        }
        self.ensure_update_download_polling(cx);
        cx.notify();
    }

    pub(crate) fn cancel_update_download(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.update_download.task_id.clone() else {
            return;
        };
        match tooldl::cancel(&id) {
            Ok(()) => {
                self.update_download.task_id = None;
                self.update_download.task = None;
                self.update_download.polling = false;
                self.update_download.poll_gen = self.update_download.poll_gen.wrapping_add(1);
            }
            Err(error) => {
                let message = format_error_text(&error.to_string());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn open_update_download_folder(&mut self, cx: &mut Context<Self>) {
        let Some(task) = self.update_download.task.as_ref() else {
            return;
        };
        let dir = Path::new(&task.dest)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(&task.save_dir));
        cx.open_with_system(&dir);
    }

    pub(crate) fn adopt_existing_update_task(&mut self, cx: &mut Context<Self>) {
        if self.update_download.task_id.is_some() {
            return;
        }
        let selected = self.update_download.selected_url.clone();
        if selected.is_empty() {
            return;
        }
        if let Some(task) = tooldl::list()
            .into_iter()
            .rev()
            .find(|task| task.url == selected && task.status != ToolDlStatus::Cancelled)
        {
            self.update_download.task_id = Some(task.id.clone());
            self.update_download.task = Some(task);
            self.ensure_update_download_polling(cx);
        }
    }

    pub(crate) fn ensure_update_download_polling(&mut self, cx: &mut Context<Self>) {
        if self.update_download.polling || self.update_download.task_id.is_none() {
            return;
        }
        self.update_download.polling = true;
        let generation = self.update_download.poll_gen.wrapping_add(1);
        self.update_download.poll_gen = generation;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let Ok(task_id) = this.update(cx, |this, _| {
                    if this.update_download.poll_gen != generation {
                        return None;
                    }
                    this.update_download.task_id.clone()
                }) else {
                    break;
                };
                let Some(task_id) = task_id else {
                    break;
                };
                let snapshot = tooldl::list().into_iter().find(|task| task.id == task_id);
                let mut keep = true;
                let _ = this.update(cx, |this, cx| {
                    if this.update_download.poll_gen != generation {
                        keep = false;
                        return;
                    }
                    match snapshot {
                        Some(snapshot) => {
                            let status = snapshot.status;
                            this.update_download.task = Some(snapshot.clone());
                            if status == ToolDlStatus::Cancelled {
                                this.update_download.task_id = None;
                                this.update_download.task = None;
                                this.update_download.polling = false;
                                keep = false;
                            } else if matches!(status, ToolDlStatus::Done | ToolDlStatus::Error) {
                                let title = if status == ToolDlStatus::Done {
                                    t!("common.notify.downloadDone").to_string()
                                } else {
                                    t!("common.notify.downloadFailed").to_string()
                                };
                                let detail = snapshot
                                    .error
                                    .as_deref()
                                    .map(format_error_text)
                                    .unwrap_or_default();
                                let body = if detail.is_empty() {
                                    snapshot.file_name.clone()
                                } else {
                                    format!("{}\n{}", snapshot.file_name, detail)
                                };
                                this.show_toast(format!("{title}: {body}"), cx);
                                this.notify_if_unfocused(title, body, cx);
                                this.update_download.polling = false;
                                keep = false;
                            }
                        }
                        None => {
                            this.update_download.task_id = None;
                            this.update_download.task = None;
                            this.update_download.polling = false;
                            keep = false;
                        }
                    }
                    cx.notify();
                });
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }
}
