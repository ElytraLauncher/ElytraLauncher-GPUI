//! 实例设置页的数据侧：服务器直连、日志、Mod 更新、批量文件操作与图标。

use super::*;
use elytra_domain::game::version::dir::VersionServer;
use futures::StreamExt;

use crate::app::install::task_bridge::{DomainTaskUi, sink};
use crate::app::model::versions::{VersionEntry, scan_versions, scan_worlds};
use crate::app::settings::download;
use crate::tools::minecraft_languages_data::normalize_game_language;
use crate::ui::format::format_error_text;
use crate::ui::pages::instance::DetailTab;
use elytra_domain::launcher::auto_tasks::model::{AutoTaskStep, AutoTasks};
use elytra_domain::launcher::model::{InstanceLaunchOptions, MemoryMode, WindowSize};

impl Shell {
    pub(crate) fn activate_detail_tab(
        &mut self,
        tab: DetailTab,
        force_reload: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.detail_tab = tab;
        self.instance_selected.clear();
        self.instance_batch_delete = None;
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

    /// 逐个识别 Mod/资源文件并即时刷新，避免等整批网络请求结束才显示元数据。
    pub(crate) fn load_instance_file_details(
        &mut self,
        version_id: &str,
        kind: &str,
        force: bool,
        cx: &mut Context<Self>,
    ) {
        let key = format!("{version_id}/{kind}");
        let files: Vec<String> = self
            .detail_items
            .iter()
            .filter(|item| {
                item.enabled
                    && !item.is_dir
                    && if kind == "mods" {
                        item.name.to_lowercase().ends_with(".jar")
                    } else {
                        item.name.to_lowercase().ends_with(".zip")
                    }
            })
            .map(|item| item.name.clone())
            .collect();
        if force {
            self.instance_file_detail_cache.remove(&key);
            self.instance_file_detail_complete.remove(&key);
        }
        let cached = self.instance_file_detail_cache.get(&key).cloned();
        let complete = self.instance_file_detail_complete.contains(&key);
        if let Some(cached) = cached {
            self.instance_file_details = cached.clone();
            self.instance_file_details_for = Some(key.clone());
            self.instance_file_details_network_error = false;
            self.instance_file_identify_failed.clear();
            self.instance_file_identify_pending = files
                .iter()
                .filter(|file| !cached.contains_key(*file))
                .cloned()
                .collect();
            self.instance_file_details_loading = !complete;
            self.load_instance_detail_icons(cx);
            if complete {
                self.instance_file_identify_pending.clear();
                self.instance_file_details_loading = false;
                cx.notify();
                return;
            }
        } else {
            let same_target = self.instance_file_details_for.as_deref() == Some(key.as_str());
            if !same_target {
                self.instance_file_details.clear();
            }
            self.instance_file_details_for = Some(key.clone());
            self.instance_file_details_loading = !files.is_empty();
            self.instance_file_details_network_error = false;
            self.instance_file_identify_failed.clear();
            self.instance_file_identify_pending = files.iter().cloned().collect();
        }
        if files.is_empty() {
            self.instance_file_detail_cache
                .insert(key.clone(), HashMap::new());
            self.instance_file_detail_complete.insert(key);
            self.instance_file_details_loading = false;
            cx.notify();
            return;
        }
        self.instance_file_detail_gen = self.instance_file_detail_gen.wrapping_add(1);
        let generation = self.instance_file_detail_gen;
        cx.notify();

        let dir = self.game_dir.join("versions").join(version_id).join(kind);
        let (tx, mut rx) = futures::channel::mpsc::unbounded();
        std::thread::spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            runtime.block_on(async move {
                let fetches = futures::stream::iter(files.into_iter().map(|file_name| {
                    let dir = dir.clone();
                    let tx = tx.clone();
                    async move {
                        let detail =
                            elytra_domain::game::updates::identify_one_file(&dir, &file_name).await;
                        let _ = tx.unbounded_send((file_name, detail));
                    }
                }))
                .buffer_unordered(6);
                fetches.for_each(|_| async {}).await;
            });
        });

        cx.spawn(async move |this, cx| {
            while let Some((file_name, detail)) = rx.next().await {
                this.update(cx, |this, cx| {
                    if let Some(detail) = &detail {
                        this.instance_file_detail_cache
                            .entry(key.clone())
                            .or_default()
                            .insert(file_name.clone(), detail.clone());
                    }
                    if this.instance_file_detail_gen != generation
                        || this.instance_file_details_for.as_deref() != Some(key.as_str())
                    {
                        return;
                    }
                    this.instance_file_identify_pending.remove(&file_name);
                    match detail {
                        Some(detail) => {
                            if let Some(url) = detail.icon_url.clone() {
                                this.load_community_icons(vec![url], cx);
                            }
                            this.instance_file_details.insert(file_name, detail);
                        }
                        None => {
                            this.instance_file_identify_failed.insert(file_name);
                        }
                    }
                    cx.notify();
                })
                .ok();
            }
            this.update(cx, |this, cx| {
                if this.instance_file_detail_gen != generation {
                    return;
                }
                this.instance_file_detail_complete.insert(key.clone());
                if this.instance_file_details_for.as_deref() == Some(key.as_str()) {
                    this.instance_file_details_loading = false;
                    this.instance_file_identify_pending.clear();
                    this.load_instance_detail_icons(cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// 缓存恢复时图标纹理可能已被淘汰：按详情里的 URL 重新触发加载。
    fn load_instance_detail_icons(&mut self, cx: &mut Context<Self>) {
        let urls: Vec<String> = self
            .instance_file_details
            .values()
            .filter_map(|detail| detail.icon_url.clone())
            .collect();
        self.load_community_icons(urls, cx);
    }

    pub(crate) fn toggle_instance_selection(&mut self, name: &str) {
        if !self.instance_selected.remove(name) {
            self.instance_selected.insert(name.to_string());
        }
    }

    pub(crate) fn load_instance_server(
        &mut self,
        version_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.instance_server_loaded_for.as_deref() == Some(version_id) {
            return;
        }
        let cfg = elytra_domain::game::version::dir::version_server_section(version_id)
            .ok()
            .and_then(|section| elytra_domain::persist::read::<VersionServer>(&section).ok())
            .unwrap_or_default();
        let server = cfg.server.unwrap_or_default();
        let port = cfg.port.map(|port| port.to_string()).unwrap_or_default();
        self.instance_server_input
            .update(cx, |state, cx| state.set_value(server, window, cx));
        self.instance_port_input
            .update(cx, |state, cx| state.set_value(port, window, cx));
        self.instance_server_loaded_for = Some(version_id.to_string());
        self.instance_server_saved = false;
        cx.notify();
    }

    /// 输入变更后 400ms 落盘，快速连续编辑只写最后一次。
    pub(crate) fn schedule_instance_server_save(
        &mut self,
        version_id: &str,
        cx: &mut Context<Self>,
    ) {
        self.instance_server_save_gen = self.instance_server_save_gen.wrapping_add(1);
        let generation = self.instance_server_save_gen;
        self.instance_server_saved = false;
        let version_id = version_id.to_string();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(400))
                .await;
            this.update(cx, |this, cx| {
                if this.instance_server_save_gen != generation {
                    return;
                }
                let server = this
                    .instance_server_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                let port = this
                    .instance_port_input
                    .read(cx)
                    .value()
                    .trim()
                    .parse::<u16>()
                    .ok();
                let saved = elytra_domain::game::version::dir::version_server_section(&version_id)
                    .and_then(|section| {
                        elytra_domain::persist::save(
                            &section,
                            &VersionServer {
                                server: (!server.is_empty()).then_some(server),
                                port,
                            },
                        )
                        .map_err(|error| elytra_domain::error::CoreError::new(error.to_string()))
                    });
                if let Err(error) = saved {
                    let message = format_error_text(&error.to_string());
                    this.push_sys_log(message.clone());
                    this.show_toast(message, cx);
                } else {
                    this.instance_server_saved = true;
                    this.instance_server_save_gen = this.instance_server_save_gen.wrapping_add(1);
                    let saved_generation = this.instance_server_save_gen;
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(1500))
                            .await;
                        this.update(cx, |this, cx| {
                            if this.instance_server_save_gen == saved_generation {
                                this.instance_server_saved = false;
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .detach();
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn load_instance_log(&mut self, version_id: &str, cx: &mut Context<Self>) {
        if self.instance_log_loading {
            return;
        }
        self.instance_log_loading = true;
        let game_dir = self.game_dir.clone();
        let version_id = version_id.to_string();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let text = elytra_domain::launcher::process::read_game_log(&game_dir, &version_id);
            let _ = tx.send(text);
        });
        cx.spawn(async move |this, cx| {
            let text = rx.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                this.instance_log_loading = false;
                this.instance_log = Some(if text.trim().is_empty() {
                    t!("settings.version.setup.logs.empty").to_string()
                } else {
                    text
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn open_instance_log_dir(&self, version_id: &str, cx: &mut Context<Self>) {
        let version_dir = self.game_dir.join("versions").join(version_id);
        let logs = version_dir.join("logs");
        let target = if logs.is_dir() { logs } else { version_dir };
        let _ = std::fs::create_dir_all(&target);
        cx.open_with_system(&target);
    }

    pub(crate) fn check_instance_mod_updates(
        &mut self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) {
        if self.instance_updates_checking {
            return;
        }
        self.instance_updates_checking = true;
        cx.notify();
        let mods_dir = self
            .game_dir
            .join("versions")
            .join(&version.id)
            .join("mods");
        let mc = version.mc_version.clone();
        let loader = version.loader.clone();
        let version_id = version.id.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let updates = elytra_domain::util::block_on(async move {
                let files = elytra_domain::game::updates::scan_mod_files(&mods_dir);
                if files.is_empty() {
                    return Vec::new();
                }
                elytra_domain::game::updates::check_updates(&mods_dir, &files, &mc, &loader).await
            });
            let _ = tx.send(updates);
        });
        cx.spawn(async move |this, cx| {
            let updates = rx.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                this.instance_updates_checking = false;
                this.instance_updates_checked = true;
                if updates.is_empty() {
                    this.show_toast(t!("settings.version.setup.mods.noUpdate").to_string(), cx);
                } else {
                    this.show_toast(
                        t!(
                            "settings.version.setup.mods.updateFound",
                            count = updates.len().to_string()
                        )
                        .to_string(),
                        cx,
                    );
                }
                this.instance_updates = updates;
                this.instance_updates_for = Some(version_id.clone());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 更新选中 mod（批量在后台串行下载替换），完成后刷新列表。
    pub(crate) fn update_selected_mods(&mut self, cx: &mut Context<Self>) {
        let targets: Vec<elytra_domain::game::updates::ModUpdate> = self
            .instance_updates
            .iter()
            .filter(|update| self.instance_selected.contains(&update.file_name))
            .cloned()
            .collect();
        if targets.is_empty() {
            return;
        }
        self.update_mods(targets, cx);
    }

    fn update_mods(
        &mut self,
        targets: Vec<elytra_domain::game::updates::ModUpdate>,
        cx: &mut Context<Self>,
    ) {
        let Some(version_id) = self
            .selected
            .and_then(|index| self.versions.get(index))
            .map(|version| version.id.clone())
        else {
            return;
        };
        let mods_dir = self
            .game_dir
            .join("versions")
            .join(&version_id)
            .join("mods");
        for update in &targets {
            self.instance_updating.insert(update.file_name.clone());
        }
        self.instance_selected.clear();
        cx.notify();
        let names: Vec<String> = targets
            .iter()
            .map(|update| update.file_name.clone())
            .collect();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let mut first_error = None;
            for update in &targets {
                let result =
                    elytra_domain::util::block_on(elytra_domain::game::updates::update_mod_file(
                        &mods_dir,
                        &update.file_name,
                        &update.file_url,
                        &update.file_sha1,
                    ));
                if let Err(error) = result
                    && first_error.is_none()
                {
                    first_error = Some(error.to_string());
                }
            }
            let _ = tx.send(first_error);
        });
        cx.spawn(async move |this, cx| {
            let error = rx.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                for name in &names {
                    this.instance_updating.remove(name);
                }
                this.instance_updates
                    .retain(|update| !names.contains(&update.file_name));
                if let Some(error) = error {
                    let message = format_error_text(&error);
                    this.push_sys_log(message.clone());
                    this.show_toast(message, cx);
                } else {
                    let message = t!("settings.version.setup.mods.updated").to_string();
                    this.push_sys_log(message.clone());
                    this.show_toast(message, cx);
                }
                this.refresh_detail_items();
                if let Some(id) = this.current_version_id() {
                    this.load_instance_file_details(&id, "mods", true, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn toggle_selected_mods(&mut self, cx: &mut Context<Self>) {
        let Some(mods_dir) = self.current_version_dir().map(|dir| dir.join("mods")) else {
            return;
        };
        let targets: Vec<(String, bool)> = self
            .detail_items
            .iter()
            .filter(|item| self.instance_selected.contains(&item.name))
            .map(|item| (item.name.clone(), item.enabled))
            .collect();
        if targets.is_empty() {
            return;
        }
        let enabling = targets.iter().all(|(_, enabled)| !enabled);
        let mut changed = 0u32;
        let mut failed = 0u32;
        for (name, enabled) in &targets {
            let normal = mods_dir.join(name);
            let disabled = mods_dir.join(format!("{name}.disabled"));
            let result = if enabling && !enabled {
                std::fs::rename(&disabled, &normal)
            } else if !enabling && *enabled {
                std::fs::rename(&normal, &disabled)
            } else {
                continue;
            };
            match result {
                Ok(()) => changed += 1,
                Err(error) => {
                    failed += 1;
                    self.push_sys_log(
                        t!("logs.toggleResourceFailed", error = error.to_string()).to_string(),
                    );
                }
            }
        }
        if changed > 0 {
            let key = if enabling {
                "settings.version.setup.mods.toggledEnabled"
            } else {
                "settings.version.setup.mods.toggledDisabled"
            };
            self.show_toast(t!(key, count = changed.to_string()).to_string(), cx);
        }
        if failed > 0 {
            self.show_toast(
                t!(
                    "settings.version.setup.mods.toggleFailed",
                    count = failed.to_string()
                )
                .to_string(),
                cx,
            );
        }
        self.instance_selected.clear();
        self.refresh_detail_items();
        if let Some(id) = self.current_version_id() {
            self.load_instance_file_details(&id, "mods", true, cx);
        }
        cx.notify();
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
        self.instance_batch_delete = Some((kind.to_string(), names));
        cx.notify();
    }

    pub(crate) fn confirm_instance_delete(&mut self, cx: &mut Context<Self>) {
        let Some((kind, names)) = self.instance_batch_delete.take() else {
            return;
        };
        let Some(version_dir) = self.current_version_dir() else {
            return;
        };
        self.instance_selected.clear();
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

    /// 当前版本图标来源（custom / pack / default）。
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

type AutoProgressFrame = (u32, u32, String, String);

/// 自动任务进度事件 → 页面状态；高频事件只保留最新一帧。
struct AutoProgressSink {
    slot: Arc<std::sync::Mutex<Option<AutoProgressFrame>>>,
}

impl elytra_domain::task::EventSink for AutoProgressSink {
    fn send(&self, event: &'static str, payload: serde_json::Value) {
        if event != elytra_domain::events::AUTO_TASK_PROGRESS {
            return;
        }
        let step_index = payload
            .get("step_index")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0) as u32;
        let step_total = payload
            .get("step_total")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0) as u32;
        let action = payload
            .get("action")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        let message = payload
            .get("message")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        if let Ok(mut slot) = self.slot.lock() {
            *slot = Some((step_index, step_total, action, message));
        }
    }
}

impl Shell {
    /// 导出启动脚本（离线/第三方账号；正版账号不在 GPUI 账号体系内）。
    pub(crate) fn export_launch_script(&mut self, version_id: &str, cx: &mut Context<Self>) {
        let ext = if cfg!(windows) { "bat" } else { "sh" };
        let file_name = t!(
            "settings.version.setup.export.scriptFileName",
            version = version_id,
            ext = ext
        )
        .to_string();
        let rx = cx.prompt_for_new_path(&self.game_dir, Some(&file_name));
        let version_id = version_id.to_string();
        let game_dir = self.game_dir.clone();
        let external_account = elytra_domain::auth::external::read();
        let offline_name = self
            .accounts
            .offline
            .last()
            .cloned()
            .unwrap_or_else(|| "Steve".to_string());
        download::sync(&game_dir);
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else {
                return;
            };
            let (tx, result_rx) = futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let (auth_mode, username, token, uuid, xuid) = match external_account {
                    Some(account) => (
                        "external".to_string(),
                        account.name,
                        account.access_token,
                        account.uuid,
                        String::new(),
                    ),
                    None => (
                        "offline".to_string(),
                        offline_name,
                        String::new(),
                        String::new(),
                        String::new(),
                    ),
                };
                let result = elytra_domain::util::block_on(async move {
                    let prep = elytra_domain::launcher::process::prepare_launch(
                        &version_id,
                        &auth_mode,
                        &username,
                        &token,
                        &uuid,
                        &xuid,
                    )
                    .await?;
                    let user_properties =
                        elytra_domain::launcher::skin::build_user_properties(&prep.auth);
                    let cmd = elytra_domain::launcher::args::build_launch_command(
                        &prep.java_path,
                        &prep.version_json,
                        &elytra_domain::launcher::args::LaunchRequest {
                            version_dir_name: &version_id,
                            mc_dir: &prep.mc_dir,
                            config: &prep.launcher_config,
                            auth: &prep.auth,
                            java_major_version: prep.java_major,
                            user_properties: &user_properties,
                        },
                    );
                    let script = elytra_domain::launcher::script::render_launch_script(
                        &cmd.args,
                        &prep.mc_dir,
                        &version_id,
                    );
                    std::fs::write(&path, script)
                        .map_err(|error| elytra_domain::error::CoreError::new(error.to_string()))
                })
                .map_err(|error| error.to_string());
                let _ = tx.send(result);
            });
            let result = result_rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.unknown").to_string()));
            this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        let message =
                            t!("settings.version.setup.export.scriptExported").to_string();
                        this.push_sys_log(message.clone());
                        this.show_toast(message, cx);
                    }
                    Err(error) => {
                        let message = format_error_text(&error);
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

    /// 导出整合包并在任务中心显示进度。
    pub(crate) fn export_modpack(
        &mut self,
        version_id: &str,
        format: elytra_domain::task::ModpackExportFormat,
        cx: &mut Context<Self>,
    ) {
        let ext = match format {
            elytra_domain::task::ModpackExportFormat::Mrpack => "mrpack",
            elytra_domain::task::ModpackExportFormat::Curseforge => "zip",
        };
        let file_name = format!("{version_id}.{ext}");
        let rx = cx.prompt_for_new_path(&self.game_dir, Some(&file_name));
        let version_id = version_id.to_string();
        let title = t!(
            "settings.version.setup.export.modpackTaskName",
            version = version_id
        )
        .to_string();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                this.start_modpack_export_task(
                    version_id.clone(),
                    path.display().to_string(),
                    format,
                    title.clone(),
                    cx,
                );
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn start_modpack_export_task(
        &mut self,
        version_id: String,
        save_path: String,
        format: elytra_domain::task::ModpackExportFormat,
        title: String,
        cx: &mut Context<Self>,
    ) {
        download::sync(&self.game_dir);
        let ui = DomainTaskUi::new(0, title.clone());
        match elytra_domain::task::export::spawn_modpack_export(
            sink(&ui),
            version_id,
            save_path,
            format,
        ) {
            Ok(task_id) => {
                self.register_domain_task(task_id, title, &ui, None, cx);
                self.monitor_domain_task(ui, cx);
                let message = t!("settings.version.setup.export.modpackSubmitted").to_string();
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
            Err(error) => {
                let message = format_error_text(&error.to_string());
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }
}

impl Shell {
    fn set_instance_launch_inputs(
        &mut self,
        options: &InstanceLaunchOptions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (width, height) = match options.window_size {
            WindowSize::Default => (1280, 720),
            WindowSize::Custom(width, height) => (width, height),
        };
        // 程序化写值也会触发 InputEvent::Change，屏蔽自动保存避免加载即落盘。
        self.instance_launch_syncing = true;
        self.instance_launch_title_input.update(cx, |state, cx| {
            state.set_value(options.window_title.clone(), window, cx)
        });
        self.instance_launch_width_input.update(cx, |state, cx| {
            state.set_value(width.to_string(), window, cx)
        });
        self.instance_launch_height_input.update(cx, |state, cx| {
            state.set_value(height.to_string(), window, cx)
        });
        self.instance_jvm_arg_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.instance_game_arg_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.refresh_instance_launch_mem_slider(options, cx);
        self.instance_launch_syncing = false;
    }

    /// 切换自动内存：冻结/恢复当前自动分配值，并由滑块重建反映。
    pub(crate) fn toggle_instance_launch_auto_memory(&mut self, cx: &mut Context<Self>) {
        let Some(mut draft) = self.instance_launch_draft.clone() else {
            return;
        };
        let (auto_min, auto_max) = auto_memory_range();
        if matches!(draft.memory, MemoryMode::Auto) {
            draft.memory = MemoryMode::Custom(auto_max);
            draft.min_memory = Some(auto_min);
        } else {
            draft.memory = MemoryMode::Auto;
            draft.min_memory = Some(auto_min);
        }
        self.instance_launch_draft = Some(draft.clone());
        self.instance_launch_syncing = true;
        self.refresh_instance_launch_mem_slider(&draft, cx);
        self.instance_launch_syncing = false;
        self.instance_launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    pub(crate) fn add_instance_jvm_arg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self
            .instance_jvm_arg_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if text.is_empty() {
            return;
        }
        let Some(draft) = self.instance_launch_draft.as_mut() else {
            return;
        };
        if draft.jvm_args.contains(&text) {
            return;
        }
        draft.jvm_args.push(text);
        self.instance_jvm_arg_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.instance_launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    pub(crate) fn add_instance_game_arg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self
            .instance_game_arg_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if text.is_empty() {
            return;
        }
        let Some(draft) = self.instance_launch_draft.as_mut() else {
            return;
        };
        if draft.game_args.contains(&text) {
            return;
        }
        draft.game_args.push(text);
        self.instance_game_arg_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.instance_launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    pub(crate) fn remove_instance_jvm_arg(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(draft) = self.instance_launch_draft.as_mut() else {
            return;
        };
        if index >= draft.jvm_args.len() {
            return;
        }
        draft.jvm_args.remove(index);
        self.instance_launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    pub(crate) fn remove_instance_game_arg(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(draft) = self.instance_launch_draft.as_mut() else {
            return;
        };
        if index >= draft.game_args.len() {
            return;
        }
        draft.game_args.remove(index);
        self.instance_launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    /// 按当前实例内存配置重建滑块（SliderState 的上限不可变）。
    fn refresh_instance_launch_mem_slider(
        &mut self,
        options: &InstanceLaunchOptions,
        cx: &mut Context<Self>,
    ) {
        let (auto_min, auto_max) = auto_memory_range();
        let (_, avail) = memory_info();
        let (min, max) = match options.memory {
            MemoryMode::Auto => (options.min_memory.unwrap_or(auto_min), auto_max),
            MemoryMode::Custom(max) => {
                let max = max.min(avail.max(1024));
                (
                    options
                        .min_memory
                        .unwrap_or(1024)
                        .min(max.saturating_sub(256)),
                    max,
                )
            }
        };
        let capacity = avail.max(max).max(1024) as f32;
        let slider = cx.new(|_| {
            SliderState::new()
                .max(capacity)
                .min(0.)
                .step(256.)
                .default_value((min as f32, max as f32))
        });
        let sub = cx.subscribe(&slider, |this, _, event: &SliderEvent, cx| {
            let SliderEvent::Change(value) = event else {
                return;
            };
            if this.instance_launch_syncing {
                return;
            }
            let start = ((value.start().round() as u32) / 256) * 256;
            let end = ((value.end().round() as u32) / 256) * 256;
            if let Some(draft) = this.instance_launch_draft.as_mut() {
                if matches!(draft.memory, MemoryMode::Auto) {
                    return;
                }
                draft.min_memory = Some(start.max(256));
                draft.memory = MemoryMode::Custom(end.max(start + 256));
                this.instance_launch_saved = false;
                this.schedule_instance_launch_save(cx);
            }
        });
        self.instance_launch_mem_slider = slider;
        self._subs.push(sub);
    }

    /// 实例启动选项改动后 250ms 自动落盘；连续改动只保留最后一版。
    pub(crate) fn schedule_instance_launch_save(&mut self, cx: &mut Context<Self>) {
        if self.instance_launch_syncing || self.instance_launch_draft.is_none() {
            return;
        }
        let Some(version_id) = self.current_version_id() else {
            return;
        };
        self.instance_launch_save_rev = self.instance_launch_save_rev.wrapping_add(1);
        let rev = self.instance_launch_save_rev;
        self.instance_launch_saving = true;
        self.instance_launch_saved = false;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(250))
                .await;
            this.update(cx, |this, cx| {
                if this.instance_launch_save_rev != rev {
                    return;
                }
                if this.instance_launch_draft.is_some() {
                    this.save_instance_launch(&version_id, cx);
                } else {
                    this.instance_launch_saving = false;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn load_instance_launch(
        &mut self,
        version_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.instance_launch_loaded_for.as_deref() == Some(version_id)
            && self.instance_launch_draft.is_some()
        {
            return;
        }
        let java = elytra_domain::jdk::config::read().selection;
        let mut global = InstanceLaunchOptions::from_launch_options(
            &elytra_domain::persist::launch_options(),
            java,
        );
        global.game_language = normalize_game_language(&global.game_language);
        let mut instance =
            elytra_domain::persist::instance::read_launch(&self.game_dir, version_id);
        let mut normalize_instance = false;
        if let Some(profile) = instance.as_mut() {
            let normalized = normalize_game_language(&profile.game_language);
            normalize_instance = normalized != profile.game_language;
            profile.game_language = normalized;
        }
        let effective = instance.clone().unwrap_or_else(|| global.clone());
        self.instance_launch_save_rev = self.instance_launch_save_rev.wrapping_add(1);
        self.instance_launch_saving = false;
        self.instance_launch_global = Some(global);
        self.instance_launch_draft = instance;
        self.instance_launch_loaded_for = Some(version_id.to_string());
        self.instance_launch_saved = false;
        self.set_instance_launch_inputs(&effective, window, cx);
        if normalize_instance && self.instance_launch_draft.is_some() {
            self.schedule_instance_launch_save(cx);
        }
        cx.notify();
    }

    pub(crate) fn customize_instance_launch(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(global) = self.instance_launch_global.clone() else {
            return;
        };
        self.instance_launch_draft = Some(global.clone());
        self.set_instance_launch_inputs(&global, window, cx);
        self.instance_launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    pub(crate) fn reset_instance_launch(
        &mut self,
        version_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.instance_launch_save_rev = self.instance_launch_save_rev.wrapping_add(1);
        self.instance_launch_saving = false;
        let result =
            elytra_domain::persist::instance::write_launch(&self.game_dir, version_id, None);
        match result {
            Ok(()) => {
                self.instance_launch_draft = None;
                self.instance_launch_saved = true;
                if let Some(global) = self.instance_launch_global.clone() {
                    self.set_instance_launch_inputs(&global, window, cx);
                }
            }
            Err(error) => {
                let message = format_error_text(&error.to_string());
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn save_instance_launch(&mut self, version_id: &str, cx: &mut Context<Self>) {
        let Some(mut draft) = self.instance_launch_draft.clone() else {
            return;
        };
        draft.game_language = normalize_game_language(&draft.game_language);
        draft.window_title = self
            .instance_launch_title_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if let WindowSize::Custom(width, height) = draft.window_size {
            let _ = (width, height);
            let width = self
                .instance_launch_width_input
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(1280)
                .clamp(320, 7680);
            let height = self
                .instance_launch_height_input
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(720)
                .clamp(240, 4320);
            draft.window_size = WindowSize::Custom(width, height);
        }
        if let MemoryMode::Custom(max) = draft.memory {
            draft.min_memory = Some(
                draft
                    .min_memory
                    .unwrap_or(1024)
                    .min(max.saturating_sub(256)),
            );
        }
        match elytra_domain::persist::instance::write_launch(
            &self.game_dir,
            version_id,
            Some(&draft),
        ) {
            Ok(()) => {
                self.instance_launch_draft = Some(draft);
                self.instance_launch_saved = true;
                self.instance_launch_saving = false;
                let rev = self.instance_launch_save_rev;
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(1500))
                        .await;
                    this.update(cx, |this, cx| {
                        if this.instance_launch_save_rev == rev {
                            this.instance_launch_saved = false;
                            cx.notify();
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Err(error) => {
                self.instance_launch_saved = false;
                self.instance_launch_saving = false;
                let message = format_error_text(&error.to_string());
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn load_instance_auto_tasks(
        &mut self,
        version_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let global = elytra_domain::persist::launch_options().auto_tasks;
        let instance =
            elytra_domain::persist::instance::read_auto_tasks(&self.game_dir, version_id);
        self.instance_auto_global = global.clone();
        self.instance_auto_custom = instance.is_some();
        self.instance_auto_draft = instance.unwrap_or(global);
        self.instance_auto_loaded_for = Some(version_id.to_string());
        self.instance_auto_worlds = scan_worlds(&self.game_dir.join("versions").join(version_id));
        self.instance_auto_running = None;
        self.instance_auto_progress = None;
        self.instance_auto_saved = false;
        self.rebuild_instance_auto_inputs(window, cx);
        cx.notify();
    }

    pub(crate) fn switch_instance_auto_mode(
        &mut self,
        custom: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if custom && !self.instance_auto_custom {
            self.instance_auto_draft = self.instance_auto_global.clone();
            self.rebuild_instance_auto_inputs(window, cx);
        }
        self.instance_auto_custom = custom;
        self.instance_auto_saved = false;
        cx.notify();
    }

    fn rebuild_instance_auto_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.instance_auto_cmd_inputs.clear();
        self.instance_auto_timeout_inputs.clear();
        self.instance_auto_keep_inputs.clear();
        for phase in 0..3 {
            let steps = auto_phase(&self.instance_auto_draft, phase).to_vec();
            for (index, step) in steps.iter().enumerate() {
                match &step.action {
                    elytra_domain::launcher::auto_tasks::model::AutoTaskAction::Command {
                        command,
                        timeout_secs,
                    } => {
                        let command = command.clone();
                        let timeout = timeout_secs.to_string();
                        self.instance_auto_cmd_inputs.insert(
                            (phase, index),
                            cx.new(|cx| InputState::new(window, cx).default_value(command)),
                        );
                        self.instance_auto_timeout_inputs.insert(
                            (phase, index),
                            cx.new(|cx| InputState::new(window, cx).default_value(timeout)),
                        );
                    }
                    elytra_domain::launcher::auto_tasks::model::AutoTaskAction::BackupSaves {
                        keep,
                        ..
                    } => {
                        let keep = keep.to_string();
                        self.instance_auto_keep_inputs.insert(
                            (phase, index),
                            cx.new(|cx| InputState::new(window, cx).default_value(keep)),
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    fn sync_instance_auto_inputs(&mut self, cx: &Context<Self>) {
        for phase in 0..3 {
            for index in 0..auto_phase(&self.instance_auto_draft, phase).len() {
                if let Some(input) = self.instance_auto_cmd_inputs.get(&(phase, index)) {
                    let command = input.read(cx).value().to_string();
                    let timeout = self
                        .instance_auto_timeout_inputs
                        .get(&(phase, index))
                        .and_then(|input| input.read(cx).value().trim().parse::<u32>().ok())
                        .unwrap_or(120);
                    if let Some(step) =
                        auto_phase_mut(&mut self.instance_auto_draft, phase).get_mut(index)
                        && let elytra_domain::launcher::auto_tasks::model::AutoTaskAction::Command {
                            command: current,
                            timeout_secs,
                        } = &mut step.action
                    {
                        *current = command;
                        *timeout_secs = timeout;
                    }
                }
                if let Some(input) = self.instance_auto_keep_inputs.get(&(phase, index)) {
                    let keep = input
                        .read(cx)
                        .value()
                        .trim()
                        .parse::<u32>()
                        .unwrap_or(5)
                        .clamp(1, 50);
                    if let Some(step) =
                        auto_phase_mut(&mut self.instance_auto_draft, phase).get_mut(index)
                        && let elytra_domain::launcher::auto_tasks::model::AutoTaskAction::BackupSaves {
                            keep: current,
                            ..
                        } = &mut step.action
                    {
                        *current = keep;
                    }
                }
            }
        }
    }

    pub(crate) fn set_instance_auto_backup_scope(
        &mut self,
        phase: usize,
        index: usize,
        selected: bool,
        cx: &mut Context<Self>,
    ) {
        let first_world = self.instance_auto_worlds.first().cloned();
        if let Some(step) = auto_phase_mut(&mut self.instance_auto_draft, phase).get_mut(index)
            && let elytra_domain::launcher::auto_tasks::model::AutoTaskAction::BackupSaves {
                scope,
                ..
            } = &mut step.action
        {
            *scope = if selected {
                elytra_domain::launcher::auto_tasks::model::BackupScope::Selected {
                    worlds: first_world.into_iter().collect(),
                }
            } else {
                elytra_domain::launcher::auto_tasks::model::BackupScope::All
            };
            self.instance_auto_saved = false;
        }
        cx.notify();
    }

    pub(crate) fn toggle_instance_auto_backup_world(
        &mut self,
        phase: usize,
        index: usize,
        world: &str,
        cx: &mut Context<Self>,
    ) {
        if let Some(step) = auto_phase_mut(&mut self.instance_auto_draft, phase).get_mut(index)
            && let elytra_domain::launcher::auto_tasks::model::AutoTaskAction::BackupSaves {
                scope,
                ..
            } = &mut step.action
        {
            let worlds = match scope {
                elytra_domain::launcher::auto_tasks::model::BackupScope::All => Vec::new(),
                elytra_domain::launcher::auto_tasks::model::BackupScope::Selected { worlds } => {
                    worlds.clone()
                }
            };
            let mut worlds = worlds;
            if let Some(position) = worlds.iter().position(|name| name == world) {
                worlds.remove(position);
            } else {
                worlds.push(world.to_string());
            }
            *scope = if worlds.is_empty() {
                elytra_domain::launcher::auto_tasks::model::BackupScope::All
            } else {
                elytra_domain::launcher::auto_tasks::model::BackupScope::Selected { worlds }
            };
            self.instance_auto_saved = false;
        }
        cx.notify();
    }

    pub(crate) fn add_instance_auto_step(
        &mut self,
        phase: usize,
        kind: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use elytra_domain::launcher::auto_tasks::model::{
            AutoTaskAction, AutoTaskStep, BackupScope,
        };
        self.sync_instance_auto_inputs(cx);
        let action = match kind {
            "backup_saves" => AutoTaskAction::BackupSaves {
                scope: BackupScope::All,
                keep: 5,
            },
            "record_mods" => AutoTaskAction::RecordMods,
            "pack_crash_logs" => AutoTaskAction::PackCrashLogs,
            _ => AutoTaskAction::Command {
                command: String::new(),
                timeout_secs: 120,
            },
        };
        auto_phase_mut(&mut self.instance_auto_draft, phase).push(AutoTaskStep {
            enabled: true,
            action,
        });
        self.rebuild_instance_auto_inputs(window, cx);
        self.instance_auto_saved = false;
        cx.notify();
    }

    pub(crate) fn remove_instance_auto_step(
        &mut self,
        phase: usize,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sync_instance_auto_inputs(cx);
        let steps = auto_phase_mut(&mut self.instance_auto_draft, phase);
        if index < steps.len() {
            steps.remove(index);
            self.rebuild_instance_auto_inputs(window, cx);
            self.instance_auto_saved = false;
        }
        cx.notify();
    }

    /// 立即执行某阶段：读取已持久化配置（未保存草稿不参与），后台跑完写日志。
    pub(crate) fn run_instance_auto_phase(
        &mut self,
        version_id: &str,
        phase: usize,
        cx: &mut Context<Self>,
    ) {
        use elytra_domain::launcher::auto_tasks::ctx::AutoTaskCtx;
        use elytra_domain::launcher::auto_tasks::model::AutoTaskPhase;
        if self.instance_auto_running.is_some() {
            return;
        }
        let root = self.game_dir.clone();
        let instance_dir = root.join("versions").join(version_id);
        if !instance_dir.is_dir() {
            self.push_sys_log(t!("errors.version.folderMissing").to_string());
            cx.notify();
            return;
        }
        let auto_tasks = elytra_domain::persist::instance::read_auto_tasks(&root, version_id)
            .unwrap_or_else(|| elytra_domain::persist::launch_options().auto_tasks);
        let phase_kind = match phase {
            0 => AutoTaskPhase::PreLaunch,
            1 => AutoTaskPhase::OnCrash,
            _ => AutoTaskPhase::PostExit,
        };
        let version = version_id.to_string();
        self.instance_auto_running = Some(phase);
        self.instance_auto_progress = None;
        cx.notify();
        let progress = Arc::new(std::sync::Mutex::new(None));
        let sink = AutoProgressSink {
            slot: progress.clone(),
        };
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let config_dir = elytra_domain::util::config_dir();
            let ctx = AutoTaskCtx {
                mc_dir: &root,
                game_dir: &instance_dir,
                version_id: &version,
                config_dir: &config_dir,
                exit_code: None,
                crash_report: None,
            };
            let failures = elytra_domain::launcher::auto_tasks::runner::run_auto_tasks(
                &sink,
                &ctx,
                phase_kind,
                &auto_tasks,
            );
            let result = if failures.is_empty() {
                Ok(())
            } else {
                Err(failures
                    .iter()
                    .map(|failure| {
                        format!(
                            "[{}] {}",
                            failure.action,
                            format_error_text(&failure.message)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n"))
            };
            let _ = tx.send(result);
        });
        let progress_poll = progress.clone();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(120))
                    .await;
                let latest = progress_poll.lock().ok().and_then(|mut slot| slot.take());
                let still_running = this
                    .update(cx, |this, cx| {
                        if this.instance_auto_running != Some(phase) {
                            return false;
                        }
                        if let Some(progress) = latest {
                            this.instance_auto_progress = Some(progress);
                            cx.notify();
                        }
                        true
                    })
                    .unwrap_or(false);
                if !still_running {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.unknown").to_string()));
            this.update(cx, |this, cx| {
                this.instance_auto_running = None;
                this.instance_auto_progress = None;
                match result {
                    Ok(()) => {
                        let message = t!("settings.autoTasks.runDone").to_string();
                        this.push_sys_log(message.clone());
                        this.show_toast(message, cx);
                    }
                    Err(detail) => {
                        let message =
                            t!("settings.autoTasks.runFailed", detail = detail).to_string();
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

    pub(crate) fn save_instance_auto_tasks(&mut self, version_id: &str, cx: &mut Context<Self>) {
        self.sync_instance_auto_inputs(cx);
        let tasks = self
            .instance_auto_custom
            .then_some(&self.instance_auto_draft);
        match elytra_domain::persist::instance::write_auto_tasks(&self.game_dir, version_id, tasks)
        {
            Ok(()) => {
                self.instance_auto_saved = true;
                self.show_toast(t!("settings.autoTasks.savedInstance").to_string(), cx);
            }
            Err(error) => {
                let message = format_error_text(&error.to_string());
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }
}

fn auto_phase(tasks: &AutoTasks, phase: usize) -> &[AutoTaskStep] {
    match phase {
        0 => &tasks.pre_launch,
        1 => &tasks.on_crash,
        _ => &tasks.post_exit,
    }
}

fn auto_phase_mut(tasks: &mut AutoTasks, phase: usize) -> &mut Vec<AutoTaskStep> {
    match phase {
        0 => &mut tasks.pre_launch,
        1 => &mut tasks.on_crash,
        _ => &mut tasks.post_exit,
    }
}

impl Shell {
    pub(crate) fn load_instance_upgrade(&mut self, version_id: &str, cx: &mut Context<Self>) {
        self.instance_upgrade_loading = true;
        self.instance_upgrade_error = None;
        self.instance_upgrade_report = None;
        self.instance_upgrade_disable_unknown = false;
        match elytra_domain::game::version::upgrade::upgrade_info(version_id) {
            Ok(info) => {
                self.instance_upgrade_target_mc = self
                    .install
                    .vanilla_latest_release
                    .clone()
                    .unwrap_or_else(|| info.mc_version.clone());
                self.instance_upgrade_target_loader = match info.loader.as_str() {
                    "fabric" | "forge" | "neoforge" | "quilt" => info.loader.clone(),
                    _ => "vanilla".to_string(),
                };
                self.instance_upgrade_loader_version =
                    if self.instance_upgrade_target_loader == "vanilla" {
                        String::new()
                    } else {
                        info.loader_version.clone().unwrap_or_default()
                    };
                self.instance_upgrade_info = Some(info);
            }
            Err(error) => {
                self.instance_upgrade_info = None;
                self.instance_upgrade_error = Some(format_error_text(&error.to_string()));
            }
        }
        self.instance_upgrade_loading = false;
        if self.install.vanilla_versions.is_empty() && !self.install.vanilla_loading {
            self.load_vanilla_list(cx);
        }
        let loader = self.instance_upgrade_target_loader.clone();
        let mc = self.instance_upgrade_target_mc.clone();
        if loader != "vanilla" && self.instance_upgrade_loader_versions.is_empty() && !mc.is_empty()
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
            self.instance_upgrade_loader_versions.clear();
            self.instance_upgrade_loader_version.clear();
            self.instance_upgrade_loader_loading = false;
            cx.notify();
            return;
        }
        let preferred = self
            .instance_upgrade_info
            .as_ref()
            .filter(|info| info.loader == loader)
            .and_then(|info| info.loader_version.clone())
            .unwrap_or_default();
        self.instance_upgrade_loader_loading = true;
        self.instance_upgrade_loader_versions.clear();
        self.instance_upgrade_loader_version.clear();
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
                if this.instance_upgrade_target_loader != expected_loader
                    || this.instance_upgrade_target_mc != expected_mc
                {
                    return;
                }
                this.instance_upgrade_loader_loading = false;
                match result {
                    Ok(list) => {
                        this.instance_upgrade_loader_version = if list.contains(&preferred) {
                            preferred.clone()
                        } else {
                            list.first().cloned().unwrap_or_default()
                        };
                        this.instance_upgrade_loader_versions = list;
                        this.instance_upgrade_error = None;
                    }
                    Err(error) => {
                        this.instance_upgrade_loader_versions.clear();
                        this.instance_upgrade_loader_version.clear();
                        this.instance_upgrade_error = Some(format_error_text(&error));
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
        if self.instance_upgrade_checking {
            return;
        }
        let loader = self.instance_upgrade_target_loader.clone();
        let mc = self.instance_upgrade_target_mc.clone();
        if mc.is_empty() || (loader != "vanilla" && self.instance_upgrade_loader_version.is_empty())
        {
            return;
        }
        self.instance_upgrade_checking = true;
        self.instance_upgrade_error = None;
        cx.notify();
        let mods_dir = self.game_dir.join("versions").join(version_id).join("mods");
        let loader_version =
            (loader != "vanilla").then(|| self.instance_upgrade_loader_version.clone());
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
                if this.instance_upgrade_target_loader != expected_loader
                    || this.instance_upgrade_target_mc != expected_mc
                    || (expected_loader != "vanilla"
                        && this.instance_upgrade_loader_version != expected_version)
                {
                    this.instance_upgrade_checking = false;
                    this.instance_upgrade_report = None;
                    cx.notify();
                    return;
                }
                this.instance_upgrade_checking = false;
                match result {
                    Ok(report) => {
                        this.instance_upgrade_report = Some(report);
                        this.instance_upgrade_error = None;
                    }
                    Err(error) => {
                        this.instance_upgrade_report = None;
                        this.instance_upgrade_error = Some(format_error_text(&error));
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

        if self.instance_upgrade_running {
            return;
        }
        let Some(info) = self.instance_upgrade_info.clone() else {
            return;
        };
        if info.busy || info.pending.is_some() {
            self.instance_upgrade_error =
                Some(t!("settings.version.setup.upgrade.pendingInProgress").to_string());
            cx.notify();
            return;
        }
        let target_mc = self.instance_upgrade_target_mc.clone();
        let target_loader = self.instance_upgrade_target_loader.clone();
        let target_loader_version = self.instance_upgrade_loader_version.clone();
        if target_mc.is_empty() || (target_loader != "vanilla" && target_loader_version.is_empty())
        {
            return;
        }
        let same_target = info.mc_version == target_mc
            && info.loader == target_loader
            && (target_loader == "vanilla"
                || info.loader_version.clone().unwrap_or_default() == target_loader_version);
        if same_target {
            self.instance_upgrade_error =
                Some(t!("settings.version.setup.upgrade.sameTarget").to_string());
            cx.notify();
            return;
        }
        if info.mod_count > 0 && self.instance_upgrade_report.is_none() {
            self.instance_upgrade_error =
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
            self.instance_upgrade_error =
                Some(t!("settings.version.setup.upgrade.noTargetUrl").to_string());
            cx.notify();
            return;
        };
        use elytra_domain::game::updates::UpgradeModStatus;
        let mut disable_mods = Vec::new();
        if let Some(report) = &self.instance_upgrade_report {
            disable_mods = report
                .mods
                .iter()
                .filter(|item| {
                    (self.instance_upgrade_disable_incompatible
                        && matches!(
                            item.status,
                            UpgradeModStatus::Incompatible | UpgradeModStatus::Update
                        ))
                        || (self.instance_upgrade_disable_unknown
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
        self.instance_upgrade_running = true;
        self.instance_upgrade_error = None;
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
                            this.instance_upgrade_running = false;
                            let message = format_error_text(&error.to_string());
                            this.instance_upgrade_error = Some(message.clone());
                            this.show_toast(message, cx);
                            let _ = elytra_domain::game::version::upgrade::rollback(&version_id);
                        }
                    }
                }
                Err(error) => {
                    this.instance_upgrade_running = false;
                    let message = format_error_text(&error);
                    this.instance_upgrade_error = Some(message.clone());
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
                            this.instance_upgrade_running = false;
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
                                        if this.instance_detail
                                            && let Some(current) = this.current_version_id()
                                        {
                                            this.load_instance_upgrade(&current, cx);
                                        }
                                        let message = format_error_text(&error.to_string());
                                        this.instance_upgrade_error = Some(message.clone());
                                        this.show_toast(message, cx);
                                    }
                                }
                            } else {
                                let _ =
                                    elytra_domain::game::version::upgrade::rollback(&version_id);
                                if let Some(error) = error.as_deref() {
                                    this.instance_upgrade_error = Some(format_error_text(error));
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
        if self.instance_upgrade_running {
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
                    if this.instance_detail
                        && let Some(current) = this.current_version_id()
                    {
                        this.load_instance_upgrade(&current, cx);
                    }
                    let message = format_error_text(&error);
                    this.instance_upgrade_error = Some(message.clone());
                    this.show_toast(message, cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn rollback_pending_upgrade(&mut self, version_id: &str, cx: &mut Context<Self>) {
        if self.instance_upgrade_running {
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
                    if this.instance_detail
                        && let Some(current) = this.current_version_id()
                    {
                        this.load_instance_upgrade(&current, cx);
                    }
                    let message = format_error_text(&error);
                    this.instance_upgrade_error = Some(message.clone());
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
        if self.instance_detail {
            self.refresh_detail_items();
            self.instance_upgrade_info = None;
            self.instance_launch_loaded_for = None;
            self.instance_auto_loaded_for = None;
            self.instance_log = None;
            self.load_instance_upgrade(version_id, cx);
        }
        cx.notify();
    }
}
