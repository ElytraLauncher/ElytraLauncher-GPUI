//! 领域 TaskManager 事件 → GPUI 任务中心状态。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use elytra_domain::events::{TASK_PROGRESS, TASK_WAITING_USER};
use elytra_domain::task::EventSink;
use gpui_kit::*;
use rust_i18n::t;
use serde_json::Value;

use crate::app::install::version::{InstallProgress, InstallStep};
use crate::app::model::versions::scan_versions;
use crate::app::{InstallTaskState, Shell, TaskTarget, WaitingTask};
use crate::ui::format::format_error_text;

/// 单个领域任务的 UI 共享状态；任务线程和任务卡片共用。
#[derive(Clone)]
pub(crate) struct DomainTaskUi {
    pub title: String,
    pub progress: Arc<Mutex<InstallProgress>>,
    pub cancel: Arc<AtomicBool>,
    pub paused: Arc<AtomicBool>,
    pub done: Arc<AtomicBool>,
    pub error: Arc<Mutex<Option<String>>>,
    pub waiting: Arc<Mutex<Option<WaitingTask>>>,
}

impl DomainTaskUi {
    pub(crate) fn new(total: u64, title: String) -> Self {
        Self {
            title,
            progress: Arc::new(Mutex::new(InstallProgress {
                done: 0,
                total,
                current: String::new(),
                ..Default::default()
            })),
            cancel: Arc::new(AtomicBool::new(false)),
            paused: Arc::new(AtomicBool::new(false)),
            done: Arc::new(AtomicBool::new(false)),
            error: Arc::new(Mutex::new(None)),
            waiting: Arc::new(Mutex::new(None)),
        }
    }
}

struct DomainSink {
    ui: DomainTaskUi,
}

impl EventSink for DomainSink {
    fn send(&self, event: &'static str, payload: Value) {
        if event == TASK_PROGRESS {
            let status = payload
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if let Ok(mut progress) = self.ui.progress.lock() {
                if let Some(done) = payload.get("completed_files").and_then(Value::as_u64) {
                    progress.done = done;
                }
                if let Some(total) = payload.get("total_files").and_then(Value::as_u64) {
                    progress.total = total;
                }
                if let Some(current) = payload.get("current_phase").and_then(Value::as_str)
                    && !current.is_empty()
                {
                    progress.current = current.to_string();
                }
                if let Some(percent) = payload.get("progress").and_then(Value::as_f64) {
                    progress.percent = percent as f32;
                }
                if let Some(speed) = payload.get("speed_bps").and_then(Value::as_f64) {
                    progress.speed_bps = speed.max(0.0) as u64;
                }
                progress.eta_seconds = payload.get("eta_seconds").and_then(Value::as_u64);
                if let Some(bytes) = payload.get("completed_bytes").and_then(Value::as_u64) {
                    progress.bytes_done = bytes;
                }
                if let Some(bytes) = payload.get("total_bytes").and_then(Value::as_u64) {
                    progress.bytes_total = bytes;
                }
                if let Some(steps) = payload.get("steps").and_then(Value::as_array) {
                    progress.steps = steps
                        .iter()
                        .map(|step| InstallStep {
                            name: step
                                .get("name")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                            kind: step.get("kind").and_then(Value::as_str).map(str::to_string),
                            status: step
                                .get("status")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                            progress: step.get("progress").and_then(Value::as_f64).unwrap_or(0.0)
                                as f32,
                        })
                        .collect();
                }
                if status == "done" {
                    progress.done = progress.total;
                    progress.percent = 100.0;
                }
            }
            match status {
                "done" => {
                    if !self.ui.paused.load(Ordering::Relaxed) {
                        self.ui.done.store(true, Ordering::Relaxed);
                    }
                    if let Ok(mut waiting) = self.ui.waiting.lock() {
                        *waiting = None;
                    }
                }
                "error" => {
                    if !self.ui.paused.load(Ordering::Relaxed) {
                        if let Ok(mut slot) = self.ui.error.lock() {
                            *slot = payload
                                .get("error")
                                .and_then(Value::as_str)
                                .map(str::to_string);
                        }
                        self.ui.done.store(true, Ordering::Relaxed);
                    }
                    if let Ok(mut waiting) = self.ui.waiting.lock() {
                        *waiting = None;
                    }
                }
                "cancelled" => {
                    if !self.ui.paused.load(Ordering::Relaxed) {
                        self.ui.cancel.store(true, Ordering::Relaxed);
                    }
                    if let Ok(mut waiting) = self.ui.waiting.lock() {
                        *waiting = None;
                    }
                }
                _ => {}
            }
        } else if event == TASK_WAITING_USER {
            if self.ui.paused.load(Ordering::Relaxed) {
                return;
            }
            let file_name = payload
                .get("file_name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let error = payload
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            if let Ok(mut waiting) = self.ui.waiting.lock() {
                *waiting = Some(WaitingTask { file_name, error });
            }
        }
    }
}

pub(crate) fn sink(ui: &DomainTaskUi) -> Arc<dyn EventSink> {
    Arc::new(DomainSink { ui: ui.clone() })
}

impl Shell {
    /// 把领域任务加入任务中心；id 用于取消和等待决策。
    pub(crate) fn register_domain_task(
        &mut self,
        id: String,
        title: String,
        ui: &DomainTaskUi,
        target: Option<TaskTarget>,
        cx: &mut Context<Self>,
    ) {
        self.install.tasks.push(InstallTaskState {
            title,
            progress: ui.progress.clone(),
            cancel: ui.cancel.clone(),
            done: ui.done.clone(),
            error: ui.error.clone(),
            paused: ui.paused.clone(),
            error_notified: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            pausable: true,
            task_id: Some(id),
            waiting: ui.waiting.clone(),
            target,
        });
        cx.notify();
    }

    /// 领域任务没有回调线程；用轮询通知 UI，等待用户决策时也持续刷新。
    pub(crate) fn monitor_domain_task(&mut self, ui: DomainTaskUi, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let error = ui.error.lock().ok().and_then(|error| error.clone());
                let done = ui.done.load(Ordering::Relaxed);
                let paused = ui.paused.load(Ordering::Relaxed);
                let cancel = ui.cancel.load(Ordering::Relaxed);
                let finished = done || cancel || paused || error.is_some();
                let title = ui.title.clone();
                let keep_going = this
                    .update(cx, |this, cx| {
                        if finished && done && !paused && !cancel && error.is_none() {
                            this.show_toast(t!("tasks.finished", name = title).to_string(), cx);
                            this.notify_if_unfocused(
                                t!("common.notify.taskDone").to_string(),
                                title.clone(),
                                cx,
                            );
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

    /// 完整版本下载：完成后刷新实例列表并选中新目录；失败写入下载页错误，暂停/取消收口。
    pub(crate) fn monitor_download_task(
        &mut self,
        ui: DomainTaskUi,
        target: String,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let error = ui.error.lock().ok().and_then(|error| error.clone());
                let done = ui.done.load(Ordering::Relaxed);
                let paused = ui.paused.load(Ordering::Relaxed);
                let cancel = ui.cancel.load(Ordering::Relaxed);
                let finished = done || paused || cancel || error.is_some();
                let title = ui.title.clone();
                let target = target.clone();
                let keep_going = this
                    .update(cx, |this, cx| {
                        if finished {
                            this.install.vd_install_busy = false;
                            if done && !paused && !cancel && error.is_none() {
                                this.versions = scan_versions(&this.game_dir);
                                this.selected = this
                                    .versions
                                    .iter()
                                    .position(|version| version.id == target);
                                this.ensure_launch_tab_for_selection();
                                this.refresh_launch_items();
                                this.install.vd_error = None;
                                this.show_toast(t!("tasks.finished", name = title).to_string(), cx);
                                this.notify_if_unfocused(
                                    t!("common.notify.downloadDone").to_string(),
                                    title.clone(),
                                    cx,
                                );
                            } else if let Some(error) = error.as_deref() {
                                this.install.vd_error = Some(format_error_text(error));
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
