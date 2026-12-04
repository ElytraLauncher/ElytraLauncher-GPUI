//! 启动流程：参数构建、进程事件与失败提示。

pub(crate) mod memory;

use super::*;

mod alerts;
mod options;
mod process;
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
