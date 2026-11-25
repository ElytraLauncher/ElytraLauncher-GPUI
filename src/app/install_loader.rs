use super::*;

impl Shell {
    /// 打开 ModLoader 安装弹窗并拉取版本列表。
    pub(crate) fn open_loader_dialog(&mut self, cx: &mut Context<Self>) {
        self.install.loader_open = true;
        self.install.loader_error = None;
        self.install.loader_busy = false;
        self.refresh_loader_versions(cx);
    }

    /// 按输入版本与 loader 类型拉取可用版本。
    pub(crate) fn refresh_loader_versions(&mut self, cx: &mut Context<Self>) {
        let mc = self
            .install
            .loader_mc_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if mc.is_empty() {
            self.install.loader_versions.clear();
            self.install.loader_version_index = None;
            return;
        }
        let kind = if self.install.loader_kind == 1 {
            "quilt"
        } else {
            "fabric"
        };
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| error.to_string())
                .and_then(|runtime| {
                    runtime.block_on(async {
                        if kind == "quilt" {
                            crate::core::loader::version_query::quilt_versions(&mc).await
                        } else {
                            crate::core::loader::version_query::fabric_versions(&mc).await
                        }
                    })
                });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.loader.meta").to_string()));
            this.update(cx, |this, cx| {
                match result {
                    Ok(list) => {
                        this.install.loader_versions = list;
                        this.install.loader_version_index =
                            (!this.install.loader_versions.is_empty()).then_some(0);
                        this.install.loader_error = None;
                    }
                    Err(error) => {
                        this.install.loader_versions.clear();
                        this.install.loader_version_index = None;
                        this.install.loader_error = Some(error);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 安装所选 loader 版本（Fabric/Quilt）。
    pub(crate) fn install_loader_version(&mut self, cx: &mut Context<Self>) {
        use std::sync::atomic::Ordering;
        if self.install.loader_busy {
            return;
        }
        let mc = self
            .install
            .loader_mc_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let Some(index) = self.install.loader_version_index else {
            self.install.loader_error = Some(t!("settings.loader.noVersions").to_string());
            cx.notify();
            return;
        };
        let Some(loader) = self.install.loader_versions.get(index).cloned() else {
            return;
        };
        if mc.is_empty() {
            self.install.loader_error = Some(t!("settings.loader.mcPlaceholder").to_string());
            cx.notify();
            return;
        }
        let kind = if self.install.loader_kind == 1 {
            "quilt"
        } else {
            "fabric"
        };
        let kind_label = if kind == "quilt" { "Quilt" } else { "Fabric" };
        let title = format!("{kind_label} {loader}");
        let progress = Arc::new(std::sync::Mutex::new(
            crate::core::install::version_install::InstallProgress::default(),
        ));
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let error = Arc::new(std::sync::Mutex::new(None));
        self.install.tasks.push(InstallTaskState {
            title: title.clone(),
            version: format!("{mc}-{kind}-{loader}"),
            progress: progress.clone(),
            cancel: cancel.clone(),
            done: done.clone(),
            error: error.clone(),
        });
        self.install.loader_busy = true;
        self.install.loader_error = None;
        self.push_sys_log(t!("settings.loader.installing", loader = title.clone()).to_string());
        cx.notify();

        let game_dir = self.game_dir.clone();
        let done_thread = done.clone();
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
            let kind_enum = match kind {
                "quilt" => crate::core::install::task_model::LoaderKind::Quilt,
                "forge" => crate::core::install::task_model::LoaderKind::Forge,
                "neoforge" => crate::core::install::task_model::LoaderKind::NeoForge,
                _ => crate::core::install::task_model::LoaderKind::Fabric,
            };
            let dir_name = format!("{mc}-{kind}-{loader}");
            let version_dir = game_dir.join("versions").join(&dir_name);
            let config = crate::core::config::persist_download::downloader_config();
            let pc = crate::core::download::progress::ProgressCounters::default();
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            let result = match runtime {
                Ok(runtime) => runtime.block_on(crate::core::loader::dispatch::install_loader(
                    kind_enum,
                    &mc,
                    &loader,
                    crate::core::loader::ctx::VersionTarget {
                        dir_name: &dir_name,
                        vdir: &version_dir,
                    },
                    "",
                    crate::core::loader::ctx::InstallCtx {
                        config: &config,
                        pc: &pc,
                        cancel: &cancel,
                        hook: None,
                    },
                )),
                Err(error) => Err(error.to_string()),
            };
            if let Ok(mut slot) = error_slot.lock() {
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
                            this.install.loader_busy = false;
                            this.versions =
                                crate::core::game::versions::scan_versions(&this.game_dir);
                            this.push_sys_log(
                                t!("settings.loader.installed", loader = title.clone()).to_string(),
                            );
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
