use super::*;
use crate::app::settings::download;
use crate::tools::minecraft_languages_data;
use elytra_domain::constants;
use elytra_domain::jdk::model::{JdkOptions, JdkScanCache, JdkSelection};
use elytra_domain::launcher::args::{LaunchRequest as DomainLaunchRequest, build_launch_command};
use elytra_domain::launcher::model::{
    GcType, LaunchOptions, MemoryMode, ProcessPriority, WindowSize,
};
use elytra_domain::launcher::process::{SpawnRequest, spawn_and_watch};
use elytra_domain::launcher::skin::build_user_properties;

/// 启动页与启动参数状态。
pub(crate) struct LaunchState {
    pub(crate) title_input: Entity<InputState>,
    pub(crate) jvm_args_input: Entity<InputState>,
    pub(crate) game_args_input: Entity<InputState>,
    pub(crate) jvm_args: Vec<String>,
    pub(crate) game_args: Vec<String>,
    pub(crate) jvm_args_scroll: ScrollHandle,
    pub(crate) game_args_scroll: ScrollHandle,
    pub(crate) width_input: Entity<InputState>,
    pub(crate) height_input: Entity<InputState>,
    pub(crate) mem_slider: Entity<SliderState>,
    pub(crate) running: bool,
    pub(crate) pid: Option<u32>,
}

impl LaunchState {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Shell>, settings: &Settings) -> Self {
        let title_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.launch.window_title.clone())
                .placeholder(t!("settings.launch.windowTitlePlaceholder").to_string())
        });
        let jvm_args_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.jdk.jvmArgsPlaceholder").to_string())
        });
        let game_args_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.jdk.gameArgsPlaceholder").to_string())
        });
        let jvm_args = settings
            .launch
            .jvm_args
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_string)
            .collect();
        let game_args = settings
            .launch
            .game_args
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_string)
            .collect();
        let width_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.launch.win_w.to_string())
                .placeholder(t!("settings.launch.width").to_string())
        });
        let height_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.launch.win_h.to_string())
                .placeholder(t!("settings.launch.height").to_string())
        });
        let (auto_min, auto_max) = auto_memory_range();
        let (_, avail_mb) = memory_info();
        let mem_auto = settings.launch.mem_mode == "Auto";
        let mem_range = if mem_auto {
            (auto_min as f32, auto_max as f32)
        } else {
            (
                settings.launch.min_mem.unwrap_or(1024) as f32,
                settings.launch.mem_mb as f32,
            )
        };
        let mem_capacity = avail_mb.max(settings.launch.mem_mb).max(1024) as f32;
        let mem_slider = cx.new(|_| {
            SliderState::new()
                .max(mem_capacity)
                .min(0.)
                .step(256.)
                .default_value(mem_range)
        });
        Self {
            title_input,
            jvm_args_input,
            game_args_input,
            jvm_args,
            game_args,
            jvm_args_scroll: ScrollHandle::new(),
            game_args_scroll: ScrollHandle::new(),
            width_input,
            height_input,
            mem_slider,
            running: false,
            pid: None,
        }
    }
}

impl Shell {
    pub(crate) fn start_game(&mut self, cx: &mut Context<Self>) {
        if self.launch.running {
            return;
        }
        let Some(version) = self
            .selected
            .and_then(|index| self.versions.get(index))
            .cloned()
        else {
            self.push_sys_log(t!("launch.status.noVersion").to_string());
            cx.notify();
            return;
        };
        let Some(jdk) = self.jdk_list.first().cloned() else {
            self.push_sys_log(t!("logs.javaMissing").to_string());
            cx.notify();
            return;
        };

        let external_account = elytra_domain::auth::external::read();
        let (auth_mode, username, uuid, access_token) = match external_account {
            Some(account) => (
                "external".to_string(),
                account.name.clone(),
                account.uuid.clone(),
                account.access_token.clone(),
            ),
            None => {
                let name = self
                    .accounts
                    .offline
                    .last()
                    .cloned()
                    .unwrap_or_else(|| "Player".to_string());
                ("offline".to_string(), name, String::new(), String::new())
            }
        };

        let (auto_min, auto_max) = auto_memory_range();
        let (max_mem, min_mem) = if self.settings.launch.mem_mode == "Auto" {
            (auto_max, auto_min)
        } else {
            (
                self.settings.launch.mem_mb,
                self.settings.launch.min_mem.unwrap_or(1024),
            )
        };
        let gc = self.settings.launch.gc.as_str();
        let (gc_type, extra_gc_args) = match gc {
            "TunedG1Gc" | "tuned_g1" | "Auto" => (GcType::TunedG1Gc, Vec::new()),
            "StandardG1Gc" | "standard_g1" | "g1" => (GcType::StandardG1Gc, Vec::new()),
            "PreferZgc" | "prefer_zgc" | "zgc" => (GcType::PreferZgc, Vec::new()),
            "PreferGenerationalZgc" | "prefer_gen_zgc" | "generation_zgc" => {
                (GcType::PreferGenerationalZgc, Vec::new())
            }
            "parallel" => (GcType::Custom, vec!["-XX:+UseParallelGC".to_string()]),
            "serial" => (GcType::Custom, vec!["-XX:+UseSerialGC".to_string()]),
            _ => (GcType::Custom, Vec::new()),
        };
        let mut jvm_args = self.launch.jvm_args.clone();
        jvm_args.extend(extra_gc_args);
        let game_language =
            minecraft_languages_data::normalize_game_language(&self.settings.launch.game_lang);
        let options = LaunchOptions {
            memory: if self.settings.launch.mem_mode == "Auto" {
                MemoryMode::Auto
            } else {
                MemoryMode::Custom(max_mem)
            },
            min_memory: Some(min_mem),
            window_title: self.settings.launch.window_title.clone(),
            process_priority: match self.settings.launch.priority.as_str() {
                "low" => ProcessPriority::Low,
                "high" => ProcessPriority::High,
                "realtime" => ProcessPriority::RealTime,
                _ => ProcessPriority::Normal,
            },
            window_size: if self.settings.launch.win_mode == "Default" {
                WindowSize::Default
            } else {
                WindowSize::Custom(self.settings.launch.win_w, self.settings.launch.win_h)
            },
            disable_launch_wrapper: self.settings.launch.disable_wrapper,
            disable_lwjgl_unsafe_agent: self.settings.launch.disable_agent,
            pre_launch_memory_optimize: self.settings.launch.mem_optimize,
            use_high_performance_gpu: self.settings.launch.high_gpu,
            game_language,
            verify_ssl: self.settings.launch.verify_ssl,
            jvm_args,
            game_args: self.launch.game_args.clone(),
            gc_type,
            ..Default::default()
        };
        let _ = elytra_domain::persist::save_launch_options(&options);
        let _ = elytra_domain::persist::save(
            constants::SECT_JDK,
            &JdkOptions {
                selection: JdkSelection::Manual {
                    path: jdk.path.clone(),
                },
            },
        );
        let _ = elytra_domain::persist::save(
            constants::SECT_JDK_SCANNED,
            &JdkScanCache {
                jdks: self.jdk_list.clone(),
            },
        );
        download::sync(&self.game_dir);

        let prep =
            match elytra_domain::util::block_on(elytra_domain::launcher::process::prepare_launch(
                &version.id,
                &auth_mode,
                &username,
                &access_token,
                &uuid,
                "",
            )) {
                Ok(prep) => prep,
                Err(error) => {
                    self.push_sys_log(error.to_string());
                    cx.notify();
                    return;
                }
            };
        let user_properties = build_user_properties(&prep.auth);
        let command = build_launch_command(
            &prep.java_path,
            &prep.version_json,
            &DomainLaunchRequest {
                version_dir_name: &version.id,
                mc_dir: &prep.mc_dir,
                config: &prep.launcher_config,
                auth: &prep.auth,
                java_major_version: prep.java_major,
                user_properties: &user_properties,
            },
        );
        let log_path = prep.mc_dir.join("logs").join("elytra-launch.log");
        let (tx, rx) = futures::channel::oneshot::channel();
        let priority = prep.launcher_config.process_priority;
        match spawn_and_watch(
            SpawnRequest {
                args: &command.args,
                game_dir: &prep.mc_dir,
                log_path: &log_path,
                process_priority: priority,
            },
            |_| {},
            move |_pid, code, _crash, _diagnosis| {
                let _ = tx.send(code.unwrap_or(-1));
            },
        ) {
            Ok(pid) => {
                self.launch.running = true;
                self.launch.pid = Some(pid);
                self.push_sys_log(t!("logs.gameStarted", version = version.id.clone()).to_string());
                cx.spawn(async move |this, cx| {
                    let code = rx.await.unwrap_or(-1);
                    this.update(cx, |this, cx| {
                        this.launch.running = false;
                        this.launch.pid = None;
                        this.push_sys_log(
                            t!("logs.gameExited", code = code.to_string()).to_string(),
                        );
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Err(error) => self.push_sys_log(error.to_string()),
        }
        cx.notify();
    }
}
