use super::*;

impl Shell {
    pub(crate) fn start_game(&mut self, cx: &mut Context<Self>) {
        if self.launch.is_running() {
            return;
        }
        let Some(index) = self.selected else {
            // 无实例：启动按钮本身是「下载游戏」入口。
            self.active = Nav::Download;
            self.download.tab = DownloadTab::Vanilla;
            cx.notify();
            return;
        };
        let Some(version) = self.versions.get(index).cloned() else {
            self.active = Nav::Download;
            self.download.tab = DownloadTab::Vanilla;
            cx.notify();
            return;
        };
        if let Some(task) = self.launch_block_reason(&version.id) {
            self.show_toast(t!("launch.status.blocked", task = task).to_string(), cx);
            return;
        }

        let mode = self.accounts.auth_mode;
        let offline_name = self
            .accounts
            .offline_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let validation = match mode {
            AuthMode::Offline if offline_name.is_empty() => {
                Some(t!("launch.error.usernameRequired").to_string())
            }
            AuthMode::Premium if self.accounts.ms_account.is_none() => {
                Some(t!("launch.error.premiumRequired").to_string())
            }
            AuthMode::External if self.accounts.external_accounts.is_empty() => {
                Some(t!("launch.error.externalRequired").to_string())
            }
            _ => None,
        };
        if let Some(message) = validation {
            self.show_toast(message, cx);
            return;
        }

        let options = self.build_launch_options();
        let _ = elytra_domain::persist::save_launch_options(&options);
        download::sync(&self.game_dir);
        if mode == AuthMode::Offline && !offline_name.is_empty() {
            self.accounts.offline.retain(|name| name != &offline_name);
            self.accounts.offline.push(offline_name.clone());
        }

        self.launch.alert = None;
        self.launch.phase = LaunchPhase::Running;
        self.launch.running_version = Some(version.id.clone());
        self.launch.steps = vec![
            LaunchStep {
                key: "launch.steps.java",
                status: StepStatus::Running,
            },
            LaunchStep {
                key: "launch.steps.files",
                status: StepStatus::Pending,
            },
            LaunchStep {
                key: "launch.steps.start",
                status: StepStatus::Pending,
            },
            LaunchStep {
                key: "launch.steps.window",
                status: StepStatus::Pending,
            },
        ];
        // 上一次取消标记只对那一次启动有效。
        self.launch.cancelled_labels.clear();
        self.launch.seq += 1;
        let seq = self.launch.seq;
        let generation = launch_process::begin_launch();
        self.launch.generation = generation;

        let version_id = version.id.clone();
        let version_for_events = version_id.clone();
        let (tx, rx) = unbounded::<LaunchEvent>();
        self.spawn_launch_events(seq, version_for_events, rx, cx);

        elytra_domain::util::spawn(async move {
            run_launch_task(tx, generation, version_id, mode, offline_name).await;
        });
        cx.notify();
    }

    pub(crate) fn cancel_launch(&mut self, cx: &mut Context<Self>) {
        if !self.launch.is_running() {
            return;
        }
        if let Some(version) = self.launch.running_version.clone() {
            self.launch.cancelled_labels.insert(version);
        }
        self.launch.seq += 1;
        let generation = self.launch.generation;
        self.reset_launch();
        launch_process::request_cancel(generation);
        cx.notify();
    }

    fn reset_launch(&mut self) {
        self.launch.phase = LaunchPhase::Idle;
        self.launch.steps.clear();
        self.launch.running_version = None;
    }

    fn set_launch_step(&mut self, index: usize, status: StepStatus) {
        if let Some(step) = self.launch.steps.get_mut(index) {
            step.status = status;
        }
    }

    fn spawn_launch_events(
        &mut self,
        seq: u64,
        version_id: String,
        mut rx: UnboundedReceiver<LaunchEvent>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let mut window_seen = false;
            while let Some(event) = rx.next().await {
                let keep = this
                    .update(cx, |this, cx| {
                        if this.launch.seq != seq {
                            return false;
                        }
                        this.handle_launch_event(seq, &version_id, &mut window_seen, event, cx);
                        true
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }

    fn handle_launch_event(
        &mut self,
        seq: u64,
        version_id: &str,
        window_seen: &mut bool,
        event: LaunchEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            LaunchEvent::Step { index, status } => {
                self.set_launch_step(index, status);
            }
            LaunchEvent::Notice(message) => {
                let text = format_error_text(&message);
                self.push_sys_log(text.clone());
                self.show_toast(text, cx);
            }
            LaunchEvent::Spawned { pid } => {
                self.set_launch_step(2, StepStatus::Done);
                self.push_sys_log(
                    t!(
                        "logs.gameStarted",
                        version = version_id.to_string(),
                        pid = pid.to_string()
                    )
                    .to_string(),
                );
                if !*window_seen {
                    self.set_launch_step(3, StepStatus::Running);
                    self.start_launch_timeout(seq, cx);
                }
            }
            LaunchEvent::WindowVisible => {
                *window_seen = true;
                self.set_launch_step(2, StepStatus::Done);
                self.set_launch_step(3, StepStatus::Done);
                self.launch.phase = LaunchPhase::Done;
                self.schedule_launch_reset(seq, cx);
            }
            LaunchEvent::Exited {
                code,
                report,
                cause,
            } => {
                self.set_launch_step(3, StepStatus::Done);
                self.push_sys_log(
                    t!(
                        "logs.gameExited",
                        code = code.map_or_else(|| "?".to_string(), |code| code.to_string())
                    )
                    .to_string(),
                );
                let was_running = self.launch.phase == LaunchPhase::Running;
                let cancelled = self.launch.cancelled_labels.contains(version_id);
                if !*window_seen {
                    if was_running {
                        self.launch.phase = LaunchPhase::Done;
                        let alert = if code == Some(0) {
                            self.exited_no_window_alert(version_id, 0)
                        } else {
                            self.crash_alert(version_id, code, report, cause)
                        };
                        self.launch.alert = Some(alert);
                        self.schedule_launch_reset(seq, cx);
                    } else if !cancelled && code != Some(0) {
                        // 超时等已结束面板后进程才退出：仍按崩溃提示（Tauri 全局监听语义）。
                        self.launch.alert = Some(self.crash_alert(version_id, code, report, cause));
                    }
                } else if !cancelled && code != Some(0) {
                    self.launch.alert = Some(self.crash_alert(version_id, code, report, cause));
                }
                if !cancelled
                    && code != Some(0)
                    && let Some(alert) = &self.launch.alert
                {
                    self.notify_if_unfocused(
                        t!("common.notify.gameCrashed").to_string(),
                        alert.summary.clone(),
                        cx,
                    );
                }
            }
            LaunchEvent::Failed(error) => {
                self.reset_launch();
                self.launch.alert = Some(self.launch_failure_alert(version_id, error));
            }
            LaunchEvent::AccountRefreshed(refresh) => {
                if let Some(account) = refresh.ms {
                    self.accounts.ms_account = Some(account);
                }
                if refresh.external.is_some() {
                    self.accounts.external_accounts = elytra_domain::auth::external::read_all();
                }
            }
            LaunchEvent::Cancelled => {
                self.reset_launch();
            }
        }
        cx.notify();
    }

    fn schedule_launch_reset(&mut self, seq: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1500))
                .await;
            this.update(cx, |this, cx| {
                if this.launch.seq == seq && this.launch.phase == LaunchPhase::Done {
                    this.reset_launch();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn start_launch_timeout(&mut self, seq: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(90))
                .await;
            this.update(cx, |this, cx| {
                let waiting = this.launch.seq == seq
                    && this.launch.phase == LaunchPhase::Running
                    && this
                        .launch
                        .steps
                        .get(3)
                        .is_some_and(|step| step.status == StepStatus::Running);
                if !waiting {
                    return;
                }
                let version = this.launch.running_version.clone().unwrap_or_default();
                this.set_launch_step(3, StepStatus::Done);
                this.launch.phase = LaunchPhase::Done;
                this.launch.alert = Some(this.timeout_alert(&version));
                this.schedule_launch_reset(seq, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

/// 后台启动全流程：账号刷新 → 环境/文件检查 → 进程拉起 → 窗口/退出事件。
/// 所有阻塞与网络操作都在核心 runtime 上执行，UI 只消费事件。
async fn run_launch_task(
    tx: UnboundedSender<LaunchEvent>,
    generation: u64,
    version_id: String,
    mode: AuthMode,
    offline_name: String,
) {
    let send = |tx: &UnboundedSender<LaunchEvent>, event: LaunchEvent| {
        let _ = tx.unbounded_send(event);
    };

    // ① 账号：正版静默续签；第三方刷新角色/凭证；离线保存历史用户名。
    let (auth_mode, username, uuid, access_token, xuid) = match mode {
        AuthMode::Offline => {
            if !offline_name.is_empty() {
                let name = offline_name.clone();
                let _ = elytra_domain::util::spawn_blocking(move || {
                    let _ = elytra_domain::auth::offline::save(&name);
                })
                .await;
            }
            (
                "offline",
                offline_name,
                String::new(),
                String::new(),
                String::new(),
            )
        }
        AuthMode::Premium => match elytra_domain::auth::account::ensure_valid_account().await {
            Ok(account) => {
                send(
                    &tx,
                    LaunchEvent::AccountRefreshed(Box::new(LaunchAccountRefresh {
                        ms: Some(account.clone()),
                        external: None,
                    })),
                );
                (
                    "online",
                    account.name,
                    account.uuid,
                    account.access_token,
                    account.xuid,
                )
            }
            Err(error) => {
                send(&tx, LaunchEvent::Failed(error));
                return;
            }
        },
        AuthMode::External => {
            let Some(account) = elytra_domain::auth::external::read() else {
                send(
                    &tx,
                    LaunchEvent::Failed(CoreError::keyed(
                        "errors.auth.notSignedIn",
                        t!("errors.auth.notSignedIn").to_string(),
                    )),
                );
                return;
            };
            match elytra_domain::auth::external::refresh_account(&account.api_url, &account.uuid)
                .await
            {
                Ok(fresh) => {
                    let _ = elytra_domain::auth::external::save(&fresh);
                    send(
                        &tx,
                        LaunchEvent::AccountRefreshed(Box::new(LaunchAccountRefresh {
                            ms: None,
                            external: Some(fresh.clone()),
                        })),
                    );
                    (
                        "external",
                        fresh.name,
                        fresh.uuid,
                        fresh.access_token,
                        String::new(),
                    )
                }
                Err(error) => {
                    send(&tx, LaunchEvent::Failed(error));
                    return;
                }
            }
        }
    };

    if launch_process::cancel_requested(generation) {
        send(&tx, LaunchEvent::Cancelled);
        return;
    }

    // ② 环境 + 版本 JSON + JDK 选择（全部由 elytra-core 解析）。
    let prep = match elytra_domain::launcher::process::prepare_launch(
        &version_id,
        auth_mode,
        &username,
        &access_token,
        &uuid,
        &xuid,
    )
    .await
    {
        Ok(prep) => prep,
        Err(error) => {
            send(&tx, LaunchEvent::Failed(error));
            return;
        }
    };
    if let JavaCompat::Warn(message) = compat::check(
        &prep.version_json,
        prep.java_major,
        &prep.java_path.display().to_string(),
        prep.launcher_config.disable_launch_wrapper,
    ) {
        send(&tx, LaunchEvent::Notice(message));
    }
    send(
        &tx,
        LaunchEvent::Step {
            index: 0,
            status: StepStatus::Done,
        },
    );
    send(
        &tx,
        LaunchEvent::Step {
            index: 1,
            status: StepStatus::Running,
        },
    );

    if launch_process::cancel_requested(generation) {
        send(&tx, LaunchEvent::Cancelled);
        return;
    }

    // ③ 文件完整性、natives 与资源索引。
    if let Err(error) =
        launch_process::ensure_game_ready(&prep.version_json, &prep.mc_dir, &version_id)
    {
        send(&tx, LaunchEvent::Failed(error));
        return;
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    send(
        &tx,
        LaunchEvent::Step {
            index: 1,
            status: StepStatus::Done,
        },
    );
    send(
        &tx,
        LaunchEvent::Step {
            index: 2,
            status: StepStatus::Running,
        },
    );

    // ④ 装配启动命令：离线皮肤、游戏语言、窗口/内存参数都在领域层完成。
    let mut auth = prep.auth;
    skin::apply_offline_skin(&mut auth);
    let user_properties = build_user_properties(&auth);
    env::apply_game_language(
        &prep.mc_dir.join("versions").join(&version_id),
        &prep.launcher_config.game_language,
    );
    let command = build_launch_command(
        &prep.java_path,
        &prep.version_json,
        &DomainLaunchRequest {
            version_dir_name: &version_id,
            mc_dir: &prep.mc_dir,
            config: &prep.launcher_config,
            auth: &auth,
            java_major_version: prep.java_major,
            user_properties: &user_properties,
        },
    );
    if prep.launcher_config.pre_launch_memory_optimize {
        platform::optimize_launcher_memory();
    }
    platform::apply_gpu_preference(prep.launcher_config.use_high_performance_gpu);

    if launch_process::cancel_requested(generation) {
        send(&tx, LaunchEvent::Cancelled);
        return;
    }

    // ⑤ 拉起进程：cwd 为版本隔离目录（crash-reports/logs 落在实例内），
    // 窗口可见与退出回调直接投递到 UI 事件队列。
    let version_game_dir = prep.mc_dir.join("versions").join(&version_id);
    let log_path = prep.mc_dir.join("logs").join("elytra-launch.log");
    let window_tx = tx.clone();
    let exit_tx = tx.clone();
    let spawn_result = spawn_and_watch(
        SpawnRequest {
            args: &command.args,
            game_dir: &version_game_dir,
            log_path: &log_path,
            process_priority: prep.launcher_config.process_priority,
        },
        move |_pid| {
            let _ = window_tx.unbounded_send(LaunchEvent::WindowVisible);
        },
        move |pid, code, report, cause| {
            launch_process::clear_launched(generation, pid);
            let _ = exit_tx.unbounded_send(LaunchEvent::Exited {
                code,
                report,
                cause,
            });
        },
    );
    match spawn_result {
        Ok(pid) => {
            // 取消可能落在 spawn 与登记之间：登记时即终止并如实结束本次流程。
            if launch_process::note_launched(generation, pid) {
                send(&tx, LaunchEvent::Cancelled);
                return;
            }
            send(&tx, LaunchEvent::Spawned { pid });
        }
        Err(error) => {
            send(&tx, LaunchEvent::Failed(error));
        }
    }
    drop(tx);
}
