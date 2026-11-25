use super::*;

impl Shell {
    /// 提交版本下载任务（后台线程 + 进度轮询）。
    pub(crate) fn start_install(&mut self, cx: &mut Context<Self>) {
        let version = self
            .install
            .version_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if version.is_empty() {
            return;
        }
        use std::sync::atomic::Ordering;
        if self
            .install
            .tasks
            .iter()
            .any(|task| task.version == version && !task.done.load(Ordering::Relaxed))
        {
            return;
        }
        let progress = Arc::new(std::sync::Mutex::new(
            crate::core::install::version_install::InstallProgress::default(),
        ));
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let error = Arc::new(std::sync::Mutex::new(None));
        self.install.tasks.push(InstallTaskState {
            title: t!("tasks.install.versionTitle", version = version.clone()).to_string(),
            version: version.clone(),
            progress: progress.clone(),
            cancel: cancel.clone(),
            done: done.clone(),
            error: error.clone(),
        });
        self.push_sys_log(t!("logs.versionDownloadStart", version = version.clone()).to_string());
        cx.notify();

        let game_dir = self.game_dir.clone();
        let done_thread = done.clone();
        std::thread::spawn(move || {
            let mut report = |next: crate::core::install::version_install::InstallProgress| {
                if let Ok(mut slot) = progress.lock() {
                    *slot = next;
                }
            };
            let result = crate::core::install::version_install::install_version(
                &version,
                &game_dir,
                &mut report,
                &cancel,
            );
            if let Ok(mut slot) = error.lock() {
                *slot = result.err();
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
                            this.versions =
                                crate::core::game::versions::scan_versions(&this.game_dir);
                            this.push_sys_log(t!("logs.versionDownloadDone").to_string());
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
        let progress = Arc::new(std::sync::Mutex::new(
            crate::core::install::version_install::InstallProgress::default(),
        ));
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let error = Arc::new(std::sync::Mutex::new(None));
        let home: Arc<std::sync::Mutex<Option<std::path::PathBuf>>> =
            Arc::new(std::sync::Mutex::new(None));
        self.install.tasks.push(InstallTaskState {
            title: title.clone(),
            version: format!("java-{major}"),
            progress: progress.clone(),
            cancel: cancel.clone(),
            done: done.clone(),
            error: error.clone(),
        });
        self.push_sys_log(t!("logs.jdkDownloadStart", major = major.to_string()).to_string());
        cx.notify();

        let game_dir = self.game_dir.clone();
        let done_thread = done.clone();
        let home_thread = home.clone();
        let error_slot = error.clone();
        std::thread::spawn(move || {
            let mut report = |done_count: u64, total: u64, current: &str| {
                if let Ok(mut slot) = progress.lock() {
                    *slot = crate::core::install::version_install::InstallProgress {
                        done: done_count,
                        total,
                        current: current.to_string(),
                    };
                }
            };
            let result =
                crate::core::jdk::download::install_runtime(major, &game_dir, &mut report, &cancel);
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
                            if downloaded.is_some() {
                                this.jdk_list = crate::core::jdk::auto_scan(Some(
                                    &this.game_dir.join("runtime"),
                                ));
                                this.sync_jdk_cache();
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
