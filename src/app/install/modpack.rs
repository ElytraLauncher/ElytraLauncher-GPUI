//! 整合包安装：把领域层 `task::modpack::run_install` 桥接到 GPUI 任务中心。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use elytra_domain::game::modpack::ModpackRequest;
use elytra_domain::task::modpack::{initial_step_specs, run_install};
use elytra_domain::task::{EventSink, TaskProgress, TaskStatus, TaskText, global};
use elytra_domain::util::sanitize_fs_name;
use gpui_kit::*;
use parking_lot::Mutex as TaskMutex;
use rust_i18n::t;

use crate::app::install::version::InstallProgress;
use crate::app::model::versions::scan_versions;
use crate::app::settings::download;
use crate::app::{InstallTaskState, Shell};

struct ModpackSink {
    task: Arc<TaskMutex<TaskProgress>>,
    ui: Arc<Mutex<InstallProgress>>,
    done: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
}

impl EventSink for ModpackSink {
    fn send(&self, _event: &'static str, _payload: serde_json::Value) {
        let progress = self.task.lock();
        if let Ok(mut ui) = self.ui.lock() {
            ui.done = u64::from(progress.completed_files);
            ui.total = u64::from(progress.total_files);
            ui.current = if progress.current_phase.is_empty() {
                progress.name.clone()
            } else {
                progress.current_phase.clone()
            };
        }
        match progress.status {
            TaskStatus::Done => self.done.store(true, Ordering::Relaxed),
            TaskStatus::Error => {
                if let Ok(mut slot) = self.error.lock() {
                    *slot = progress.error.clone();
                }
                self.done.store(true, Ordering::Relaxed);
            }
            _ => {}
        }
    }
}

impl Shell {
    pub(crate) fn start_modpack_install(
        &mut self,
        request: ModpackRequest,
        title: String,
        cx: &mut Context<Self>,
    ) {
        let specs = initial_step_specs(&request);
        let total_files = specs.len() as u32;
        let (_task_id, cancel, task_progress) =
            global().create(&title, &TaskText::default(), &specs);
        let ui_progress = Arc::new(Mutex::new(InstallProgress {
            done: 0,
            total: u64::from(total_files),
            current: String::new(),
        }));
        let done = Arc::new(AtomicBool::new(false));
        let error = Arc::new(Mutex::new(None));
        let request_name = request.name.clone();
        self.install.tasks.push(InstallTaskState {
            title: title.clone(),
            progress: ui_progress.clone(),
            cancel: cancel.clone(),
            done: done.clone(),
            error: error.clone(),
        });
        download::sync(&self.game_dir);
        cx.notify();

        let sink = Arc::new(ModpackSink {
            task: task_progress.clone(),
            ui: ui_progress,
            done: done.clone(),
            error: error.clone(),
        });
        let cancel_thread = cancel.clone();
        let done_thread = done.clone();
        let error_thread = error.clone();
        std::thread::spawn(move || {
            let result = elytra_domain::util::block_on(async {
                run_install(sink, &cancel_thread, &task_progress, &request).await
            });
            if cancel_thread.load(Ordering::Relaxed) {
                return;
            }
            if !result
                && let Ok(mut slot) = error_thread.lock()
                && slot.is_none()
            {
                *slot = Some(t!("download.detail.modpackFailed").to_string());
            }
            done_thread.store(true, Ordering::Relaxed);
        });

        let monitor_done = done.clone();
        let monitor_cancel = cancel.clone();
        let monitor_error = error.clone();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let finished = monitor_done.load(Ordering::Relaxed)
                    || monitor_cancel.load(Ordering::Relaxed)
                    || monitor_error
                        .lock()
                        .ok()
                        .is_some_and(|error| error.is_some());
                let keep_going = this
                    .update(cx, |this, cx| {
                        if finished
                            && monitor_error
                                .lock()
                                .ok()
                                .is_some_and(|error| error.is_none())
                        {
                            let prefix = sanitize_fs_name(&request_name, "modpack");
                            this.versions = scan_versions(&this.game_dir);
                            if let Some(index) = this.versions.iter().position(|version| {
                                version.id == prefix
                                    || version.id.starts_with(&format!("{prefix}-"))
                            }) {
                                this.selected = Some(index);
                            }
                        }
                        cx.notify();
                        !finished
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }
}
