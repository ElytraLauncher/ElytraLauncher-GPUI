use super::*;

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
        self.instance.launch_syncing = true;
        self.instance.launch_title_input.update(cx, |state, cx| {
            state.set_value(options.window_title.clone(), window, cx)
        });
        self.instance.launch_width_input.update(cx, |state, cx| {
            state.set_value(width.to_string(), window, cx)
        });
        self.instance.launch_height_input.update(cx, |state, cx| {
            state.set_value(height.to_string(), window, cx)
        });
        self.instance
            .jvm_arg_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.instance
            .game_arg_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.refresh_instance_launch_mem_slider(options, cx);
        self.instance.launch_syncing = false;
    }

    pub(crate) fn toggle_instance_launch_auto_memory(&mut self, cx: &mut Context<Self>) {
        let Some(mut draft) = self.instance.launch_draft.clone() else {
            return;
        };
        let (auto_min, auto_max) = auto_memory_range(&self.memory_base_dir());
        if matches!(draft.memory, MemoryMode::Auto) {
            draft.memory = MemoryMode::Custom(auto_max);
            draft.min_memory = Some(auto_min);
        } else {
            draft.memory = MemoryMode::Auto;
            draft.min_memory = Some(auto_min);
        }
        self.instance.launch_draft = Some(draft.clone());
        self.instance.launch_syncing = true;
        self.refresh_instance_launch_mem_slider(&draft, cx);
        self.instance.launch_syncing = false;
        self.instance.launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    pub(crate) fn add_instance_jvm_arg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self
            .instance
            .jvm_arg_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if text.is_empty() {
            return;
        }
        let Some(draft) = self.instance.launch_draft.as_mut() else {
            return;
        };
        if draft.jvm_args.contains(&text) {
            return;
        }
        draft.jvm_args.push(text);
        self.instance
            .jvm_arg_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.instance.launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    pub(crate) fn add_instance_game_arg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self
            .instance
            .game_arg_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if text.is_empty() {
            return;
        }
        let Some(draft) = self.instance.launch_draft.as_mut() else {
            return;
        };
        if draft.game_args.contains(&text) {
            return;
        }
        draft.game_args.push(text);
        self.instance
            .game_arg_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.instance.launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    pub(crate) fn remove_instance_jvm_arg(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(draft) = self.instance.launch_draft.as_mut() else {
            return;
        };
        if index >= draft.jvm_args.len() {
            return;
        }
        draft.jvm_args.remove(index);
        self.instance.launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    pub(crate) fn remove_instance_game_arg(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(draft) = self.instance.launch_draft.as_mut() else {
            return;
        };
        if index >= draft.game_args.len() {
            return;
        }
        draft.game_args.remove(index);
        self.instance.launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    fn refresh_instance_launch_mem_slider(
        &mut self,
        options: &InstanceLaunchOptions,
        cx: &mut Context<Self>,
    ) {
        let (auto_min, auto_max) = auto_memory_range(&self.memory_base_dir());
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
            if this.instance.launch_syncing {
                return;
            }
            let start = ((value.start().round() as u32) / 256) * 256;
            let end = ((value.end().round() as u32) / 256) * 256;
            if let Some(draft) = this.instance.launch_draft.as_mut() {
                if matches!(draft.memory, MemoryMode::Auto) {
                    return;
                }
                draft.min_memory = Some(start.max(256));
                draft.memory = MemoryMode::Custom(end.max(start + 256));
                this.instance.launch_saved = false;
                this.schedule_instance_launch_save(cx);
            }
        });
        self.instance.launch_mem_slider = slider;
        self._subs.push(sub);
    }

    pub(crate) fn schedule_instance_launch_save(&mut self, cx: &mut Context<Self>) {
        if self.instance.launch_syncing || self.instance.launch_draft.is_none() {
            return;
        }
        let Some(version_id) = self.current_version_id() else {
            return;
        };
        self.instance.launch_save_rev = self.instance.launch_save_rev.wrapping_add(1);
        let rev = self.instance.launch_save_rev;
        self.instance.launch_saving = true;
        self.instance.launch_saved = false;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(250))
                .await;
            this.update(cx, |this, cx| {
                if this.instance.launch_save_rev != rev {
                    return;
                }
                if this.instance.launch_draft.is_some() {
                    this.save_instance_launch(&version_id, cx);
                } else {
                    this.instance.launch_saving = false;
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
        if self.instance.launch_loaded_for.as_deref() == Some(version_id)
            && self.instance.launch_draft.is_some()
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
        self.instance.launch_save_rev = self.instance.launch_save_rev.wrapping_add(1);
        self.instance.launch_saving = false;
        self.instance.launch_global = Some(global);
        self.instance.launch_draft = instance;
        self.instance.launch_loaded_for = Some(version_id.to_string());
        self.instance.launch_saved = false;
        self.set_instance_launch_inputs(&effective, window, cx);
        if normalize_instance && self.instance.launch_draft.is_some() {
            self.schedule_instance_launch_save(cx);
        }
        cx.notify();
    }

    pub(crate) fn customize_instance_launch(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(global) = self.instance.launch_global.clone() else {
            return;
        };
        self.instance.launch_draft = Some(global.clone());
        self.set_instance_launch_inputs(&global, window, cx);
        self.instance.launch_saved = false;
        self.schedule_instance_launch_save(cx);
        cx.notify();
    }

    pub(crate) fn reset_instance_launch(
        &mut self,
        version_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.instance.launch_save_rev = self.instance.launch_save_rev.wrapping_add(1);
        self.instance.launch_saving = false;
        let result =
            elytra_domain::persist::instance::write_launch(&self.game_dir, version_id, None);
        match result {
            Ok(()) => {
                self.instance.launch_draft = None;
                self.instance.launch_saved = true;
                if let Some(global) = self.instance.launch_global.clone() {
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
        let Some(mut draft) = self.instance.launch_draft.clone() else {
            return;
        };
        draft.game_language = normalize_game_language(&draft.game_language);
        draft.window_title = self
            .instance
            .launch_title_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if let WindowSize::Custom(width, height) = draft.window_size {
            let _ = (width, height);
            let width = self
                .instance
                .launch_width_input
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(1280)
                .clamp(320, 7680);
            let height = self
                .instance
                .launch_height_input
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
                self.instance.launch_draft = Some(draft);
                self.instance.launch_saved = true;
                self.instance.launch_saving = false;
                let rev = self.instance.launch_save_rev;
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(1500))
                        .await;
                    this.update(cx, |this, cx| {
                        if this.instance.launch_save_rev == rev {
                            this.instance.launch_saved = false;
                            cx.notify();
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Err(error) => {
                self.instance.launch_saved = false;
                self.instance.launch_saving = false;
                let message = format_error_text(&error.to_string());
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }
}
