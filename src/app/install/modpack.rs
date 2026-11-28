//! 整合包安装：领域任务负责快照、重试与进度，GPUI 只做任务卡桥接。

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use elytra_domain::game::modpack::{ModpackRequest, PackSource};
use elytra_domain::task::modpack::{initial_step_specs, run_install};
use elytra_domain::task::store::JobSpec;
use elytra_domain::task::{ModpackInstallSpec, TaskText, spawn_task_with_sink};
use elytra_domain::util::sanitize_fs_name;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::install::task_bridge::{DomainTaskUi, sink};
use crate::app::model::versions::scan_versions;
use crate::app::settings::download;
use crate::app::{Shell, TaskTarget};
use crate::platform::dialogs;
use crate::ui::format::format_error_text;

impl Shell {
    /// 导入本地整合包到指定游戏目录：先选文件，选中后再切换目录，取消不改变当前目录。
    pub(crate) fn import_modpack(&mut self, game_dir: PathBuf, cx: &mut Context<Self>) {
        let Some(path) = dialogs::pick_modpack_file() else {
            return;
        };
        if self.game_dir != game_dir {
            self.set_game_dir(game_dir);
        }
        let name = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .filter(|stem| !stem.trim().is_empty())
            .unwrap_or_else(|| t!("download.tabs.modpack").to_string());
        let title = t!("download.detail.modpackTaskName", name = name.clone()).to_string();
        self.start_modpack_install(
            ModpackRequest {
                name,
                source: PackSource::Local {
                    path: path.display().to_string(),
                },
                icon_url: None,
            },
            title,
            cx,
        );
        let message = t!("download.detail.modpackSubmitted").to_string();
        self.push_sys_log(message.clone());
        self.show_toast(message, cx);
        self.last_action = t!("settings.version.select.importModpack").to_string();
        cx.notify();
    }

    pub(crate) fn start_modpack_install(
        &mut self,
        request: ModpackRequest,
        title: String,
        cx: &mut Context<Self>,
    ) {
        let specs = initial_step_specs(&request);
        let ui = DomainTaskUi::new(specs.len() as u64, title.clone());
        let request_name = request.name.clone();
        let target = TaskTarget::version_prefix(
            self.game_dir.clone(),
            sanitize_fs_name(&request_name, "modpack"),
        );
        let spec = JobSpec::ModpackInstall(ModpackInstallSpec {
            request: request.clone(),
        });
        let text = TaskText::new(
            "task.backend.name.modpack",
            &[("name", request_name.clone())],
        );
        download::sync(&self.game_dir);
        let result = spawn_task_with_sink(
            sink(&ui),
            title.clone(),
            text,
            specs,
            spec,
            move |sink, cancel, progress| {
                elytra_domain::util::spawn(async move {
                    run_install(sink, &cancel, &progress, &request).await;
                });
            },
        );
        match result {
            Ok(id) => {
                self.register_domain_task(id, title, &ui, Some(target), cx);
                let monitor = ui.clone();
                cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(200))
                            .await;
                        let error = monitor.error.lock().ok().and_then(|error| error.clone());
                        let finished = monitor.done.load(Ordering::Relaxed)
                            || monitor.cancel.load(Ordering::Relaxed)
                            || error.is_some();
                        let keep_going = this
                            .update(cx, |this, cx| {
                                if finished
                                    && !monitor.cancel.load(Ordering::Relaxed)
                                    && monitor
                                        .error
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
            Err(error) => {
                self.show_toast(format_error_text(&error.to_string()), cx);
            }
        }
    }
}
