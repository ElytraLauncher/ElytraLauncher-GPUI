use super::super::*;

/// 后台启动全流程：账号刷新 → 环境/文件检查 → 进程拉起 → 窗口/退出事件。
/// 所有阻塞与网络操作都在核心 runtime 上执行，UI 只消费事件。
pub(super) async fn run_launch_task(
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
