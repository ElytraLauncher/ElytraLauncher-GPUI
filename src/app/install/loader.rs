use super::*;
use crate::app::TaskTarget;
use crate::app::install::task_bridge::{DomainTaskUi, sink};
use crate::app::model::versions::scan_versions;
use crate::app::settings::download;
use crate::ui::format::format_error_text;
use elytra_domain::game::loader::LoaderKind;
use elytra_domain::game::loader::version_query::{fabric_versions, quilt_versions};
use elytra_domain::task::{DownloadTask, LoaderChoice, spawn_download};

impl Shell {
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
                    runtime
                        .block_on(async {
                            if kind == "quilt" {
                                quilt_versions(&mc).await
                            } else {
                                fabric_versions(&mc).await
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
            "quilt".to_string()
        } else {
            "fabric".to_string()
        };
        self.start_loader_install(mc, kind, loader, cx);
    }

    /// 启动 loader 安装；完整安装（原版父版本 + loader）交给 domain runner。
    pub(crate) fn start_loader_install(
        &mut self,
        mc: String,
        kind: String,
        loader: String,
        cx: &mut Context<Self>,
    ) {
        if self.install.loader_busy {
            return;
        }
        let Some(version_url) = self
            .install
            .vanilla_versions
            .iter()
            .find(|version| version.id == mc)
            .map(|version| version.url.clone())
        else {
            let message = t!("errors.versionInstall.notFound", version = mc).to_string();
            self.install.loader_error = Some(message.clone());
            self.show_toast(message, cx);
            cx.notify();
            return;
        };
        let kind_label = match kind.as_str() {
            "quilt" => "Quilt",
            "forge" => "Forge",
            "neoforge" => "NeoForge",
            _ => "Fabric",
        };
        let loader_label = format!("{kind_label} {loader}");
        let title = t!(
            "download.vanilla.taskNameWithLoader",
            mc = mc.clone(),
            loader = loader_label
        )
        .to_string();
        let base_dir = format!("{mc}-{kind}-{loader}");
        let dir_name =
            elytra_domain::game::version::dir::resolve_version_dir(&self.game_dir, &base_dir).0;
        let loader_kind = match kind.as_str() {
            "quilt" => LoaderKind::Quilt,
            "forge" => LoaderKind::Forge,
            "neoforge" => LoaderKind::NeoForge,
            _ => LoaderKind::Fabric,
        };
        let target = TaskTarget::version(self.game_dir.clone(), dir_name.clone());
        let task = DownloadTask {
            version_id: mc.clone(),
            version_url,
            mc_version: mc,
            loader: Some(LoaderChoice {
                kind: loader_kind,
                version: loader,
            }),
            optifine_patch: None,
            version_dir_name: Some(dir_name.clone()),
            fabric_api: None,
            display_name: Some(title.clone()),
        };
        download::sync(&self.game_dir);
        self.install.loader_busy = true;
        self.install.loader_error = None;
        let ui = DomainTaskUi::new(0, title.clone());
        match spawn_download(sink(&ui), task) {
            Ok(id) => {
                self.register_domain_task(id, title, &ui, Some(target), cx);
                self.monitor_loader_install(ui, dir_name, cx);
                self.show_toast(t!("download.vanilla.queued").to_string(), cx);
            }
            Err(error) => {
                self.install.loader_busy = false;
                let message = format_error_text(&error.to_string());
                self.install.loader_error = Some(message.clone());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }

    fn monitor_loader_install(&mut self, ui: DomainTaskUi, target: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let error = ui.error.lock().ok().and_then(|error| error.clone());
                let done = ui.done.load(std::sync::atomic::Ordering::Relaxed);
                let paused = ui.paused.load(std::sync::atomic::Ordering::Relaxed);
                let cancel = ui.cancel.load(std::sync::atomic::Ordering::Relaxed);
                let finished = done || paused || cancel || error.is_some();
                let keep_going = this
                    .update(cx, |this, cx| {
                        if finished {
                            this.install.loader_busy = false;
                            if done && !paused && !cancel && error.is_none() {
                                this.versions = scan_versions(&this.game_dir);
                                this.selected = this
                                    .versions
                                    .iter()
                                    .position(|version| version.id == target);
                                this.ensure_launch_tab_for_selection();
                                this.refresh_launch_items();
                                this.push_sys_log(
                                    t!("settings.loader.installed", loader = target).to_string(),
                                );
                                this.show_toast(
                                    t!("tasks.finished", name = ui.title.clone()).to_string(),
                                    cx,
                                );
                                this.notify_if_unfocused(
                                    t!("common.notify.taskDone").to_string(),
                                    ui.title.clone(),
                                    cx,
                                );
                            } else if let Some(error) = error.as_deref() {
                                this.install.loader_error = Some(format_error_text(error));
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
