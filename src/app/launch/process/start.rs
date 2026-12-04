use super::super::*;
use super::task::run_launch_task;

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

    pub(super) fn reset_launch(&mut self) {
        self.launch.phase = LaunchPhase::Idle;
        self.launch.steps.clear();
        self.launch.running_version = None;
    }

    pub(super) fn set_launch_step(&mut self, index: usize, status: StepStatus) {
        if let Some(step) = self.launch.steps.get_mut(index) {
            step.status = status;
        }
    }
}
