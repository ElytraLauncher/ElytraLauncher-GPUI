use super::super::*;

impl Shell {
    pub(super) fn spawn_launch_events(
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
}
