use super::*;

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
    pub(crate) fn load_instance_auto_tasks(
        &mut self,
        version_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let global = elytra_domain::persist::launch_options().auto_tasks;
        let instance =
            elytra_domain::persist::instance::read_auto_tasks(&self.game_dir, version_id);
        self.instance.auto_global = global.clone();
        self.instance.auto_custom = instance.is_some();
        self.instance.auto_draft = instance.unwrap_or(global);
        self.instance.auto_loaded_for = Some(version_id.to_string());
        self.instance.auto_worlds = elytra_domain::launcher::auto_tasks::backup::all_worlds(
            &self.game_dir.join("versions").join(version_id),
        );
        self.instance.auto_running = None;
        self.instance.auto_progress = None;
        self.instance.auto_saved = false;
        self.rebuild_instance_auto_inputs(window, cx);
        cx.notify();
    }

    pub(crate) fn switch_instance_auto_mode(
        &mut self,
        custom: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if custom && !self.instance.auto_custom {
            self.instance.auto_draft = self.instance.auto_global.clone();
            self.rebuild_instance_auto_inputs(window, cx);
        }
        self.instance.auto_custom = custom;
        self.instance.auto_saved = false;
        cx.notify();
    }

    fn rebuild_instance_auto_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.instance.auto_cmd_inputs.clear();
        self.instance.auto_timeout_inputs.clear();
        self.instance.auto_keep_inputs.clear();
        for phase in 0..3 {
            let steps = auto_phase(&self.instance.auto_draft, phase).to_vec();
            for (index, step) in steps.iter().enumerate() {
                match &step.action {
                    elytra_domain::launcher::auto_tasks::model::AutoTaskAction::Command {
                        command,
                        timeout_secs,
                    } => {
                        let command = command.clone();
                        let timeout = timeout_secs.to_string();
                        self.instance.auto_cmd_inputs.insert(
                            (phase, index),
                            cx.new(|cx| InputState::new(window, cx).default_value(command)),
                        );
                        self.instance.auto_timeout_inputs.insert(
                            (phase, index),
                            cx.new(|cx| InputState::new(window, cx).default_value(timeout)),
                        );
                    }
                    elytra_domain::launcher::auto_tasks::model::AutoTaskAction::BackupSaves {
                        keep,
                        ..
                    } => {
                        let keep = keep.to_string();
                        self.instance.auto_keep_inputs.insert(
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
            for index in 0..auto_phase(&self.instance.auto_draft, phase).len() {
                if let Some(input) = self.instance.auto_cmd_inputs.get(&(phase, index)) {
                    let command = input.read(cx).value().to_string();
                    let timeout = self
                        .instance
                        .auto_timeout_inputs
                        .get(&(phase, index))
                        .and_then(|input| input.read(cx).value().trim().parse::<u32>().ok())
                        .unwrap_or(120);
                    if let Some(step) =
                        auto_phase_mut(&mut self.instance.auto_draft, phase).get_mut(index)
                        && let elytra_domain::launcher::auto_tasks::model::AutoTaskAction::Command {
                            command: current,
                            timeout_secs,
                        } = &mut step.action
                    {
                        *current = command;
                        *timeout_secs = timeout;
                    }
                }
                if let Some(input) = self.instance.auto_keep_inputs.get(&(phase, index)) {
                    let keep = input
                        .read(cx)
                        .value()
                        .trim()
                        .parse::<u32>()
                        .unwrap_or(5)
                        .clamp(1, 50);
                    if let Some(step) =
                        auto_phase_mut(&mut self.instance.auto_draft, phase).get_mut(index)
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
        let first_world = self.instance.auto_worlds.first().cloned();
        if let Some(step) = auto_phase_mut(&mut self.instance.auto_draft, phase).get_mut(index)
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
            self.instance.auto_saved = false;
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
        if let Some(step) = auto_phase_mut(&mut self.instance.auto_draft, phase).get_mut(index)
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
            self.instance.auto_saved = false;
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
        auto_phase_mut(&mut self.instance.auto_draft, phase).push(AutoTaskStep {
            enabled: true,
            action,
        });
        self.rebuild_instance_auto_inputs(window, cx);
        self.instance.auto_saved = false;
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
        let steps = auto_phase_mut(&mut self.instance.auto_draft, phase);
        if index < steps.len() {
            steps.remove(index);
            self.rebuild_instance_auto_inputs(window, cx);
            self.instance.auto_saved = false;
        }
        cx.notify();
    }

    pub(crate) fn run_instance_auto_phase(
        &mut self,
        version_id: &str,
        phase: usize,
        cx: &mut Context<Self>,
    ) {
        use elytra_domain::launcher::auto_tasks::ctx::AutoTaskCtx;
        use elytra_domain::launcher::auto_tasks::model::AutoTaskPhase;
        if self.instance.auto_running.is_some() {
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
        self.instance.auto_running = Some(phase);
        self.instance.auto_progress = None;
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
                        if this.instance.auto_running != Some(phase) {
                            return false;
                        }
                        if let Some(progress) = latest {
                            this.instance.auto_progress = Some(progress);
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
                this.instance.auto_running = None;
                this.instance.auto_progress = None;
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
            .instance
            .auto_custom
            .then_some(&self.instance.auto_draft);
        match elytra_domain::persist::instance::write_auto_tasks(&self.game_dir, version_id, tasks)
        {
            Ok(()) => {
                self.instance.auto_saved = true;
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
