use crate::app::model::{resources, versions};
use crate::app::settings::download;
use crate::app::settings::jdk;
use crate::app::settings::{AutoTaskAction, AutoTaskStep, BackupScope};
use crate::app::*;
use crate::ui::format::format_error_text;
use crate::ui::pages::instance::{DetailTab, LaunchTab};
use elytra_domain::game::version::watch;

impl Shell {
    pub(crate) fn set_game_dir(&mut self, path: PathBuf) {
        let path = elytra_domain::util::resolve_game_dir(&path);
        let path_text = path.display().to_string();
        let previous = self
            .selected
            .and_then(|index| self.versions.get(index))
            .map(|version| version.id.clone());
        self.settings.ensure_dir(&path_text);
        self.settings.activate_dir(&path_text);
        self.settings.save();
        self.instance.game_dir_name = self
            .settings
            .dir_name_of(&path_text)
            .unwrap_or_default()
            .to_string();
        self.game_dir = path;
        // 领域层的 minecraft_dir 必须跟随，否则 rename/delete/repair 会作用到旧目录。
        download::sync(&self.game_dir);
        watch::retarget();
        self.versions = versions::scan_versions(&self.game_dir);
        self.selected = previous
            .and_then(|id| self.versions.iter().position(|version| version.id == id))
            .or((!self.versions.is_empty()).then_some(0));
        self.ensure_launch_tab_for_selection();
        self.refresh_launch_items();
    }

    /// 当前版本不支持所选资源 tab（如原版没有 Mod）时退回存档。
    pub(crate) fn ensure_launch_tab_for_selection(&mut self) {
        let available = self
            .selected
            .and_then(|index| self.versions.get(index))
            .map(LaunchTab::available)
            .unwrap_or_else(|| vec![LaunchTab::Saves]);
        if !available.contains(&self.launch_tab) {
            self.launch_tab = LaunchTab::Saves;
        }
    }

    pub(crate) fn add_jvm_arg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self
            .launch
            .jvm_args_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if text.is_empty() || self.launch.jvm_args.contains(&text) {
            return;
        }
        self.launch.jvm_args.push(text);
        self.launch
            .jvm_args_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.persist_args();
        cx.notify();
    }

    pub(crate) fn add_game_arg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self
            .launch
            .game_args_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if text.is_empty() || self.launch.game_args.contains(&text) {
            return;
        }
        self.launch.game_args.push(text);
        self.launch
            .game_args_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.persist_args();
        cx.notify();
    }

    pub(crate) fn remove_jvm_arg(&mut self, index: usize) {
        if index < self.launch.jvm_args.len() {
            self.launch.jvm_args.remove(index);
            self.persist_args();
        }
    }

    pub(crate) fn remove_game_arg(&mut self, index: usize) {
        if index < self.launch.game_args.len() {
            self.launch.game_args.remove(index);
            self.persist_args();
        }
    }

    fn persist_args(&mut self) {
        self.settings.launch.jvm_args = self.launch.jvm_args.join("\n");
        self.settings.launch.game_args = self.launch.game_args.join("\n");
        self.settings.save();
    }

    pub(crate) fn sync_launch_inputs(&mut self, cx: &mut Context<Self>) {
        self.settings.launch.window_title = self.launch.title_input.read(cx).value().to_string();
        if let Ok(value) = self
            .launch
            .width_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
        {
            self.settings.launch.win_w = value;
        }
        if let Ok(value) = self
            .launch
            .height_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
        {
            self.settings.launch.win_h = value;
        }
        self.settings.save();
        cx.notify();
    }

    pub(crate) fn current_version_dir(&self) -> Option<PathBuf> {
        let version = self.selected.and_then(|index| self.versions.get(index))?;
        Some(self.game_dir.join("versions").join(&version.id))
    }

    /// 自动内存估算基准：优先当前实例目录（按实例 Mod 数），无实例时退回游戏目录。
    pub(crate) fn memory_base_dir(&self) -> PathBuf {
        self.current_version_dir()
            .unwrap_or_else(|| self.game_dir.clone())
    }

    pub(crate) fn delete_resource(&mut self, kind: &str, name: &str, cx: &mut Context<Self>) {
        let Some(version_dir) = self.current_version_dir() else {
            return;
        };
        let kind = kind.to_string();
        let name = name.to_string();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = if kind == "mods" {
                elytra_domain::game::updates::delete_mod_file(&version_dir.join("mods"), &name)
                    .map_err(|error| format_error_text(&error.to_string()))
            } else {
                elytra_domain::util::block_on(elytra_domain::game::updates::delete_resource_entry(
                    &version_dir,
                    &kind,
                    &name,
                ))
                .map_err(|error| format_error_text(&error.to_string()))
            };
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let Ok(result) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                if let Err(error) = result {
                    this.push_sys_log(t!("logs.deleteResourceFailed", error = error).to_string());
                }
                this.refresh_detail_items();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn refresh_launch_items(&mut self) {
        watch::set_focus(
            self.selected
                .and_then(|index| self.versions.get(index))
                .map(|version| version.id.clone()),
        );
        self.ensure_launch_tab_for_selection();
        let Some(dir) = self.current_version_dir() else {
            self.instance.detail_items.clear();
            self.instance.world_entries.clear();
            return;
        };
        if self.launch_tab == LaunchTab::Saves {
            self.instance.detail_items.clear();
            self.instance.world_entries = versions::scan_world_entries(&dir);
        } else {
            self.instance.world_entries.clear();
            self.instance.detail_items =
                resources::scan_resources(&dir, self.launch_tab.dir_name());
        }
    }

    pub(crate) fn refresh_detail_items(&mut self) {
        watch::set_focus(
            self.selected
                .and_then(|index| self.versions.get(index))
                .map(|version| version.id.clone()),
        );
        self.instance.selected_versions.clear();
        let Some(dir) = self.current_version_dir() else {
            self.instance.detail_items.clear();
            self.instance.world_entries.clear();
            return;
        };
        if self.instance.detail_tab == DetailTab::Saves {
            self.instance.detail_items.clear();
            self.instance.world_entries = versions::scan_world_entries(&dir);
        } else {
            self.instance.world_entries.clear();
            self.instance.detail_items =
                resources::scan_resources(&dir, self.instance.detail_tab.dir_name());
        }
    }

    pub(crate) fn add_auto_step(
        &mut self,
        phase: usize,
        kind: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = self.settings_ui.auto_next_step_id;
        self.settings_ui.auto_next_step_id += 1;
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
        if matches!(&action, AutoTaskAction::Command { .. }) {
            self.settings_ui
                .auto_cmd_inputs
                .insert(id, cx.new(|cx| InputState::new(window, cx)));
            self.settings_ui.auto_timeout_inputs.insert(
                id,
                cx.new(|cx| InputState::new(window, cx).default_value("120")),
            );
        }
        self.settings
            .auto_tasks
            .phase_mut(phase)
            .push(AutoTaskStep {
                id,
                enabled: true,
                action,
            });
        self.settings.save();
        cx.notify();
    }

    pub(crate) fn remove_auto_step(&mut self, phase: usize, index: usize, cx: &mut Context<Self>) {
        let removed = {
            let steps = self.settings.auto_tasks.phase_mut(phase);
            if index >= steps.len() {
                return;
            }
            steps.remove(index)
        };
        self.settings_ui.auto_cmd_inputs.remove(&removed.id);
        self.settings_ui.auto_timeout_inputs.remove(&removed.id);
        self.settings.save();
        cx.notify();
    }

    /// 把各命令输入框的值写回任务配置并落盘。
    pub(crate) fn save_auto_tasks(&mut self, cx: &mut Context<Self>) {
        let commands: HashMap<u64, String> = self
            .settings_ui
            .auto_cmd_inputs
            .iter()
            .map(|(id, input)| (*id, input.read(cx).value().to_string()))
            .collect();
        let timeouts: HashMap<u64, u32> = self
            .settings_ui
            .auto_timeout_inputs
            .iter()
            .map(|(id, input)| (*id, input.read(cx).value().trim().parse().unwrap_or(120)))
            .collect();
        for phase in 0..3 {
            for step in self.settings.auto_tasks.phase_mut(phase).iter_mut() {
                if let AutoTaskAction::Command {
                    command,
                    timeout_secs,
                } = &mut step.action
                {
                    if let Some(value) = commands.get(&step.id) {
                        *command = value.clone();
                    }
                    if let Some(value) = timeouts.get(&step.id) {
                        *timeout_secs = *value;
                    }
                }
            }
        }
        self.settings.save();
        self.push_sys_log(t!("settings.autoTasks.savedGlobal").to_string());
        self.show_toast(t!("settings.autoTasks.savedGlobal").to_string(), cx);
        cx.notify();
    }

    /// 刷新 JDK 列表：后台扫描，空结果保留旧缓存。
    pub(crate) fn refresh_jdks(&mut self, cx: &mut Context<Self>) {
        if self.jdk.loading {
            return;
        }
        self.jdk.loading = true;
        self.jdk.error = None;
        self.jdk.notice = None;
        cx.notify();
        let game_dir = self.game_dir.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = jdk::auto_scan(Some(&game_dir.join("runtime")));
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let list = rx.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                this.jdk.loading = false;
                if list.is_empty() {
                    this.jdk.error = Some(t!("settings.jdk.empty").to_string());
                } else {
                    this.jdk.list = list;
                    this.jdk.error = None;
                    this.sync_jdk_cache();
                    if !this.jdk.auto {
                        let path = this.jdk.selected.clone();
                        let found = path
                            .as_deref()
                            .and_then(|path| this.jdk.list.iter().find(|jdk| jdk.path == path));
                        if found.is_none() {
                            this.jdk.auto = true;
                            this.jdk.selected = None;
                            this.settings.jdk.auto = true;
                            this.settings.jdk.path = None;
                            this.settings.save();
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 选系统文件夹扫描 JDK，结果并入列表。
    pub(crate) fn scan_custom_jdk_dir(&mut self, cx: &mut Context<Self>) {
        if self.jdk.loading {
            return;
        }
        self.jdk.loading = true;
        self.jdk.error = None;
        self.jdk.notice = None;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = jdk::pick_folder().map(|path| {
                let text = path.to_string_lossy().into_owned();
                let scanned = jdk::scan_custom_dir(&text);
                (text, scanned)
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let selected = rx.await.ok().flatten();
            this.update(cx, |this, cx| {
                this.jdk.loading = false;
                match selected {
                    None => {}
                    Some((text, Ok(scanned))) => {
                        if scanned.is_empty() {
                            this.jdk.error =
                                Some(t!("settings.jdk.noneInDir", dir = text).to_string());
                        } else {
                            this.jdk.list = scanned;
                            this.jdk.error = None;
                            this.sync_jdk_cache();
                            if !this.jdk.auto {
                                let path = this.jdk.selected.clone();
                                let found = path.as_deref().and_then(|path| {
                                    this.jdk.list.iter().find(|jdk| jdk.path == path)
                                });
                                if found.is_none() {
                                    this.jdk.auto = true;
                                    this.jdk.selected = None;
                                    this.settings.jdk.auto = true;
                                    this.settings.jdk.path = None;
                                    this.settings.save();
                                }
                            }
                            this.push_sys_log(
                                t!(
                                    "settings.jdk.scanDone",
                                    count = this.jdk.list.len().to_string()
                                )
                                .to_string(),
                            );
                        }
                    }
                    Some((_, Err(error))) => this.jdk.error = Some(error),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn select_jdk_auto(&mut self) {
        self.jdk.auto = true;
        self.jdk.selected = None;
        self.settings.jdk.auto = true;
        self.settings.jdk.path = None;
        self.settings.save();
        let _ = elytra_domain::jdk::config::save(&elytra_domain::jdk::model::JdkOptions {
            selection: elytra_domain::jdk::model::JdkSelection::Auto,
        });
    }

    pub(crate) fn select_jdk(&mut self, info: jdk::JdkInfo) {
        self.jdk.auto = false;
        self.jdk.selected = Some(info.path.clone());
        self.settings.jdk.auto = false;
        self.settings.jdk.path = Some(info.path.clone());
        self.settings.save();
        let _ = elytra_domain::jdk::config::save(&elytra_domain::jdk::model::JdkOptions {
            selection: elytra_domain::jdk::model::JdkSelection::Manual { path: info.path },
        });
    }

    pub(crate) fn sync_jdk_cache(&mut self) {
        self.settings.jdk.scanned = self.jdk.list.clone();
        self.settings.save();
        let _ = elytra_domain::jdk::config::save_cache(&elytra_domain::jdk::model::JdkScanCache {
            jdks: self.jdk.list.clone(),
        });
    }

    /// 按当前可用内存重建内存滑块（SliderState 的上限不可变，只能重建）。
    pub(crate) fn refresh_mem_slider(&mut self, cx: &mut Context<Self>) {
        let (_, avail) = memory_info();
        let auto = self.settings.launch.mem_mode == "Auto";
        let (min, max) = if auto {
            auto_memory_range(&self.memory_base_dir())
        } else {
            (
                self.settings.launch.min_mem.unwrap_or(1024),
                self.settings.launch.mem_mb.min(avail.max(1024)),
            )
        };
        let capacity = avail.max(max).max(1024);
        self.launch.mem_slider = cx.new(|_| {
            SliderState::new()
                .max(capacity as f32)
                .min(0.)
                .step(256.)
                .default_value((min as f32, max as f32))
        });
        self._subs.push(cx.subscribe(
            &self.launch.mem_slider,
            |this, _state, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    let (_, avail) = memory_info();
                    let start = ((value.start().round() as u32) / 256) * 256;
                    let end = ((value.end().round() as u32) / 256) * 256;
                    this.settings.launch.min_mem = Some(start.max(256));
                    this.settings.launch.mem_mb = end.max(start + 256).min(avail.max(start + 256));
                    this.settings.launch.mem_mode = "Custom".into();
                    this.settings.save();
                    cx.notify();
                }
            },
        ));
    }
}
