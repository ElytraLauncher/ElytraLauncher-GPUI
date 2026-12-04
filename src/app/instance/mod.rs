//! 实例设置页的数据侧：服务器直连、日志、Mod 更新、批量文件操作与图标。

use super::*;

use elytra_domain::game::version::dir::VersionServer;
use futures::StreamExt;

use crate::app::install::task_bridge::{DomainTaskUi, sink};
use crate::app::model::versions::{VersionEntry, scan_versions, scan_worlds};
use crate::app::settings::download;
use crate::mc::minecraft_languages_data::normalize_game_language;
use crate::ui::format::format_error_text;
use crate::ui::pages::instance::DetailTab;
use elytra_domain::launcher::auto_tasks::model::{AutoTaskStep, AutoTasks};
use elytra_domain::launcher::model::{InstanceLaunchOptions, MemoryMode, WindowSize};

mod auto_tasks;
mod export;
mod files;
mod launch_options;
mod logs;
mod mods;
mod server;
mod state;
mod upgrade;
mod watch;

pub(crate) use state::InstanceState;

impl Shell {
    pub(crate) fn activate_detail_tab(
        &mut self,
        tab: DetailTab,
        force_reload: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.instance.detail_tab = tab;
        self.instance.selected_versions.clear();
        self.instance.batch_delete = None;
        match tab {
            DetailTab::Mods => {
                self.refresh_detail_items();
                if let Some(id) = self.current_version_id() {
                    self.load_instance_file_details(&id, "mods", force_reload, cx);
                }
            }
            DetailTab::Saves => self.refresh_detail_items(),
            DetailTab::Resourcepacks | DetailTab::Shaderpacks | DetailTab::Datapacks => {
                self.refresh_detail_items();
                if let Some(id) = self.current_version_id() {
                    let kind = tab.dir_name();
                    self.load_instance_file_details(&id, kind, force_reload, cx);
                }
            }
            DetailTab::Server => {
                if let Some(id) = self.current_version_id() {
                    self.load_instance_server(&id, window, cx);
                }
            }
            DetailTab::Logs => {
                if let Some(id) = self.current_version_id() {
                    self.load_instance_log(&id, cx);
                }
            }
            DetailTab::LaunchOptions => {
                if let Some(id) = self.current_version_id() {
                    self.load_instance_launch(&id, window, cx);
                }
            }
            DetailTab::AutoTasks => {
                if let Some(id) = self.current_version_id() {
                    self.load_instance_auto_tasks(&id, window, cx);
                }
            }
            DetailTab::Upgrade => {
                if let Some(id) = self.current_version_id() {
                    self.load_instance_upgrade(&id, cx);
                }
            }
            DetailTab::Misc | DetailTab::Export => {}
        }
        cx.notify();
    }

    pub(crate) fn toggle_instance_selection(&mut self, name: &str) {
        if !self.instance.selected_versions.remove(name) {
            self.instance.selected_versions.insert(name.to_string());
        }
    }

    pub(crate) fn request_instance_delete(
        &mut self,
        kind: &str,
        names: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        if names.is_empty() {
            return;
        }
        self.instance.batch_delete = Some((kind.to_string(), names));
        cx.notify();
    }

    pub(crate) fn confirm_instance_delete(&mut self, cx: &mut Context<Self>) {
        let Some((kind, names)) = self.instance.batch_delete.take() else {
            return;
        };
        let Some(version_dir) = self.current_version_dir() else {
            return;
        };
        self.instance.selected_versions.clear();
        self.refresh_detail_items();
        let reload_version = self.current_version_id();
        let version_dir = version_dir.to_path_buf();
        let kind_thread = kind.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let mut removed = 0u32;
            let mut failed = 0u32;
            let mut errors = Vec::new();
            for name in &names {
                if !elytra_domain::util::is_simple_name(name) {
                    failed += 1;
                    continue;
                }
                let result = if kind_thread == "saves" {
                    let target = version_dir.join("saves").join(name);
                    if target.is_dir() {
                        std::fs::remove_dir_all(&target)
                    } else {
                        failed += 1;
                        continue;
                    }
                } else {
                    let dir = version_dir.join(&kind_thread);
                    let normal = dir.join(name);
                    let disabled = dir.join(format!("{name}.disabled"));
                    let target = if normal.exists() { normal } else { disabled };
                    if !target.exists() {
                        failed += 1;
                        continue;
                    }
                    if target.is_dir() {
                        std::fs::remove_dir_all(&target)
                    } else {
                        std::fs::remove_file(&target)
                    }
                };
                match result {
                    Ok(()) => removed += 1,
                    Err(error) => {
                        failed += 1;
                        errors.push(error.to_string());
                    }
                }
            }
            let _ = tx.send((removed, failed, errors));
        });
        cx.spawn(async move |this, cx| {
            let Ok((removed, failed, errors)) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                for error in errors {
                    this.push_sys_log(t!("logs.deleteResourceFailed", error = error).to_string());
                }
                if removed > 0 {
                    this.show_toast(
                        t!(
                            "settings.version.setup.common.deletedCount",
                            count = removed
                        )
                        .to_string(),
                        cx,
                    );
                }
                if failed > 0 {
                    this.show_toast(
                        t!(
                            "settings.version.setup.common.deleteFailedCount",
                            count = failed
                        )
                        .to_string(),
                        cx,
                    );
                }
                this.refresh_detail_items();
                if let Some(id) = reload_version {
                    if kind == "mods" {
                        this.load_instance_file_details(&id, "mods", true, cx);
                    } else if kind != "saves" {
                        this.load_instance_file_details(&id, &kind, true, cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn pick_version_icon(
        &mut self,
        version_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let version_dir = self.game_dir.join("versions").join(&version_id);
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = rx.await;
            this.update_in(cx, |this, _window, cx| {
                let Ok(Ok(Some(paths))) = result else {
                    return;
                };
                let Some(path) = paths.into_iter().next() else {
                    return;
                };
                match std::fs::read(&path) {
                    Ok(bytes)
                        if bytes.len() <= 1024 * 1024
                            && elytra_domain::util::is_supported_image(&bytes) =>
                    {
                        let target =
                            version_dir.join(elytra_domain::game::version::icon::CUSTOM_ICON_NAME);
                        match std::fs::write(target, bytes) {
                            Ok(()) => {
                                this.push_sys_log(
                                    t!("settings.version.setup.misc.updated").to_string(),
                                );
                                this.show_toast(t!("launch.version.iconUpdated").to_string(), cx);
                            }
                            Err(error) => {
                                let message =
                                    t!("errors.version.iconWrite", error = error.to_string())
                                        .to_string();
                                this.push_sys_log(message.clone());
                                this.show_toast(message, cx);
                            }
                        }
                    }
                    Ok(_) => {
                        let message = t!("errors.version.iconFormat").to_string();
                        this.push_sys_log(message.clone());
                        this.show_toast(message, cx);
                    }
                    Err(error) => {
                        let message =
                            t!("errors.version.iconRead", error = error.to_string()).to_string();
                        this.push_sys_log(message.clone());
                        this.show_toast(message, cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn reset_version_icon(&mut self, version_id: &str, cx: &mut Context<Self>) {
        let target = self
            .game_dir
            .join("versions")
            .join(version_id)
            .join(elytra_domain::game::version::icon::CUSTOM_ICON_NAME);
        match std::fs::remove_file(&target) {
            Ok(()) => {
                self.push_sys_log(t!("settings.version.setup.misc.resetDone").to_string());
                self.show_toast(t!("settings.version.setup.misc.resetDone").to_string(), cx);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                let message = t!("errors.version.iconWrite", error = error.to_string()).to_string();
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn version_icon_source(&self, version_id: &str) -> &'static str {
        let dir = self.game_dir.join("versions").join(version_id);
        let custom = dir.join(elytra_domain::game::version::icon::CUSTOM_ICON_NAME);
        if custom.is_file() {
            "custom"
        } else if dir
            .join(elytra_domain::game::version::icon::PACK_ICON_NAME)
            .is_file()
        {
            "pack"
        } else {
            "default"
        }
    }

    pub(crate) fn open_instance_folder(
        &mut self,
        version_id: &str,
        kind: &str,
        cx: &mut Context<Self>,
    ) {
        let mut target = self.game_dir.join("versions").join(version_id);
        if !kind.is_empty() {
            target = target.join(kind);
        }
        if let Err(error) = std::fs::create_dir_all(&target) {
            self.show_toast(format_error_text(&error.to_string()), cx);
            return;
        }
        cx.open_with_system(&target);
    }

    pub(crate) fn current_version_id(&self) -> Option<String> {
        self.selected
            .and_then(|index| self.versions.get(index))
            .map(|version| version.id.clone())
    }
}
