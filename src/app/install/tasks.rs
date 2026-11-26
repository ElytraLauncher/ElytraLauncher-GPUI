use super::*;
use crate::app::install::version::InstallProgress;
use crate::app::model::jdk::auto_scan;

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
        let config = crate::app::settings::download::downloader_config_for(&game_dir);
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
