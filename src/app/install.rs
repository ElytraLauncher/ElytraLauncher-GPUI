use super::*;

/// 原版、加载器、JDK 安装与版本详情状态。
pub(crate) struct InstallState {
    pub(crate) tasks: Vec<InstallTaskState>,
    pub(crate) version_input: Entity<InputState>,
    pub(crate) loader_open: bool,
    pub(crate) loader_kind: usize,
    pub(crate) loader_mc_input: Entity<InputState>,
    pub(crate) loader_versions: Vec<String>,
    pub(crate) loader_version_index: Option<usize>,
    pub(crate) loader_busy: bool,
    pub(crate) loader_error: Option<String>,
    pub(crate) vanilla_versions: Vec<crate::core::install::version_install::ManifestEntry>,
    pub(crate) vanilla_loading: bool,
    pub(crate) vanilla_error: Option<String>,
    pub(crate) vd_selected: Option<String>,
    pub(crate) vd_dir_input: Entity<InputState>,
    pub(crate) vd_loaders: [Option<Vec<String>>; 5],
    pub(crate) vd_loader_selected: [Option<usize>; 5],
    pub(crate) vd_loader_expanded: [bool; 5],
    pub(crate) vd_loader_busy: bool,
    pub(crate) vd_install_busy: bool,
    pub(crate) vd_error: Option<String>,
}

impl InstallState {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        let loader_mc_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("settings.loader.mcPlaceholder").to_string())
        });
        let version_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tasks.install.versionPlaceholder").to_string())
        });
        let vd_dir_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("download.vanilla.dirPlaceholder").to_string())
        });
        Self {
            tasks: Vec::new(),
            version_input,
            loader_open: false,
            loader_kind: 0,
            loader_mc_input,
            loader_versions: Vec::new(),
            loader_version_index: None,
            loader_busy: false,
            loader_error: None,
            vanilla_versions: Vec::new(),
            vanilla_loading: false,
            vanilla_error: None,
            vd_selected: None,
            vd_dir_input,
            vd_loaders: std::array::from_fn(|_| None),
            vd_loader_selected: std::array::from_fn(|_| None),
            vd_loader_expanded: std::array::from_fn(|_| false),
            vd_loader_busy: false,
            vd_install_busy: false,
            vd_error: None,
        }
    }
}

impl Shell {
    /// 安装所选原版版本（含已选 ModLoader）。
    pub(crate) fn install_vanilla(&mut self, cx: &mut Context<Self>) {
        use std::sync::atomic::Ordering;
        if self.install.vd_install_busy {
            return;
        }
        let Some(mc) = self.install.vd_selected.clone() else {
            return;
        };
        let dir_name = self
            .install
            .vd_dir_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let dir_name = if dir_name.is_empty() {
            mc.clone()
        } else {
            dir_name
        };
        let loader = self
            .install
            .vd_loader_selected
            .iter()
            .enumerate()
            .find_map(|(index, selected)| selected.map(|version| (index, version)));
        let loader_spec = loader.and_then(|(index, version_index)| {
            let kind = ["fabric", "quilt", "forge", "neoforge", "optifine"][index];
            let version = self.install.vd_loaders[index]
                .as_ref()
                .and_then(|list| list.get(version_index))
                .cloned()?;
            Some((kind, version))
        });
        self.install.vd_install_busy = true;
        self.install.vd_error = None;
        cx.notify();

        let game_dir = self.game_dir.clone();
        let title = format!("Minecraft {mc}");
        let progress = Arc::new(std::sync::Mutex::new(
            crate::core::install::version_install::InstallProgress::default(),
        ));
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let error = Arc::new(std::sync::Mutex::new(None));
        self.install.tasks.push(InstallTaskState {
            title: title.clone(),
            version: dir_name.clone(),
            progress: progress.clone(),
            cancel: cancel.clone(),
            done: done.clone(),
            error: error.clone(),
        });
        self.push_sys_log(t!("logs.versionDownloadStart", version = dir_name.clone()).to_string());
        let dir_thread = dir_name.clone();
        let done_thread = done.clone();
        let error_slot = error.clone();
        let cancel_thread = cancel.clone();
        std::thread::spawn(move || {
            let mut report = |next: crate::core::install::version_install::InstallProgress| {
                if let Ok(mut slot) = progress.lock() {
                    *slot = next;
                }
            };
            let result = crate::core::install::version_install::install_version(
                &mc,
                &game_dir,
                &mut report,
                &cancel_thread,
            );
            let mut result = result;
            if result.is_ok()
                && let Some((kind, loader_version)) = loader_spec
            {
                let kind_enum = match kind {
                    "quilt" => crate::core::install::task_model::LoaderKind::Quilt,
                    "forge" => crate::core::install::task_model::LoaderKind::Forge,
                    "neoforge" => crate::core::install::task_model::LoaderKind::NeoForge,
                    _ => crate::core::install::task_model::LoaderKind::Fabric,
                };
                let version_dir = game_dir.join("versions").join(&dir_thread);
                let config = crate::core::config::persist_download::downloader_config();
                let pc = crate::core::download::progress::ProgressCounters::default();
                result = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(runtime) => runtime.block_on(crate::core::loader::dispatch::install_loader(
                        kind_enum,
                        &mc,
                        &loader_version,
                        crate::core::loader::ctx::VersionTarget {
                            dir_name: &dir_thread,
                            vdir: &version_dir,
                        },
                        "",
                        crate::core::loader::ctx::InstallCtx {
                            config: &config,
                            pc: &pc,
                            cancel: &cancel_thread,
                            hook: None,
                        },
                    )),
                    Err(error) => Err(error.to_string()),
                };
            }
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
                            this.install.vd_install_busy = false;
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

    /// 资源中心：加载原版版本列表。
    pub(crate) fn load_vanilla_list(&mut self, cx: &mut Context<Self>) {
        if self.install.vanilla_loading {
            return;
        }
        self.install.vanilla_loading = true;
        self.install.vanilla_error = None;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::core::install::version_install::fetch_manifest());
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.versionInstall.manifest").to_string()));
            this.update(cx, |this, cx| {
                this.install.vanilla_loading = false;
                match result {
                    Ok(list) => this.install.vanilla_versions = list,
                    Err(error) => this.install.vanilla_error = Some(error),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 打开原版版本详情（目录名默认 = 版本 id）。
    pub(crate) fn open_vanilla_detail(
        &mut self,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.install
            .vd_dir_input
            .update(cx, |state, cx| state.set_value(id.clone(), window, cx));
        self.install.vd_selected = Some(id);
        self.install.vd_loaders = std::array::from_fn(|_| None);
        self.install.vd_loader_selected = std::array::from_fn(|_| None);
        self.install.vd_loader_expanded = std::array::from_fn(|_| false);
        self.install.vd_error = None;
        cx.notify();
    }

    /// 拉取某个 loader 可用版本（按当前选中原版版本）。
    pub(crate) fn fetch_vd_loader(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(mc) = self.install.vd_selected.clone() else {
            return;
        };
        self.install.vd_loader_busy = true;
        self.install.vd_error = None;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| error.to_string())
                .and_then(|runtime| {
                    runtime.block_on(async {
                        match index {
                            0 => crate::core::loader::version_query::fabric_versions(&mc).await,
                            1 => crate::core::loader::version_query::quilt_versions(&mc).await,
                            2 => crate::core::loader::version_query::forge_versions(&mc).await,
                            3 => crate::core::loader::version_query::neoforge_versions(&mc).await,
                            _ => crate::core::loader::version_query::optifine_versions(&mc).await,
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
                this.install.vd_loader_busy = false;
                match result {
                    Ok(list) => {
                        this.install.vd_loaders[index] = Some(list);
                        this.install.vd_loader_expanded[index] = true;
                    }
                    Err(error) => this.install.vd_error = Some(error),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
