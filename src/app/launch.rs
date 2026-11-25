use super::*;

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
        let mem_capacity = if mem_auto {
            auto_max.max(1024) as f32
        } else {
            avail_mb.max(settings.launch.mem_mb).max(1024) as f32
        };
        let mem_slider = cx.new(|_| {
            SliderState::new()
                .max(mem_capacity)
                .min(256.)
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
        let Some(jdk) = self.jdk_list.first() else {
            self.push_sys_log(t!("logs.javaMissing").to_string());
            cx.notify();
            return;
        };
        let java = std::path::PathBuf::from(&jdk.path)
            .join("bin")
            .join(if cfg!(windows) { "java.exe" } else { "java" });
        let external_account = self
            .settings
            .external
            .active
            .and_then(|index| self.settings.external.accounts.get(index))
            .cloned();
        let (username, uuid, access_token, user_type) = match external_account {
            Some(account) => (
                account.username.clone(),
                account.uuid.clone(),
                account.access_token.clone(),
                "mojang".to_string(),
            ),
            None => {
                let name = self
                    .accounts
                    .offline
                    .last()
                    .cloned()
                    .unwrap_or_else(|| "Player".to_string());
                (
                    name.clone(),
                    crate::core::game::launch::offline_uuid(&name),
                    "0".to_string(),
                    "legacy".to_string(),
                )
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
        let request = crate::core::game::launch::LaunchRequest {
            game_dir: self.game_dir.clone(),
            version_id: version.id.clone(),
            java,
            username: username.clone(),
            uuid,
            access_token,
            user_type,
            jvm_args: self.launch.jvm_args.clone(),
            game_args: self.launch.game_args.clone(),
            window_w: self.settings.launch.win_w,
            window_h: self.settings.launch.win_h,
            max_memory_mb: max_mem,
            min_memory_mb: min_mem,
            gc_args: crate::core::game::launch::gc_args(&self.settings.launch.gc),
            window_title: Some(self.settings.launch.window_title.clone()),
            game_lang: self.settings.launch.game_lang.clone(),
        };
        match crate::core::game::launch::build_command(&request) {
            Ok(command) => {
                let (tx, rx) = futures::channel::oneshot::channel();
                match crate::core::game::launch::spawn_game(
                    command,
                    &self.game_dir,
                    &self.settings.launch.priority,
                    move |code| {
                        let _ = tx.send(code);
                    },
                ) {
                    Ok(pid) => {
                        self.launch.running = true;
                        self.launch.pid = Some(pid);
                        self.push_sys_log(
                            t!("logs.gameStarted", version = version.id.clone()).to_string(),
                        );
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
                    Err(error) => self.push_sys_log(error),
                }
            }
            Err(error) => self.push_sys_log(error),
        }
        cx.notify();
    }
}
