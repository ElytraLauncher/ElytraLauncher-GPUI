use super::*;

impl Shell {
    pub(crate) fn load_instance_upgrade(&mut self, version_id: &str, cx: &mut Context<Self>) {
        self.instance.upgrade_loading = true;
        self.instance.upgrade_error = None;
        self.instance.upgrade_report = None;
        self.instance.upgrade_disable_unknown = false;
        match elytra_domain::game::version::upgrade::upgrade_info(version_id) {
            Ok(info) => {
                self.instance.upgrade_target_mc = self
                    .install
                    .vanilla_latest_release
                    .clone()
                    .unwrap_or_else(|| info.mc_version.clone());
                self.instance.upgrade_target_loader = match info.loader.as_str() {
                    "fabric" | "forge" | "neoforge" | "quilt" => info.loader.clone(),
                    _ => "vanilla".to_string(),
                };
                self.instance.upgrade_loader_version =
                    if self.instance.upgrade_target_loader == "vanilla" {
                        String::new()
                    } else {
                        info.loader_version.clone().unwrap_or_default()
                    };
                self.instance.upgrade_info = Some(info);
            }
            Err(error) => {
                self.instance.upgrade_info = None;
                self.instance.upgrade_error = Some(format_error_text(&error.to_string()));
            }
        }
        self.instance.upgrade_loading = false;
        if self.install.vanilla_versions.is_empty() && !self.install.vanilla_loading {
            self.load_vanilla_list(cx);
        }
        let loader = self.instance.upgrade_target_loader.clone();
        let mc = self.instance.upgrade_target_mc.clone();
        if loader != "vanilla" && self.instance.upgrade_loader_versions.is_empty() && !mc.is_empty()
        {
            self.load_instance_upgrade_loader_versions(&loader, &mc, cx);
        }
        cx.notify();
    }

    pub(crate) fn load_instance_upgrade_loader_versions(
        &mut self,
        loader: &str,
        mc: &str,
        cx: &mut Context<Self>,
    ) {
        use elytra_domain::game::loader::version_query::{
            fabric_versions, forge_versions, neoforge_versions, quilt_versions,
        };
        if loader == "vanilla" || mc.is_empty() {
            self.instance.upgrade_loader_versions.clear();
            self.instance.upgrade_loader_version.clear();
            self.instance.upgrade_loader_loading = false;
            cx.notify();
            return;
        }
        let preferred = self
            .instance
            .upgrade_info
            .as_ref()
            .filter(|info| info.loader == loader)
            .and_then(|info| info.loader_version.clone())
            .unwrap_or_default();
        self.instance.upgrade_loader_loading = true;
        self.instance.upgrade_loader_versions.clear();
        self.instance.upgrade_loader_version.clear();
        cx.notify();
        let expected_loader = loader.to_string();
        let expected_mc = mc.to_string();
        let loader = loader.to_string();
        let mc = mc.to_string();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| error.to_string())
                .and_then(|runtime| {
                    runtime
                        .block_on(async {
                            match loader.as_str() {
                                "fabric" => fabric_versions(&mc).await,
                                "quilt" => quilt_versions(&mc).await,
                                "forge" => forge_versions(&mc).await,
                                "neoforge" => neoforge_versions(&mc).await,
                                _ => Ok(Vec::new()),
                            }
                        })
                        .map_err(|error| error.to_string())
                });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.loader.meta").to_string()));
            this.update(cx, |this, cx| {
                if this.instance.upgrade_target_loader != expected_loader
                    || this.instance.upgrade_target_mc != expected_mc
                {
                    return;
                }
                this.instance.upgrade_loader_loading = false;
                match result {
                    Ok(list) => {
                        this.instance.upgrade_loader_version = if list.contains(&preferred) {
                            preferred.clone()
                        } else {
                            list.first().cloned().unwrap_or_default()
                        };
                        this.instance.upgrade_loader_versions = list;
                        this.instance.upgrade_error = None;
                    }
                    Err(error) => {
                        this.instance.upgrade_loader_versions.clear();
                        this.instance.upgrade_loader_version.clear();
                        this.instance.upgrade_error = Some(format_error_text(&error));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn check_instance_upgrade_compat(
        &mut self,
        version_id: &str,
        cx: &mut Context<Self>,
    ) {
        if self.instance.upgrade_checking {
            return;
        }
        let loader = self.instance.upgrade_target_loader.clone();
        let mc = self.instance.upgrade_target_mc.clone();
        if mc.is_empty() || (loader != "vanilla" && self.instance.upgrade_loader_version.is_empty())
        {
            return;
        }
        self.instance.upgrade_checking = true;
        self.instance.upgrade_error = None;
        cx.notify();
        let mods_dir = self.game_dir.join("versions").join(version_id).join("mods");
        let loader_version =
            (loader != "vanilla").then(|| self.instance.upgrade_loader_version.clone());
        let expected_loader = loader.clone();
        let expected_mc = mc.clone();
        let expected_version = loader_version.clone().unwrap_or_default();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => Ok(runtime.block_on(async move {
                    let files = elytra_domain::game::updates::scan_mod_files(&mods_dir);
                    elytra_domain::game::updates::check_upgrade_compat(
                        &mods_dir,
                        &files,
                        &mc,
                        &loader,
                        loader_version.as_deref(),
                    )
                    .await
                })),
                Err(error) => Err(error.to_string()),
            };
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.unknown").to_string()));
            this.update(cx, |this, cx| {
                if this.instance.upgrade_target_loader != expected_loader
                    || this.instance.upgrade_target_mc != expected_mc
                    || (expected_loader != "vanilla"
                        && this.instance.upgrade_loader_version != expected_version)
                {
                    this.instance.upgrade_checking = false;
                    this.instance.upgrade_report = None;
                    cx.notify();
                    return;
                }
                this.instance.upgrade_checking = false;
                match result {
                    Ok(report) => {
                        this.instance.upgrade_report = Some(report);
                        this.instance.upgrade_error = None;
                    }
                    Err(error) => {
                        this.instance.upgrade_report = None;
                        this.instance.upgrade_error = Some(format_error_text(&error));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn start_instance_upgrade(&mut self, version_id: &str, cx: &mut Context<Self>) {
        use elytra_domain::game::loader::{LoaderChoice, LoaderKind};
        use elytra_domain::game::version::upgrade::{UpgradeTarget, prepare};
        use elytra_domain::task::{DownloadTask, spawn_download};

        if self.instance.upgrade_running {
            return;
        }
        let Some(info) = self.instance.upgrade_info.clone() else {
            return;
        };
        if info.busy || info.pending.is_some() {
            self.instance.upgrade_error =
                Some(t!("settings.version.setup.upgrade.pendingInProgress").to_string());
            cx.notify();
            return;
        }
        let target_mc = self.instance.upgrade_target_mc.clone();
        let target_loader = self.instance.upgrade_target_loader.clone();
        let target_loader_version = self.instance.upgrade_loader_version.clone();
        if target_mc.is_empty() || (target_loader != "vanilla" && target_loader_version.is_empty())
        {
            return;
        }
        let same_target = info.mc_version == target_mc
            && info.loader == target_loader
            && (target_loader == "vanilla"
                || info.loader_version.clone().unwrap_or_default() == target_loader_version);
        if same_target {
            self.instance.upgrade_error =
                Some(t!("settings.version.setup.upgrade.sameTarget").to_string());
            cx.notify();
            return;
        }
        if info.mod_count > 0 && self.instance.upgrade_report.is_none() {
            self.instance.upgrade_error =
                Some(t!("settings.version.setup.upgrade.needCheck").to_string());
            cx.notify();
            return;
        }
        let Some(version_url) = self
            .install
            .vanilla_versions
            .iter()
            .find(|version| version.id == target_mc)
            .map(|version| version.url.clone())
        else {
            self.instance.upgrade_error =
                Some(t!("settings.version.setup.upgrade.noTargetUrl").to_string());
            cx.notify();
            return;
        };
        use elytra_domain::game::updates::UpgradeModStatus;
        let mut disable_mods = Vec::new();
        if let Some(report) = &self.instance.upgrade_report {
            disable_mods = report
                .mods
                .iter()
                .filter(|item| {
                    (self.instance.upgrade_disable_incompatible
                        && matches!(
                            item.status,
                            UpgradeModStatus::Incompatible | UpgradeModStatus::Update
                        ))
                        || (self.instance.upgrade_disable_unknown
                            && matches!(item.status, UpgradeModStatus::Unknown))
                })
                .map(|item| item.file_name.clone())
                .collect();
        }
        let target = UpgradeTarget {
            mc_version: target_mc.clone(),
            loader: target_loader.clone(),
            loader_version: (target_loader != "vanilla").then_some(target_loader_version.clone()),
        };
        self.instance.upgrade_running = true;
        self.instance.upgrade_error = None;
        cx.notify();
        let version_id = version_id.to_string();
        let prepare_id = version_id.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result =
                prepare(&prepare_id, &target, disable_mods).map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.unknown").to_string()));
            this.update(cx, |this, cx| match result {
                Ok(_) => {
                    let loader = if target_loader == "vanilla" {
                        None
                    } else {
                        Some(LoaderChoice {
                            kind: match target_loader.as_str() {
                                "forge" => LoaderKind::Forge,
                                "neoforge" => LoaderKind::NeoForge,
                                "quilt" => LoaderKind::Quilt,
                                _ => LoaderKind::Fabric,
                            },
                            version: target_loader_version.clone(),
                        })
                    };
                    let title = t!(
                        "settings.version.setup.upgrade.taskName",
                        version = version_id
                    )
                    .to_string();
                    let task = DownloadTask {
                        version_id: version_id.clone(),
                        version_url,
                        mc_version: target_mc.clone(),
                        loader,
                        optifine_patch: None,
                        version_dir_name: Some(version_id.clone()),
                        fabric_api: None,
                        display_name: Some(title.clone()),
                    };
                    let ui = DomainTaskUi::new(0, title.clone());
                    match spawn_download(sink(&ui), task) {
                        Ok(task_id) => {
                            this.register_domain_task(
                                task_id,
                                title,
                                &ui,
                                Some(TaskTarget::version(
                                    this.game_dir.clone(),
                                    version_id.clone(),
                                )),
                                cx,
                            );
                            if let Some(task) = this.install.tasks.last_mut() {
                                task.pausable = false;
                            }
                            this.monitor_upgrade_task(ui, version_id.clone(), cx);
                            let message = t!(
                                "settings.version.setup.upgrade.started",
                                version = version_id
                            )
                            .to_string();
                            this.push_sys_log(message.clone());
                            this.show_toast(message, cx);
                        }
                        Err(error) => {
                            this.instance.upgrade_running = false;
                            let message = format_error_text(&error.to_string());
                            this.instance.upgrade_error = Some(message.clone());
                            this.show_toast(message, cx);
                            let _ = elytra_domain::game::version::upgrade::rollback(&version_id);
                        }
                    }
                }
                Err(error) => {
                    this.instance.upgrade_running = false;
                    let message = format_error_text(&error);
                    this.instance.upgrade_error = Some(message.clone());
                    this.show_toast(message, cx);
                }
            })
            .ok();
        })
        .detach();
        let _ = version_id;
    }

    fn monitor_upgrade_task(
        &mut self,
        ui: DomainTaskUi,
        version_id: String,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(250))
                    .await;
                let error = ui.error.lock().ok().and_then(|error| error.clone());
                let done = ui.done.load(std::sync::atomic::Ordering::Relaxed);
                let paused = ui.paused.load(std::sync::atomic::Ordering::Relaxed);
                let cancel = ui.cancel.load(std::sync::atomic::Ordering::Relaxed);
                let finished = done || paused || cancel || error.is_some();
                let keep_going = this
                    .update(cx, |this, cx| {
                        if finished {
                            this.instance.upgrade_running = false;
                            if paused {
                                cx.notify();
                                return false;
                            }
                            if done && !cancel && error.is_none() {
                                match elytra_domain::game::version::upgrade::mark_ready(&version_id)
                                    .and_then(|_| {
                                        elytra_domain::game::version::upgrade::commit(&version_id)
                                    }) {
                                    Ok(result) => {
                                        let message = t!(
                                            "settings.version.setup.upgrade.done",
                                            version = result.new_version
                                        )
                                        .to_string();
                                        this.push_sys_log(message.clone());
                                        this.show_toast(message.clone(), cx);
                                        this.notify_if_unfocused(
                                            t!("common.notify.taskDone").to_string(),
                                            message,
                                            cx,
                                        );
                                        this.refresh_after_upgrade(&result.new_version, cx);
                                    }
                                    Err(error) => {
                                        if this.instance.detail
                                            && let Some(current) = this.current_version_id()
                                        {
                                            this.load_instance_upgrade(&current, cx);
                                        }
                                        let message = format_error_text(&error.to_string());
                                        this.instance.upgrade_error = Some(message.clone());
                                        this.show_toast(message, cx);
                                    }
                                }
                            } else {
                                let _ =
                                    elytra_domain::game::version::upgrade::rollback(&version_id);
                                if let Some(error) = error.as_deref() {
                                    this.instance.upgrade_error = Some(format_error_text(error));
                                }
                                let message =
                                    t!("settings.version.setup.upgrade.rolledBack").to_string();
                                this.push_sys_log(message.clone());
                                this.show_toast(message, cx);
                                this.refresh_after_upgrade(&version_id, cx);
                            }
                            cx.notify();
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

    pub(crate) fn commit_pending_upgrade(&mut self, version_id: &str, cx: &mut Context<Self>) {
        if self.instance.upgrade_running {
            return;
        }
        let version_id = version_id.to_string();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = elytra_domain::game::version::upgrade::commit(&version_id)
                .map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.unknown").to_string()));
            this.update(cx, |this, cx| match result {
                Ok(result) => {
                    let message = t!(
                        "settings.version.setup.upgrade.done",
                        version = result.new_version
                    )
                    .to_string();
                    this.push_sys_log(message.clone());
                    this.show_toast(message, cx);
                    this.refresh_after_upgrade(&result.new_version, cx);
                }
                Err(error) => {
                    if this.instance.detail
                        && let Some(current) = this.current_version_id()
                    {
                        this.load_instance_upgrade(&current, cx);
                    }
                    let message = format_error_text(&error);
                    this.instance.upgrade_error = Some(message.clone());
                    this.show_toast(message, cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn rollback_pending_upgrade(&mut self, version_id: &str, cx: &mut Context<Self>) {
        if self.instance.upgrade_running {
            return;
        }
        let version_id = version_id.to_string();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = elytra_domain::game::version::upgrade::rollback(&version_id)
                .map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.unknown").to_string()));
            this.update(cx, |this, cx| match result {
                Ok(result) => {
                    let message = t!("settings.version.setup.upgrade.rolledBack").to_string();
                    this.push_sys_log(message.clone());
                    this.show_toast(message, cx);
                    this.refresh_after_upgrade(&result.restored_version, cx);
                }
                Err(error) => {
                    if this.instance.detail
                        && let Some(current) = this.current_version_id()
                    {
                        this.load_instance_upgrade(&current, cx);
                    }
                    let message = format_error_text(&error);
                    this.instance.upgrade_error = Some(message.clone());
                    this.show_toast(message, cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn refresh_after_upgrade(&mut self, version_id: &str, cx: &mut Context<Self>) {
        self.versions = scan_versions(&self.game_dir);
        self.selected = self
            .versions
            .iter()
            .position(|version| version.id == version_id)
            .or((!self.versions.is_empty()).then_some(0));
        self.ensure_launch_tab_for_selection();
        self.refresh_launch_items();
        if self.instance.detail {
            self.refresh_detail_items();
            self.instance.upgrade_info = None;
            self.instance.launch_loaded_for = None;
            self.instance.auto_loaded_for = None;
            self.instance.log = None;
            self.load_instance_upgrade(version_id, cx);
        }
        cx.notify();
    }
}
