use std::sync::atomic::Ordering;

use elytra_domain::game::modpack::{ModpackRequest, cache_key};
use elytra_domain::task::modpack::{initial_step_specs, run_install};
use elytra_domain::task::store::JobSpec;
use elytra_domain::task::{ModpackInstallSpec, TaskText, spawn_task_with_sink};
use elytra_domain::util::sanitize_fs_name;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::install::modpack::files::{find_new_pack_version, find_pack_version, version_ids};
use crate::app::install::task_bridge::{DomainTaskUi, sink};
use crate::app::model::versions::scan_versions;
use crate::app::settings::download;
use crate::app::{Shell, TaskTarget};
use crate::ui::format::format_error_text;

impl Shell {
    pub(crate) fn start_modpack_install(
        &mut self,
        request: ModpackRequest,
        title: String,
        scope_prefix: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let specs = initial_step_specs(&request);
        let ui = DomainTaskUi::new(specs.len() as u64, title.clone());
        let request_name = request.name.clone();
        let pack_key = cache_key(&request);
        let target_prefix = scope_prefix
            .filter(|prefix| !prefix.trim().is_empty())
            .unwrap_or_else(|| sanitize_fs_name(&request_name, "modpack"));
        let target = TaskTarget::version_prefix(self.game_dir.clone(), target_prefix.clone());
        let existing_ids = version_ids(&self.game_dir);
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
                                    this.versions = scan_versions(&this.game_dir);
                                    // 更新复用同源目录；新建则取提交后新增的标记目录。
                                    let selected = find_new_pack_version(
                                        &this.game_dir,
                                        &pack_key,
                                        &existing_ids,
                                    )
                                    .or_else(|| find_pack_version(&this.game_dir, &pack_key))
                                    .or_else(|| {
                                        this.versions
                                            .iter()
                                            .find(|version| {
                                                version.id == target_prefix
                                                    || version
                                                        .id
                                                        .starts_with(&format!("{target_prefix}-"))
                                                    || version
                                                        .id
                                                        .starts_with(&format!("{target_prefix}_"))
                                            })
                                            .map(|version| version.id.clone())
                                    });
                                    this.selected = selected.and_then(|id| {
                                        this.versions.iter().position(|version| version.id == id)
                                    });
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

    /// 提交安装并给出统一的任务提示（选择框与直接导入共用）。
    pub(crate) fn launch_modpack_install(
        &mut self,
        request: ModpackRequest,
        title: String,
        scope_prefix: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.start_modpack_install(request, title, scope_prefix, cx);
        let message = t!("download.detail.modpackSubmitted").to_string();
        self.push_sys_log(message.clone());
        self.show_toast(message, cx);
        self.last_action = t!("settings.version.select.importModpack").to_string();
        cx.notify();
    }
}
