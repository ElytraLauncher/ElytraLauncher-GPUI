use super::*;
use crate::app::install::version::InstallProgress;
use crate::app::model::jdk::auto_scan;
use crate::app::settings::download;

impl Shell {
    /// 下载 Mojang managed runtime，完成后扫描注册。
    pub(crate) fn start_jdk_install(&mut self, major: u32, cx: &mut Context<Self>) {
        use std::sync::atomic::Ordering;
        let title = t!("tasks.install.javaTitle", major = major.to_string()).to_string();
        if self
            .install
            .tasks
            .iter()
            .any(|task| task.title == title && !task.done.load(Ordering::Relaxed))
        {
            return;
        }
        let progress = Arc::new(std::sync::Mutex::new(InstallProgress::default()));
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let error = Arc::new(std::sync::Mutex::new(None));
        let home: Arc<std::sync::Mutex<Option<std::path::PathBuf>>> =
            Arc::new(std::sync::Mutex::new(None));
        self.install.tasks.push(InstallTaskState {
            title: title.clone(),
            progress: progress.clone(),
            cancel: cancel.clone(),
            done: done.clone(),
            error: error.clone(),
        });
        self.push_sys_log(t!("logs.jdkDownloadStart", major = major.to_string()).to_string());
        cx.notify();

        let game_dir = self.game_dir.clone();
        let config = download::downloader_config_for(&game_dir);
        let done_thread = done.clone();
        let home_thread = home.clone();
        let error_slot = error.clone();
        std::thread::spawn(move || {
            let report = |done_count: u64, total: u64| {
                if let Ok(mut slot) = progress.lock() {
                    *slot = InstallProgress {
                        done: done_count,
                        total,
                        current: String::new(),
                    };
                }
            };
            let hook = elytra_domain::jdk::download::InstallProgress {
                cancel: Some(&cancel),
                on_attempt: None,
                on_total: None,
                on_bytes: Some(&report),
                on_file_done: None,
            };
            let result = elytra_domain::util::block_on(elytra_domain::jdk::download::auto_install(
                major, &config, &hook,
            ))
            .map(|info| std::path::PathBuf::from(info.path))
            .map_err(|error| error.to_string());
            match result {
                Ok(path) => {
                    if let Ok(mut slot) = home_thread.lock() {
                        *slot = Some(path);
                    }
                }
                Err(message) => {
                    if let Ok(mut slot) = error_slot.lock() {
                        *slot = Some(message);
                    }
                }
            }
            done_thread.store(true, Ordering::Relaxed);
        });

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let finished = done.load(Ordering::Relaxed);
                let keep_going = this
                    .update(cx, |this, cx| {
                        cx.notify();
                        if finished {
                            let downloaded = home.lock().ok().and_then(|value| value.clone());
                            if let Some(path) = downloaded {
                                this.jdk_list = auto_scan(Some(&this.game_dir.join("runtime")));
                                this.sync_jdk_cache();
                                if let Some(info) = this
                                    .jdk_list
                                    .iter()
                                    .find(|jdk| jdk.path == path.display().to_string())
                                    .cloned()
                                {
                                    this.select_jdk(info);
                                    this.jdk_notice = Some(
                                        t!(
                                            "settings.jdk.installedSelected",
                                            major = major.to_string()
                                        )
                                        .to_string(),
                                    );
                                }
                                this.push_sys_log(
                                    t!("logs.jdkDownloadDone", major = major.to_string())
                                        .to_string(),
                                );
                            }
                            false
                        } else {
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn cancel_install(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(task) = self.install.tasks.get(index) {
            task.cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        cx.notify();
    }
}

/// 修复任务不需要向宿主派发事件，进度由监视线程写入任务中心。
struct RepairSink;

impl elytra_domain::task::EventSink for RepairSink {
    fn send(&self, _event: &'static str, _payload: serde_json::Value) {}
}

impl Shell {
    /// 扫描缺失文件并提交修复任务（durable 目录由领域层按当前 minecraft_dir 解析）。
    pub(crate) fn repair_version(&mut self, version_id: &str, cx: &mut Context<Self>) {
        use std::sync::atomic::{AtomicBool, Ordering};

        if self.install.tasks.iter().any(|task| {
            task.title == t!("launch.version.repairTaskName", version = version_id)
                && !task.done.load(Ordering::Relaxed)
        }) {
            return;
        }
        let title = t!("launch.version.repairTaskName", version = version_id).to_string();
        let progress = Arc::new(std::sync::Mutex::new(InstallProgress::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let done = Arc::new(AtomicBool::new(false));
        let error = Arc::new(std::sync::Mutex::new(None));
        self.install.tasks.push(InstallTaskState {
            title: title.clone(),
            progress: progress.clone(),
            cancel: cancel.clone(),
            done: done.clone(),
            error: error.clone(),
        });
        download::sync(&self.game_dir);
        self.push_sys_log(t!("logs.versionRepairStart", version = version_id).to_string());
        cx.notify();

        let version = version_id.to_string();
        let progress_thread = progress.clone();
        let cancel_thread = cancel.clone();
        let done_thread = done.clone();
        let error_thread = error.clone();
        let monitor_done = Arc::new(AtomicBool::new(false));
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            let result = match runtime {
                Ok(runtime) => runtime.block_on(async {
                    let report = elytra_domain::task::repair::scan_missing(&version)
                        .await
                        .map_err(|error| error.to_string())?;
                    let total = if report.client_jar { 1 } else { 0 }
                        + report.libraries
                        + report.assets
                        + report.natives;
                    if total == 0 {
                        if let Ok(mut slot) = progress_thread.lock() {
                            slot.total = 0;
                        }
                        return Ok(());
                    }
                    let steps = elytra_domain::task::repair::repair_step_specs(&report);
                    let text = elytra_domain::task::TaskText::new(
                        "task.backend.name.repair",
                        &[("version", version.clone())],
                    );
                    let (task_id, _manager_cancel, task_progress) =
                        elytra_domain::task::global().create(&title, &text, &steps);
                    let task_progress_monitor = task_progress.clone();
                    let progress_monitor = progress_thread.clone();
                    let monitor_done_clone = monitor_done.clone();
                    std::thread::spawn(move || {
                        while !monitor_done_clone.load(Ordering::Relaxed) {
                            let snapshot = task_progress_monitor.lock().clone();
                            if let Ok(mut progress) = progress_monitor.lock() {
                                progress.done = u64::from(snapshot.completed_files);
                                progress.total = u64::from(snapshot.total_files);
                                progress.current = snapshot.current_phase.clone();
                            }
                            std::thread::sleep(std::time::Duration::from_millis(120));
                        }
                    });
                    let sink = Arc::new(RepairSink);
                    elytra_domain::task::repair::run_repair_task(
                        sink,
                        &cancel_thread,
                        &task_progress,
                        &version,
                        report,
                    )
                    .await;
                    monitor_done.store(true, Ordering::Relaxed);
                    let snapshot = Some(task_progress.lock().clone());
                    elytra_domain::task::global().remove(&task_id);
                    match snapshot {
                        Some(snapshot)
                            if matches!(
                                snapshot.status,
                                elytra_domain::task::TaskStatus::Error
                            ) =>
                        {
                            Err(snapshot
                                .error
                                .unwrap_or_else(|| t!("errors.unknown").to_string()))
                        }
                        _ => Ok(()),
                    }
                }),
                Err(error) => Err(error.to_string()),
            };
            if let Ok(mut slot) = progress_thread.lock() {
                slot.current = t!("tasks.status.done").to_string();
            }
            match result {
                Ok(()) => {
                    if let Ok(mut slot) = progress_thread.lock()
                        && slot.total == 0
                    {
                        slot.current = t!("launch.version.repairComplete").to_string();
                    }
                }
                Err(message) => {
                    if let Ok(mut slot) = error_thread.lock() {
                        *slot = Some(message);
                    }
                }
            }
            done_thread.store(true, Ordering::Relaxed);
        });

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let finished = done.load(Ordering::Relaxed);
                let keep_going = this
                    .update(cx, |this, cx| {
                        cx.notify();
                        if finished {
                            this.push_sys_log(t!("logs.versionRepairDone").to_string());
                            false
                        } else {
                            true
                        }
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
