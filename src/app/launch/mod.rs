//! 启动流程：参数构建、进程事件与失败提示。

pub(crate) mod memory;

use super::*;
use crate::app::settings::{download, to_domain_auto_tasks};
use crate::mc::minecraft_languages_data;
use crate::ui::format::format_error_text;
use elytra_domain::error::CoreError;
use elytra_domain::jdk::model::JdkInfo;
use elytra_domain::launcher::args::{LaunchRequest as DomainLaunchRequest, build_launch_command};
use elytra_domain::launcher::compat::{self, JavaCompat};
use elytra_domain::launcher::env;
use elytra_domain::launcher::model::{
    GcType, LaunchOptions, MemoryMode, ProcessPriority, WindowSize,
};
use elytra_domain::launcher::platform;
use elytra_domain::launcher::process::{self as launch_process, SpawnRequest, spawn_and_watch};
use elytra_domain::launcher::skin::{self, build_user_properties};
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use std::time::Duration;

/// 启动面板阶段：空闲 / 启动中 / 窗口已出现（短暂停留后回到空闲）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LaunchPhase {
    Idle,
    Running,
    Done,
}

/// 启动步骤状态（与 Tauri 的 StepStatus 对齐）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StepStatus {
    Pending,
    Running,
    Done,
}

pub(crate) struct LaunchStep {
    pub(crate) key: &'static str,
    pub(crate) status: StepStatus,
}

/// 启动失败弹窗里的动作；执行时再查当前账号/JDK 列表。
#[derive(Clone)]
pub(crate) enum LaunchAlertAction {
    OpenPath(PathBuf),
    OpenVersionFolder(String),
    OpenJavaSettings,
    OpenLoginSettings,
    RepairVersion(String),
    DownloadJava(u32),
    UseJdk(String),
    StartMsLogin,
    OpenTaskCenter,
}

#[derive(Clone)]
pub(crate) struct LaunchAlertActionSpec {
    pub(crate) label: String,
    pub(crate) primary: bool,
    pub(crate) action: LaunchAlertAction,
}

#[derive(Clone)]
pub(crate) struct LaunchAlert {
    pub(crate) title: String,
    /// 弹窗正文第一行（可读结论）。
    pub(crate) summary: String,
    /// 弹窗正文的排查细节；为空时只显示 summary。
    pub(crate) detail: String,
    /// “复制”按钮写入剪贴板的完整技术文本。
    pub(crate) copy: String,
    pub(crate) actions: Vec<LaunchAlertActionSpec>,
}

/// 后台启动流程发回 UI 的事件。窗口可见/进程退出由 `spawn_and_watch` 回调投递。
enum LaunchEvent {
    Step {
        index: usize,
        status: StepStatus,
    },
    Notice(String),
    Spawned {
        pid: u32,
    },
    WindowVisible,
    Exited {
        code: Option<i32>,
        report: Option<String>,
        cause: Option<String>,
    },
    Failed(CoreError),
    AccountRefreshed(Box<LaunchAccountRefresh>),
    Cancelled,
}

struct LaunchAccountRefresh {
    ms: Option<elytra_domain::auth::model::MsAccount>,
    external: Option<elytra_domain::auth::external::ExternalAccount>,
}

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
    pub(crate) phase: LaunchPhase,
    pub(crate) steps: Vec<LaunchStep>,
    pub(crate) running_version: Option<String>,
    /// 启动代际：取消与进程登记都绑定这一代。
    pub(crate) generation: u64,
    /// UI 侧代际：取消/新启动自增，作废在飞异步流程的落点。
    pub(crate) seq: u64,
    /// 启动取消后到达的非零退出不按崩溃提示。
    pub(crate) cancelled_labels: HashSet<String>,
    pub(crate) alert: Option<LaunchAlert>,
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
            phase: LaunchPhase::Idle,
            steps: Vec::new(),
            running_version: None,
            generation: 0,
            seq: 0,
            cancelled_labels: HashSet::new(),
            alert: None,
        }
    }

    pub(crate) fn is_running(&self) -> bool {
        self.phase == LaunchPhase::Running
    }
}

impl Shell {
    /// 组装并保存全局启动选项；进程相关参数由领域层从同一份配置读取。
    fn build_launch_options(&self) -> LaunchOptions {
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
        LaunchOptions {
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
            game_language: minecraft_languages_data::normalize_game_language(
                &self.settings.launch.game_lang,
            ),
            verify_ssl: self.settings.launch.verify_ssl,
            jvm_args,
            game_args: self.launch.game_args.clone(),
            gc_type,
            auto_tasks: to_domain_auto_tasks(&self.settings.auto_tasks),
            ..Default::default()
        }
    }

    /// 正在改写该实例的任务标题；任务完成前禁止启动，避免读到半成品。
    pub(crate) fn launch_block_reason(&self, version_id: &str) -> Option<String> {
        self.install
            .tasks
            .iter()
            .find(|task| task.blocks_launch(&self.game_dir, version_id))
            .map(|task| task.title.clone())
    }

    pub(crate) fn start_game(&mut self, cx: &mut Context<Self>) {
        if self.launch.is_running() {
            return;
        }
        let Some(index) = self.selected else {
            // 无实例：启动按钮本身是「下载游戏」入口。
            self.active = Nav::Download;
            self.dl_tab = DownloadTab::Vanilla;
            cx.notify();
            return;
        };
        let Some(version) = self.versions.get(index).cloned() else {
            self.active = Nav::Download;
            self.dl_tab = DownloadTab::Vanilla;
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

    pub(crate) fn close_launch_alert(&mut self, cx: &mut Context<Self>) {
        if self.launch.alert.take().is_some() {
            cx.notify();
        }
    }

    /// 微软登录失败弹窗：可读结论 + 原始技术细节 + 重新登录。
    pub(crate) fn show_login_alert(&mut self, error: String, cx: &mut Context<Self>) {
        let summary = format_error_text(&error);
        let detail = CoreError::from_legacy(&error)
            .detail()
            .unwrap_or_default()
            .to_string();
        self.launch.alert = Some(LaunchAlert {
            title: t!("launch.alert.loginFailed").to_string(),
            summary,
            detail,
            copy: error,
            actions: vec![alert_action(
                t!("launch.alert.relogin").to_string(),
                true,
                LaunchAlertAction::StartMsLogin,
            )],
        });
        cx.notify();
    }

    pub(crate) fn run_launch_alert_action(
        &mut self,
        action: LaunchAlertAction,
        cx: &mut Context<Self>,
    ) {
        match action {
            LaunchAlertAction::OpenPath(path) => {
                cx.open_with_system(&path);
            }
            LaunchAlertAction::OpenVersionFolder(version) => {
                let path = self.game_dir.join("versions").join(version);
                let _ = std::fs::create_dir_all(&path);
                cx.open_with_system(&path);
            }
            LaunchAlertAction::OpenJavaSettings => {
                self.active = Nav::Settings;
                self.settings_tab = SettingsTab::Launch;
            }
            LaunchAlertAction::OpenLoginSettings => {
                self.active = Nav::Settings;
                self.settings_tab = SettingsTab::External;
            }
            LaunchAlertAction::RepairVersion(version) => {
                self.repair_version(&version, cx);
            }
            LaunchAlertAction::DownloadJava(major) => {
                self.start_jdk_install(major, cx);
            }
            LaunchAlertAction::UseJdk(path) => {
                if let Some(info) = self.jdk_list.iter().find(|jdk| jdk.path == path).cloned() {
                    let version = info.version.clone();
                    self.select_jdk(info);
                    self.show_toast(
                        t!("launch.alert.javaSelected", version = version).to_string(),
                        cx,
                    );
                    self.start_game(cx);
                }
            }
            LaunchAlertAction::StartMsLogin => {
                self.start_ms_login(cx);
            }
            LaunchAlertAction::OpenTaskCenter => {
                self.active = Nav::Tasks;
                self.instance_detail = false;
            }
        }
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

    /// 启动失败弹窗：标题/动作按错误 key 分类，正文保留原始技术文本供复制。
    fn launch_failure_alert(&self, version: &str, error: CoreError) -> LaunchAlert {
        let raw = error.to_string();
        let summary = format_error_text(&raw);
        let detail = error.detail().unwrap_or_default().to_string();
        let key = error.key().unwrap_or_default().to_string();
        let version = version.to_string();
        let mut actions: Vec<LaunchAlertActionSpec> = Vec::new();
        let title;

        if key.starts_with("errors.auth") || key.starts_with("errors.login") {
            title = t!("launch.alert.loginFailed").to_string();
            match self.accounts.auth_mode {
                AuthMode::Premium => actions.push(alert_action(
                    t!("launch.alert.relogin").to_string(),
                    true,
                    LaunchAlertAction::StartMsLogin,
                )),
                AuthMode::External => actions.push(alert_action(
                    t!("launch.alert.openLoginSettings").to_string(),
                    true,
                    LaunchAlertAction::OpenLoginSettings,
                )),
                AuthMode::Offline => {}
            }
        } else if key == "errors.launch.filesIncomplete" || key == "errors.launch.missing_files" {
            title = t!("launch.alert.filesIncomplete").to_string();
            if !version.is_empty() {
                actions.push(alert_action(
                    t!("launch.alert.repairFiles").to_string(),
                    true,
                    LaunchAlertAction::RepairVersion(version.clone()),
                ));
                actions.push(alert_action(
                    t!("launch.alert.openVersionFolder").to_string(),
                    false,
                    LaunchAlertAction::OpenVersionFolder(version.clone()),
                ));
            }
        } else if key == "errors.launch.mod_mixin" {
            title = t!("launch.alert.modIncompatible").to_string();
            if !version.is_empty() {
                actions.push(alert_action(
                    t!("launch.alert.openVersionFolder").to_string(),
                    true,
                    LaunchAlertAction::OpenVersionFolder(version.clone()),
                ));
            }
        } else if key.starts_with("errors.launch.jdk")
            || key.starts_with("errors.jdk")
            || key == "errors.launch.env"
        {
            title = t!("launch.alert.launchFailed").to_string();
            let exact = key == "errors.jdk.legacy_java";
            let required = error
                .params()
                .iter()
                .find(|(name, _)| name == "required" || name == "need")
                .and_then(|(_, value)| value.parse::<u32>().ok())
                .unwrap_or(if exact { 8 } else { 0 });
            let installed = self.find_installed_jdk(required, exact);
            if let Some(jdk) = installed {
                actions.push(alert_action(
                    t!("launch.alert.useJava", version = jdk.version.clone()).to_string(),
                    true,
                    LaunchAlertAction::UseJdk(jdk.path),
                ));
            } else if required > 0 {
                actions.push(alert_action(
                    t!("launch.alert.downloadJava", major = required.to_string()).to_string(),
                    true,
                    LaunchAlertAction::DownloadJava(required),
                ));
            }
            actions.push(alert_action(
                t!("launch.alert.openJavaSettings").to_string(),
                actions.is_empty(),
                LaunchAlertAction::OpenJavaSettings,
            ));
        } else {
            title = t!("launch.alert.launchFailed").to_string();
            if !version.is_empty() {
                actions.push(alert_action(
                    t!("launch.alert.openVersionFolder").to_string(),
                    true,
                    LaunchAlertAction::OpenVersionFolder(version.clone()),
                ));
            }
        }

        LaunchAlert {
            title,
            summary,
            detail,
            copy: raw,
            actions,
        }
    }

    fn crash_alert(
        &self,
        version: &str,
        code: Option<i32>,
        report: Option<String>,
        cause: Option<String>,
    ) -> LaunchAlert {
        let cause_text = cause.unwrap_or_default();
        let cause_error = CoreError::from_legacy(&cause_text);
        let cause_key = cause_error.key().unwrap_or_default().to_string();
        let cause_summary = if cause_text.is_empty() {
            t!("launch.error.causeUnknown").to_string()
        } else {
            format_error_text(&cause_text)
        };
        let code_text = code.map_or_else(|| "?".to_string(), |code| code.to_string());
        let summary = match failing_mixin_mod(&cause_text) {
            Some(module) => t!(
                "launch.error.crashedWithMod",
                code = code_text,
                module = module
            )
            .to_string(),
            None => t!(
                "launch.error.crashed",
                code = code_text,
                cause = cause_summary
            )
            .to_string(),
        };
        let mut detail = vec![
            summary.clone(),
            t!("launch.error.detailVersion", version = version.to_string()).to_string(),
        ];
        if let Some(extra) = cause_error.detail() {
            detail.push(extra.to_string());
        } else if !cause_text.is_empty() {
            detail.push(cause_text.clone());
        }
        detail.push(t!("launch.error.detailLog").to_string());
        if let Some(report) = &report {
            detail.push(t!("launch.error.detailReport", report = report.clone()).to_string());
        }
        let detail = detail.join("\n");
        let title = if cause_key == "errors.launch.mod_mixin" {
            t!("launch.alert.modIncompatible").to_string()
        } else if cause_key == "errors.launch.missing_files" {
            t!("launch.alert.filesIncomplete").to_string()
        } else {
            t!("launch.alert.launchFailed").to_string()
        };
        let mut actions = Vec::new();
        if let Some(report) = report {
            actions.push(alert_action(
                t!("launch.alert.openCrashReport").to_string(),
                true,
                LaunchAlertAction::OpenPath(PathBuf::from(report)),
            ));
            actions.push(alert_action(
                t!("launch.alert.openVersionFolder").to_string(),
                false,
                LaunchAlertAction::OpenVersionFolder(version.to_string()),
            ));
        } else {
            actions.push(alert_action(
                t!("launch.alert.openVersionFolder").to_string(),
                true,
                LaunchAlertAction::OpenVersionFolder(version.to_string()),
            ));
        }
        LaunchAlert {
            title,
            summary,
            detail: detail.clone(),
            copy: detail,
            actions,
        }
    }

    fn exited_no_window_alert(&self, version: &str, code: i32) -> LaunchAlert {
        let message = t!(
            "launch.error.exitedNoWindow",
            code = code.to_string(),
            version = version.to_string()
        )
        .to_string();
        let summary = first_line(&message);
        LaunchAlert {
            title: t!("launch.alert.launchFailed").to_string(),
            summary,
            detail: message.clone(),
            copy: message,
            actions: vec![alert_action(
                t!("launch.alert.openVersionFolder").to_string(),
                true,
                LaunchAlertAction::OpenVersionFolder(version.to_string()),
            )],
        }
    }

    fn timeout_alert(&self, version: &str) -> LaunchAlert {
        let message = t!("launch.error.windowTimeout", version = version.to_string()).to_string();
        let summary = first_line(&message);
        LaunchAlert {
            title: t!("launch.alert.launchFailed").to_string(),
            summary,
            detail: message.clone(),
            copy: message,
            actions: vec![alert_action(
                t!("launch.alert.openVersionFolder").to_string(),
                true,
                LaunchAlertAction::OpenVersionFolder(version.to_string()),
            )],
        }
    }

    fn find_installed_jdk(&self, required: u32, exact: bool) -> Option<JdkInfo> {
        let candidates = self.jdk_list.iter().filter_map(|jdk| {
            elytra_domain::util::parse_java_major(&jdk.version).map(|major| (jdk.clone(), major))
        });
        if exact {
            return candidates
                .filter(|(_, major)| *major == required)
                .map(|(jdk, _)| jdk)
                .next();
        }
        if required > 0 {
            return candidates
                .filter(|(_, major)| *major >= required)
                .min_by_key(|(_, major)| *major)
                .map(|(jdk, _)| jdk);
        }
        candidates
            .max_by_key(|(_, major)| *major)
            .map(|(jdk, _)| jdk)
    }
}

fn alert_action(label: String, primary: bool, action: LaunchAlertAction) -> LaunchAlertActionSpec {
    LaunchAlertActionSpec {
        label,
        primary,
        action,
    }
}

/// 弹窗正文首行（Tauri 的 summary 语义）。
fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().to_string()
}

/// 从 Mixin fatal 行提取失败 Mod id；显示时首字母大写。
fn failing_mixin_mod(cause: &str) -> Option<String> {
    let start = cause.find("Mixin apply for mod ")? + "Mixin apply for mod ".len();
    let raw: String = cause[start..]
        .split_whitespace()
        .next()?
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .collect();
    let mut chars = raw.chars();
    let first = chars.next()?.to_uppercase().collect::<String>();
    Some(format!("{first}{}", chars.as_str()))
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
