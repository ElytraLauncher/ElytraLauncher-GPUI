use super::*;
use crate::app::TaskTarget;
use crate::app::install::task_bridge::{DomainTaskUi, sink};
use crate::app::launch::{LaunchAlert, LaunchAlertAction, LaunchAlertActionSpec};
use crate::app::settings::download;
use crate::app::settings::jdk::auto_scan;
use crate::ui::format::{format_error_chain, format_error_text};
use elytra_domain::task::files;
use elytra_domain::task::store::{self, JobSpec};
use elytra_domain::task::{WaitingDecision, global, spawn_install_jdk};
use std::sync::atomic::Ordering;

impl Shell {
    /// 下载 Mojang managed runtime，完成后扫描注册。
    pub(crate) fn start_jdk_install(&mut self, major: u32, cx: &mut Context<Self>) {
        let title = t!("tasks.install.javaTitle", major = major.to_string()).to_string();
        if self
            .install
            .tasks
            .iter()
            .any(|task| task.title == title && !task.done.load(Ordering::Relaxed))
        {
            return;
        }
        let ui = DomainTaskUi::new(0, title.clone());
        match spawn_install_jdk(sink(&ui), major) {
            Ok(id) => {
                self.register_domain_task(id, title, &ui, None, cx);
                self.monitor_jdk_task(ui, major, cx);
                self.show_toast(
                    t!("settings.jdk.submitted", major = major.to_string()).to_string(),
                    cx,
                );
            }
            Err(error) => {
                self.show_toast(format_error_text(&error.to_string()), cx);
            }
        }
    }

    fn monitor_jdk_task(&mut self, ui: DomainTaskUi, major: u32, cx: &mut Context<Self>) {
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
                let keep_going = this
                    .update(cx, |this, cx| {
                        if finished && done && !paused && !cancel && error.is_none() {
                            this.jdk.list = auto_scan(Some(&this.game_dir.join("runtime")));
                            this.sync_jdk_cache();
                            let installed = this
                                .jdk
                                .list
                                .iter()
                                .find(|jdk| {
                                    jdk.version == major.to_string()
                                        || jdk.version.starts_with(&format!("{major}."))
                                })
                                .cloned();
                            if let Some(info) = installed {
                                this.select_jdk(info);
                                let message =
                                    t!("settings.jdk.installedSelected", major = major.to_string())
                                        .to_string();
                                this.jdk.notice = Some(message.clone());
                                this.show_toast(message.clone(), cx);
                                this.notify_if_unfocused(
                                    t!("common.notify.taskDone").to_string(),
                                    message,
                                    cx,
                                );
                            } else {
                                let message = t!("logs.jdkDownloadDone", major = major.to_string())
                                    .to_string();
                                this.show_toast(message.clone(), cx);
                                this.notify_if_unfocused(
                                    t!("common.notify.taskDone").to_string(),
                                    message,
                                    cx,
                                );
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

    pub(crate) fn watch_task_failures(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(400))
                    .await;
                let alive = this
                    .update(cx, |this, cx| {
                        let mut failures = Vec::new();
                        let mut cleanups = Vec::new();
                        for task in &this.install.tasks {
                            if task.error_notified.load(Ordering::Relaxed)
                                || task.paused.load(Ordering::Relaxed)
                            {
                                continue;
                            }
                            if let Some(error) =
                                task.error.lock().ok().and_then(|error| error.clone())
                            {
                                task.error_notified.store(true, Ordering::Relaxed);
                                failures.push((task.title.clone(), error));
                                cleanups.push((task.target.clone(), task.task_id.clone()));
                            }
                        }
                        // 失败收口：领域任务通常自删新建目录；这里兜底宿主侧提前失败/清理路径未登记。
                        for (target, task_id) in cleanups {
                            if let Some(target) = target {
                                target.spawn_cleanup_created(task_id);
                            }
                        }
                        for (name, error) in failures {
                            let summary = format_error_text(&error);
                            this.show_toast(summary.clone(), cx);
                            this.notify_if_unfocused(
                                t!("common.notify.downloadFailed").to_string(),
                                summary.clone(),
                                cx,
                            );
                            if this.launch.alert.is_none() {
                                this.launch.alert = Some(LaunchAlert {
                                    title: t!("tasks.failureTitle").to_string(),
                                    summary: format!("{name}: {summary}"),
                                    detail: format_error_chain(&error),
                                    copy: format!("{name}\n{error}"),
                                    actions: vec![LaunchAlertActionSpec {
                                        label: t!("tasks.openTaskCenter").to_string(),
                                        primary: true,
                                        action: LaunchAlertAction::OpenTaskCenter,
                                    }],
                                });
                            }
                        }
                        this.install.tasks.retain(|task| {
                            let done = task.done.load(Ordering::Relaxed);
                            let paused = task.paused.load(Ordering::Relaxed);
                            let canceled = task.cancel.load(Ordering::Relaxed);
                            let failed =
                                task.error.lock().ok().is_some_and(|error| error.is_some());
                            !(done && !paused && !canceled && !failed)
                        });
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        })
        .detach();
    }

    fn task_index(&self, task_id: &str) -> Option<usize> {
        self.install
            .tasks
            .iter()
            .position(|task| task.task_id.as_deref() == Some(task_id))
    }

    pub(crate) fn pause_install(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let Some(index) = self.task_index(task_id) else {
            return;
        };
        let Some(task) = self.install.tasks.get(index) else {
            return;
        };
        let Some(task_id) = task.task_id.clone() else {
            return;
        };
        if !task.pausable {
            return;
        }
        let title = task.title.clone();
        task.paused
            .store(true, std::sync::atomic::Ordering::Relaxed);
        if global().pause(&task_id) {
            self.show_toast(t!("tasks.paused", name = title).to_string(), cx);
        } else {
            task.paused
                .store(false, std::sync::atomic::Ordering::Relaxed);
            self.show_toast(t!("tasks.pauseFailed").to_string(), cx);
        }
        cx.notify();
    }

    pub(crate) fn resume_install(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let Some(index) = self.task_index(task_id) else {
            return;
        };
        let Some(task) = self.install.tasks.get(index) else {
            return;
        };
        let title = task.title.clone();
        let Some(task_id) = task.task_id.clone() else {
            return;
        };
        let Some((name, spec)) = store::load_spec(&task_id) else {
            self.show_toast(t!("tasks.resumeFailedSnapshot").to_string(), cx);
            return;
        };
        match spec {
            JobSpec::Download(task) => {
                store::remove_snapshot(&task_id);
                self.install.tasks.remove(index);
                self.start_download_task(task, name, cx);
            }
            JobSpec::InstallJdk { major } => {
                store::remove_snapshot(&task_id);
                self.install.tasks.remove(index);
                self.start_jdk_install(major, cx);
            }
            JobSpec::Files(task) => {
                store::remove_snapshot(&task_id);
                files::cleanup_file_parts(&task);
                self.install.tasks.remove(index);
                self.start_community_file_task(task.version_dir_name, task.files, name, cx);
            }
            JobSpec::ModpackInstall(spec) => {
                store::remove_snapshot(&task_id);
                self.install.tasks.remove(index);
                self.start_modpack_install(spec.request, name, None, cx);
            }
            JobSpec::Repair { version_dir_name } => {
                store::remove_snapshot(&task_id);
                self.install.tasks.remove(index);
                self.repair_version(&version_dir_name, cx);
            }
            JobSpec::ExportModpack {
                version_name,
                save_path,
                format,
            } => {
                store::remove_snapshot(&task_id);
                self.install.tasks.remove(index);
                self.start_modpack_export_task(version_name, save_path, format, name, cx);
            }
        }
        self.show_toast(t!("tasks.resumed", name = title).to_string(), cx);
    }

    pub(crate) fn dismiss_task(&mut self, task_id: &str, cx: &mut Context<Self>) {
        if let Some(index) = self.task_index(task_id) {
            self.install.tasks.remove(index);
            cx.notify();
        }
    }

    pub(crate) fn dismiss_paused_install(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let Some(index) = self.task_index(task_id) else {
            return;
        };
        let task = self.install.tasks.remove(index);
        if let Some(task_id) = task.task_id.as_deref() {
            store::remove_snapshot(task_id);
        }
        // 放弃暂停任务：清掉本次任务新建的半成品版本目录（已有实例保留）。
        if let Some(target) = task.target.clone() {
            target.spawn_cleanup_created(None);
        }
        self.show_toast(t!("tasks.dismissed", name = task.title).to_string(), cx);
        cx.notify();
    }

    pub(crate) fn cancel_install(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let Some(index) = self.task_index(task_id) else {
            return;
        };
        let task = self.install.tasks.remove(index);
        task.cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
        let task_id = task.task_id.clone();
        let paused = task.paused.load(std::sync::atomic::Ordering::Relaxed);
        let cancelled = if paused {
            if let Some(task_id) = task_id.as_deref() {
                store::remove_snapshot(task_id);
            }
            true
        } else if let Some(task_id) = task_id.as_deref() {
            // 返回 false 说明任务已自行收口（可能刚好完成），此时不能删产物。
            global().cancel(task_id)
        } else {
            true
        };
        if cancelled && let Some(target) = task.target.clone() {
            target.spawn_cleanup_created(task_id);
        }
        self.show_toast(t!("tasks.cancelled", name = task.title).to_string(), cx);
        cx.notify();
    }

    pub(crate) fn decide_waiting_task(
        &mut self,
        task_id: &str,
        action: &'static str,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self.task_index(task_id) else {
            return;
        };
        let Some(task) = self.install.tasks.get(index) else {
            return;
        };
        let Some(task_id) = task.task_id.clone() else {
            return;
        };
        let waiting = task.waiting.clone();
        let decision = match action {
            "retry" => WaitingDecision::Retry,
            "skip" => WaitingDecision::Skip,
            "cancel" => WaitingDecision::Cancel,
            _ => return,
        };
        let _ = global().decide(&task_id, decision);
        if action == "cancel" {
            if let Ok(mut waiting) = waiting.lock() {
                *waiting = None;
            }
            self.cancel_install(&task_id, cx);
            return;
        }
        if let Ok(mut waiting) = waiting.lock() {
            *waiting = None;
        }
        cx.notify();
    }

    pub(crate) fn load_interrupted_tasks(&mut self, cx: &mut Context<Self>) {
        if self.interrupted_loading {
            return;
        }
        self.interrupted_loading = true;
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let jobs = elytra_domain::util::block_on(store::list_interrupted_async());
            let _ = tx.send(jobs);
        });
        cx.spawn(async move |this, cx| {
            let jobs = rx.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                this.interrupted_loading = false;
                this.interrupted_tasks = jobs;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn resume_interrupted_tasks(&mut self, cx: &mut Context<Self>) {
        let jobs = std::mem::take(&mut self.interrupted_tasks);
        let mut restored = 0usize;
        for job in jobs {
            let Some((name, spec)) = store::load_spec(&job.id) else {
                continue;
            };
            match spec {
                JobSpec::Download(task) => {
                    store::remove_snapshot(&job.id);
                    self.start_download_task(task, name, cx);
                    restored += 1;
                }
                JobSpec::Files(task) => {
                    store::remove_snapshot(&job.id);
                    files::cleanup_file_parts(&task);
                    self.start_community_file_task(task.version_dir_name, task.files, name, cx);
                    restored += 1;
                }
                JobSpec::InstallJdk { major } => {
                    store::remove_snapshot(&job.id);
                    self.start_jdk_install(major, cx);
                    restored += 1;
                }
                JobSpec::Repair { version_dir_name } => {
                    store::remove_snapshot(&job.id);
                    self.repair_version(&version_dir_name, cx);
                    restored += 1;
                }
                JobSpec::ExportModpack {
                    version_name,
                    save_path,
                    format,
                } => {
                    store::remove_snapshot(&job.id);
                    self.start_modpack_export_task(version_name, save_path, format, name, cx);
                    restored += 1;
                }
                JobSpec::ModpackInstall(spec) => {
                    store::remove_snapshot(&job.id);
                    self.start_modpack_install(spec.request, name, None, cx);
                    restored += 1;
                }
            }
        }
        if restored > 0 {
            self.show_toast(
                t!("tasks.recovery.restored", count = restored.to_string()).to_string(),
                cx,
            );
        }
        cx.notify();
    }

    pub(crate) fn dismiss_interrupted_tasks(&mut self, cx: &mut Context<Self>) {
        for job in std::mem::take(&mut self.interrupted_tasks) {
            store::remove_snapshot(&job.id);
        }
        cx.notify();
    }
}

/// 修复任务通过 domain TaskManager 注册，扫描缺失后再提交。
impl Shell {
    pub(crate) fn repair_version(&mut self, version_id: &str, cx: &mut Context<Self>) {
        let title = t!("launch.version.repairTaskName", version = version_id).to_string();
        if self
            .install
            .tasks
            .iter()
            .any(|task| task.title == title && !task.done.load(Ordering::Relaxed))
        {
            return;
        }
        let version = version_id.to_string();
        let task_game_dir = self.game_dir.clone();
        download::sync(&self.game_dir);
        self.show_toast(title.clone(), cx);
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result =
                elytra_domain::util::block_on(elytra_domain::task::repair::scan_missing(&version))
                    .map_err(|error| error.to_string());
            let _ = tx.send((version, result));
        });
        cx.spawn(async move |this, cx| {
            let Ok((version, result)) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| match result {
                Ok(report) => {
                    let total = if report.client_jar { 1 } else { 0 }
                        + report.libraries
                        + report.assets
                        + report.natives;
                    if total == 0 {
                        this.show_toast(t!("launch.version.repairComplete").to_string(), cx);
                        cx.notify();
                        return;
                    }
                    let steps = elytra_domain::task::repair::repair_step_specs(&report);
                    let title = t!("launch.version.repairTaskName", version = version).to_string();
                    let text = elytra_domain::task::TaskText::new(
                        "task.backend.name.repair",
                        &[("version", version.clone())],
                    );
                    let spec = JobSpec::Repair {
                        version_dir_name: version.clone(),
                    };
                    let ui = DomainTaskUi::new(steps.len() as u64, title.clone());
                    let version_for_task = version.clone();
                    let result = elytra_domain::task::spawn_task_with_sink(
                        sink(&ui),
                        title.clone(),
                        text,
                        steps,
                        spec,
                        move |sink, cancel, progress| {
                            elytra_domain::util::spawn(async move {
                                elytra_domain::task::repair::run_repair_task(
                                    sink,
                                    &cancel,
                                    &progress,
                                    &version_for_task,
                                    report,
                                )
                                .await;
                            });
                        },
                    );
                    match result {
                        Ok(id) => {
                            this.register_domain_task(
                                id,
                                title,
                                &ui,
                                Some(TaskTarget::version(task_game_dir.clone(), version.clone())),
                                cx,
                            );
                            this.monitor_domain_task(ui, cx);
                        }
                        Err(error) => {
                            this.show_toast(format_error_text(&error.to_string()), cx);
                        }
                    }
                    cx.notify();
                }
                Err(error) => {
                    this.show_toast(format_error_text(&error), cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}
