//! 应用主体：状态、导航与页面组合。

use crate::app::install::version::InstallProgress;
use crate::app::model::community::{
    CommunityCategoryState, CommunityDetailState, CommunityDownloadState,
};
use crate::app::model::resources::ResourceItem;
use crate::app::model::versions::{VersionEntry, WorldEntry};
use crate::app::settings::Settings;
use crate::app::settings::appearance::ThemeEditor;
use crate::app::settings::online::OnlineNodeCheck;
use crate::app::settings::update::{LauncherUpdateInfo, UpdateState};
use crate::ui::components::toast::toast_stack;
use crate::ui::ds::input::{InputEvent, InputState, TextareaState};
use crate::ui::ds::slider::{SliderEvent, SliderState};
use crate::ui::motion::HoverState;
use crate::ui::skin::skin3d::render_skin_preview_animated;
use elytra_domain::game::updates::{ModUpdate, UpgradeReport};
use elytra_domain::game::version::upgrade::InstanceUpgradeInfo;
use elytra_domain::jdk::model::JdkInfo;
use elytra_domain::launcher::auto_tasks::model::AutoTasks;
use elytra_domain::launcher::model::InstanceLaunchOptions;
use gpui_kit::assets::IconName;

use crate::platform::window_state::window_corner_radii;
use gpui_kit::*;
use rust_i18n::t;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
mod account;
pub(crate) mod community_detail;
mod community_search;
pub(crate) mod init;
mod install;
mod instance_settings;
pub(crate) mod launch;
pub(crate) mod maps;
pub(crate) mod model;
pub(crate) mod online;
pub(crate) mod settings;
pub(crate) mod shell;
pub(crate) mod skin;
pub(crate) mod toast;
mod watch;
pub(crate) use install::version::InstallStep;
pub(crate) use skin::PaintPickerPart;
mod tools;
pub(crate) use shell::popups::PopupId;
pub(crate) use tools::AuxColorTarget;

use crate::ui::pages::settings::SettingsTab;

actions!(elytra, [NavigateBack, Escape]);
use crate::ui::pages::download::DownloadTab;
use crate::ui::pages::instance::{DetailTab, LaunchTab};
use crate::ui::theme::*;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SkinTool {
    Brush,
    Eraser,
    Fill,
    Picker,
    Hand,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SkinEditMode {
    Flat,
    Model,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum AuthMode {
    Premium,
    Offline,
    External,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Nav {
    Launch,
    Download,
    Tasks,
    Settings,
    Tools,
    InstanceManage,
    Skins,
}

impl Nav {
    pub(crate) fn all() -> [Nav; 4] {
        [Nav::Launch, Nav::Download, Nav::Tasks, Nav::Settings]
    }

    pub(crate) fn label(self) -> String {
        match self {
            Nav::Launch => t!("nav.launch").to_string(),
            Nav::Download => t!("nav.download").to_string(),
            Nav::Tasks => t!("nav.downloadDetail").to_string(),
            Nav::Settings => t!("nav.settings").to_string(),
            Nav::Tools => t!("tools.tabs.title").to_string(),
            Nav::InstanceManage => t!("launch.action.selectVersion").to_string(),
            Nav::Skins => t!("skin.studio.title").to_string(),
        }
    }

    pub(crate) fn is_detail(self) -> bool {
        matches!(self, Nav::Tools | Nav::InstanceManage | Nav::Skins)
    }

    pub(crate) fn icon(self) -> IconName {
        match self {
            Nav::Launch => IconName::Play,
            Nav::Download => IconName::Download,
            Nav::Tasks => IconName::ListChecks,
            Nav::Settings => IconName::Settings,
            Nav::Tools => IconName::Wrench,
            Nav::InstanceManage => IconName::LayoutGrid,
            Nav::Skins => IconName::User,
        }
    }

    pub(crate) fn min_width(self) -> f32 {
        match self {
            Nav::Launch => 94.0,
            Nav::Download => 112.0,
            Nav::Tasks => 102.0,
            Nav::Settings => 82.0,
            Nav::Tools | Nav::InstanceManage | Nav::Skins => 100.0,
        }
    }
}

/// 下载失败挂起：等待跳过/重试/取消的文件信息。
#[derive(Clone)]
pub(crate) struct WaitingTask {
    pub file_name: String,
    pub error: String,
}

/// 任务会改写的实例范围；用于阻止任务完成前启动该实例。
#[derive(Clone, Debug)]
pub(crate) struct TaskTarget {
    pub game_dir: PathBuf,
    pub scope: TaskScope,
    /// 提交任务时已存在的同作用域版本目录；终态清理只删此后新建的目录。
    pub(crate) existing_versions: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) enum TaskScope {
    Version(String),
    /// 整合包目录在解析前未知：`{净化包名}-{mc}` 与 `_{n}` 冲突后缀都算。
    VersionPrefix(String),
}

/// 版本目录名是否落在任务作用域内。
pub(crate) fn version_in_scope(scope: &TaskScope, version_id: &str) -> bool {
    match scope {
        TaskScope::Version(target) => target == version_id,
        TaskScope::VersionPrefix(prefix) => {
            version_id == prefix
                || version_id
                    .strip_prefix(prefix)
                    .is_some_and(|suffix| suffix.starts_with('-') || suffix.starts_with('_'))
        }
    }
}

impl TaskTarget {
    pub(crate) fn version(game_dir: PathBuf, version: String) -> Self {
        let scope = TaskScope::Version(version);
        let existing_versions = existing_versions(&game_dir, &scope);
        Self {
            game_dir,
            scope,
            existing_versions,
        }
    }

    pub(crate) fn version_prefix(game_dir: PathBuf, prefix: String) -> Self {
        let scope = TaskScope::VersionPrefix(prefix);
        let existing_versions = existing_versions(&game_dir, &scope);
        Self {
            game_dir,
            scope,
            existing_versions,
        }
    }

    pub(crate) fn matches(&self, game_dir: &Path, version_id: &str) -> bool {
        self.game_dir == game_dir && version_in_scope(&self.scope, version_id)
    }
}

/// 当前 `versions/` 下已存在且匹配作用域的目录名。
fn existing_versions(game_dir: &Path, scope: &TaskScope) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(game_dir.join("versions")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|id| version_in_scope(scope, id))
        .collect()
}

/// 版本下载任务（后台线程写入进度；UI 轮询刷新）。
pub(crate) struct InstallTaskState {
    pub title: String,
    pub progress: Arc<std::sync::Mutex<InstallProgress>>,
    pub cancel: Arc<std::sync::atomic::AtomicBool>,
    pub done: Arc<std::sync::atomic::AtomicBool>,
    pub error: Arc<std::sync::Mutex<Option<String>>>,
    /// 用户暂停：线程终止但卡片保留，继续时按快照/参数重跑。
    pub paused: Arc<std::sync::atomic::AtomicBool>,
    /// 失败 toast 只发一次（按任务而非列表下标）。
    pub error_notified: Arc<std::sync::atomic::AtomicBool>,
    /// 升级等复合任务不允许暂停（继续会丢失 commit 阶段）。
    pub pausable: bool,
    /// 领域 TaskManager 任务 id；领域任务才能暂停/恢复/写快照。
    pub task_id: Option<String>,
    pub waiting: Arc<std::sync::Mutex<Option<WaitingTask>>>,
    pub target: Option<TaskTarget>,
}

impl InstallTaskState {
    /// 未正常完成（运行/等待/暂停/失败）且会改写该实例时，禁止启动。
    pub(crate) fn blocks_launch(&self, game_dir: &Path, version_id: &str) -> bool {
        if self.cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return false;
        }
        let done = self.done.load(std::sync::atomic::Ordering::Relaxed);
        let paused = self.paused.load(std::sync::atomic::Ordering::Relaxed);
        let failed = self.error.lock().ok().is_some_and(|error| error.is_some());
        (!done || paused || failed)
            && self
                .target
                .as_ref()
                .is_some_and(|target| target.matches(game_dir, version_id))
    }
}

pub(crate) struct Shell {
    pub(crate) launch: launch::LaunchState,
    pub(crate) accounts: account::AccountState,
    pub(crate) tools: tools::ToolsState,
    pub(crate) skin: skin::SkinState,
    pub(crate) install: install::InstallState,
    /// 本地整合包与既有实例冲突时等待用户选择更新/新建。
    pub(crate) modpack_choice: Option<install::modpack::ModpackChoice>,
    pub(crate) interrupted_tasks: Vec<elytra_domain::task::store::InterruptedJob>,
    pub(crate) interrupted_loading: bool,
    pub(crate) toast: toast::ToastState,
    pub(crate) active: Nav,
    pub(crate) detail_tab: DetailTab,
    pub(crate) launch_tab: LaunchTab,
    pub(crate) game_dir: PathBuf,
    pub(crate) detail_items: Vec<ResourceItem>,
    pub(crate) world_entries: Vec<WorldEntry>,
    pub(crate) community_searches: Vec<CommunityCategoryState>,
    pub(crate) community_detail: Option<CommunityDetailState>,
    pub(crate) community_download: Option<CommunityDownloadState>,
    pub(crate) community_download_closing: bool,
    pub(crate) community_icons: HashMap<String, Arc<RenderImage>>,
    pub(crate) community_icon_lru: RefCell<VecDeque<String>>,
    pub(crate) community_icon_pending: HashSet<String>,
    pub(crate) instance_search: Entity<InputState>,
    pub(crate) detail_search: Entity<InputState>,
    pub(crate) instance_selected: HashSet<String>,
    pub(crate) instance_batch_delete: Option<(String, Vec<String>)>,
    pub(crate) instance_updates: Vec<ModUpdate>,
    pub(crate) instance_updates_checking: bool,
    pub(crate) instance_updates_checked: bool,
    pub(crate) instance_updates_for: Option<String>,
    pub(crate) instance_mod_tab: usize,
    pub(crate) instance_updating: HashSet<String>,
    pub(crate) instance_file_details: HashMap<String, elytra_domain::game::updates::ModFileDetail>,
    pub(crate) instance_file_details_loading: bool,
    pub(crate) instance_file_details_network_error: bool,
    pub(crate) instance_file_details_for: Option<String>,
    pub(crate) instance_file_identify_pending: HashSet<String>,
    pub(crate) instance_file_identify_failed: HashSet<String>,
    pub(crate) instance_file_detail_cache:
        HashMap<String, HashMap<String, elytra_domain::game::updates::ModFileDetail>>,
    pub(crate) instance_file_detail_complete: HashSet<String>,
    pub(crate) instance_file_detail_gen: u64,
    pub(crate) instance_server_input: Entity<InputState>,
    pub(crate) instance_port_input: Entity<InputState>,
    pub(crate) instance_server_loaded_for: Option<String>,
    pub(crate) instance_server_saved: bool,
    pub(crate) instance_server_save_gen: u64,
    pub(crate) instance_log: Option<String>,
    pub(crate) instance_log_loading: bool,
    pub(crate) instance_launch_loaded_for: Option<String>,
    pub(crate) instance_launch_global: Option<InstanceLaunchOptions>,
    pub(crate) instance_launch_draft: Option<InstanceLaunchOptions>,
    pub(crate) instance_launch_title_input: Entity<InputState>,
    pub(crate) instance_launch_width_input: Entity<InputState>,
    pub(crate) instance_launch_height_input: Entity<InputState>,
    pub(crate) instance_jvm_arg_input: Entity<InputState>,
    pub(crate) instance_game_arg_input: Entity<InputState>,
    pub(crate) instance_jvm_args_scroll: ScrollHandle,
    pub(crate) instance_game_args_scroll: ScrollHandle,
    pub(crate) instance_launch_mem_slider: Entity<SliderState>,
    pub(crate) instance_launch_saved: bool,
    pub(crate) instance_launch_saving: bool,
    pub(crate) instance_launch_syncing: bool,
    pub(crate) instance_launch_save_rev: u64,
    pub(crate) instance_auto_loaded_for: Option<String>,
    pub(crate) instance_auto_global: AutoTasks,
    pub(crate) instance_auto_draft: AutoTasks,
    pub(crate) instance_auto_custom: bool,
    pub(crate) instance_auto_cmd_inputs: HashMap<(usize, usize), Entity<InputState>>,
    pub(crate) instance_auto_timeout_inputs: HashMap<(usize, usize), Entity<InputState>>,
    pub(crate) instance_auto_keep_inputs: HashMap<(usize, usize), Entity<InputState>>,
    pub(crate) instance_auto_worlds: Vec<String>,
    pub(crate) instance_auto_running: Option<usize>,
    pub(crate) instance_auto_progress: Option<(u32, u32, String, String)>,
    pub(crate) instance_auto_saved: bool,
    pub(crate) instance_upgrade_info: Option<InstanceUpgradeInfo>,
    pub(crate) instance_upgrade_loading: bool,
    pub(crate) instance_upgrade_error: Option<String>,
    pub(crate) instance_upgrade_target_mc: String,
    pub(crate) instance_upgrade_target_loader: String,
    pub(crate) instance_upgrade_loader_version: String,
    pub(crate) instance_upgrade_loader_versions: Vec<String>,
    pub(crate) instance_upgrade_loader_loading: bool,
    pub(crate) instance_upgrade_report: Option<UpgradeReport>,
    pub(crate) instance_upgrade_checking: bool,
    pub(crate) instance_upgrade_disable_incompatible: bool,
    pub(crate) instance_upgrade_disable_unknown: bool,
    pub(crate) instance_upgrade_running: bool,
    pub(crate) instance_expanded: bool,
    pub(crate) instance_closing: bool,
    pub(crate) instance_detail: bool,
    pub(crate) dir_menu_open: bool,
    pub(crate) dir_menu_closing: bool,
    pub(crate) dir_menu_target: Option<String>,
    pub(crate) add_open: bool,
    pub(crate) add_state: Entity<InputState>,
    pub(crate) add_path: String,
    pub(crate) add_error: Option<String>,
    pub(crate) dir_error: Option<String>,
    pub(crate) rename_open: bool,
    pub(crate) game_dir_name: String,
    pub(crate) rename_target: Option<String>,
    pub(crate) version_rename_open: bool,
    pub(crate) version_rename_state: Entity<InputState>,
    pub(crate) version_rename_target: Option<String>,
    pub(crate) version_rename_error: Option<String>,
    pub(crate) version_delete_target: Option<String>,
    pub(crate) pending_delete: Option<(String, String)>,
    pub(crate) settings_tab: SettingsTab,
    pub(crate) open_select: Option<SharedString>,
    pub(crate) popup: shell::popups::PopupState,
    pub(crate) select_closing: Option<SharedString>,
    pub(crate) popup_anchor: HashMap<SharedString, Bounds<Pixels>>,
    pub(crate) popup_anchor_visible: HashMap<SharedString, bool>,
    pub(crate) select_highlight: HashMap<SharedString, usize>,
    pub(crate) auto_menu_closing: Option<usize>,
    pub(crate) cf_key_input: Entity<InputState>,
    pub(crate) dl_urls_focused: bool,
    pub(crate) threads_slider: Entity<SliderState>,
    pub(crate) speed_slider: Entity<SliderState>,
    pub(crate) dl_detail_open: bool,
    pub(crate) download_error: Option<String>,
    pub(crate) dl_detail_closing: bool,
    pub(crate) dialog_closing: Option<&'static str>,
    pub(crate) close_confirm_open: bool,
    pub(crate) close_remember: bool,
    pub(crate) allow_quit: bool,
    pub(crate) tray_available: bool,
    pub(crate) last_back: Option<std::time::Instant>,
    pub(crate) auto_cmd_inputs: HashMap<u64, Entity<InputState>>,
    pub(crate) auto_timeout_inputs: HashMap<u64, Entity<InputState>>,
    pub(crate) auto_worlds: Vec<String>,
    pub(crate) auto_add_menu: Option<usize>,
    pub(crate) auto_next_step_id: u64,
    pub(crate) tools_tab: usize,
    pub(crate) tool_prev: Option<usize>,
    pub(crate) tool_transition_gen: u64,
    pub(crate) rename_error: Option<String>,
    pub(crate) rename_state: Entity<InputState>,
    pub(crate) dl_tab: DownloadTab,
    pub(crate) dl_expanded: [bool; 4],
    pub(crate) dl_closing: Option<usize>,
    pub(crate) dl_visible: [usize; 4],
    pub(crate) download_scroll: ScrollHandle,
    pub(crate) maps: maps::MapsState,
    pub(crate) focus_handle: FocusHandle,
    pub(crate) palette: Palette,
    pub(crate) theme_kind: ThemeKind,
    pub(crate) custom_theme_id: Option<String>,
    pub(crate) theme_mode: ThemeMode,
    pub(crate) theme_editor: Option<ThemeEditor>,
    pub(crate) theme_delete_target: Option<String>,
    pub(crate) system_dark: bool,
    pub(crate) theme_anim: u64,
    pub(crate) chevron_key: u64,
    /// 窗口角半径：Server 装饰（Windows）为 0，由系统裁切；Client 装饰（Linux）跟随主题。
    pub(crate) window_corners: Corners<Pixels>,
    pub(crate) hover_states: HashMap<SharedString, HoverState>,
    pub(crate) settings: Settings,
    pub(crate) jdk_list: Vec<JdkInfo>,
    pub(crate) jdk_loading: bool,
    pub(crate) jdk_error: Option<String>,
    pub(crate) jdk_notice: Option<String>,
    pub(crate) jdk_auto: bool,
    pub(crate) jdk_selected: Option<String>,
    pub(crate) jdk_download_major: u32,
    pub(crate) online_checks: Vec<OnlineNodeCheck>,
    pub(crate) online_session: online::OnlineState,
    pub(crate) online_checking: bool,
    pub(crate) update_state: UpdateState,
    pub(crate) update_info: Option<LauncherUpdateInfo>,
    pub(crate) versions: Vec<VersionEntry>,
    pub(crate) sys_log: Vec<String>,
    pub(crate) log_text: Option<String>,
    pub(crate) log_loading: bool,
    pub(crate) selected: Option<usize>,
    pub(crate) last_action: String,
    pub(crate) _subs: Vec<Subscription>,
}

fn to_rgba_parts(color: u32) -> [u8; 4] {
    [
        (color >> 24) as u8,
        (color >> 16) as u8,
        (color >> 8) as u8,
        color as u8,
    ]
}

/// BGRA 交换（GPUI 纹理按 BGRA 解释）。
fn swap_rb(pixels: &mut [u8]) {
    for chunk in pixels.as_chunks_mut::<4>().0 {
        chunk.swap(0, 2);
    }
}

/// RGBA 像素 → GPUI 纹理（自动 BGRA 交换）。
pub(crate) fn rgba_to_render_image(
    width: u32,
    height: u32,
    mut rgba: Vec<u8>,
) -> Option<Arc<RenderImage>> {
    swap_rb(&mut rgba);
    let buffer = image::RgbaImage::from_raw(width, height, rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// 64×64 RGBA → 3D 预览图。
fn render_skin3d(
    pixels: &[u8],
    yaw: f32,
    pitch: f32,
    slim: bool,
    animation: usize,
    phase: f32,
    unit: f32,
) -> Option<Arc<RenderImage>> {
    let image = render_skin_preview_animated(pixels, yaw, pitch, unit, slim, animation, phase);
    let mut rgba = image.pixels;
    swap_rb(&mut rgba);
    let buffer = image::RgbaImage::from_raw(image.width, image.height, rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// 64×64 RGBA → 512×512 最近邻放大图像（BGRA 序）。
pub(crate) fn build_skin_image(pixels: &[u8]) -> Option<Arc<RenderImage>> {
    let mut rgba = vec![0u8; 512 * 512 * 4];
    for y in 0..512u32 {
        for x in 0..512u32 {
            let src_x = x / 8;
            let src_y = y / 8;
            let src = ((src_y * 64 + src_x) * 4) as usize;
            let dst = ((y * 512 + x) * 4) as usize;
            rgba[dst] = pixels[src + 2];
            rgba[dst + 1] = pixels[src + 1];
            rgba[dst + 2] = pixels[src];
            rgba[dst + 3] = pixels[src + 3];
        }
    }
    let buffer = image::RgbaImage::from_raw(512, 512, rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// 返回 (总内存 MB, 可用内存 MB)。
pub(crate) fn memory_info() -> (u32, u32) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        unsafe {
            if GlobalMemoryStatusEx(&mut status).is_ok() {
                let mb = |bytes: u64| (bytes / 1024 / 1024).min(u32::MAX as u64) as u32;
                return (mb(status.ullTotalPhys), mb(status.ullAvailPhys));
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut system = sysinfo::System::new();
        system.refresh_memory();
        let mb = |bytes: u64| (bytes / 1024 / 1024).min(u32::MAX as u64) as u32;
        let total = mb(system.total_memory());
        let available = mb(system.available_memory());
        if total > 0 {
            return (total, available);
        }
    }
    (16384, 8192)
}

/// 自动内存范围：从当前可用内存中取 60%（至少 2048 MB），上限不超过可用内存。
pub(crate) fn auto_memory_range() -> (u32, u32) {
    let (_, avail) = memory_info();
    if avail == 0 {
        return (1024, 4096);
    }
    let max = ((avail as f32 * 0.60) as u32).max(2048).min(avail);
    (1024, max)
}

impl Shell {
    pub(crate) fn content(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        for image in self
            .maps
            .release_hidden(self.active, self.tools_tab, self.tool_prev)
        {
            cx.drop_image(image, None);
        }
        let page = match self.active {
            Nav::Launch => self.launch_page(cx),
            Nav::Download => self.download_page(window, cx),
            Nav::Tasks => self.tasks_page(cx),
            Nav::Settings if self.theme_editor.is_some() => self.custom_theme_page(cx),
            Nav::Settings => self.settings_page(cx),
            Nav::Tools => self.tools_page(cx),
            Nav::InstanceManage => self.instance_page(window, cx),
            Nav::Skins => self.skins_page(cx),
        };
        // 详情页/子页与列表页共用同一个 Nav，用视图层级补进动画 key，
        // 让进入和退出详情同样播放切换过渡。
        let view = if self.theme_editor.is_some() {
            3
        } else if self.community_detail.is_some() {
            1
        } else if self.instance_detail {
            2
        } else {
            0
        };
        let page = self.switch_in(
            SharedString::from(format!("page-{}-{view}", self.active as u8)),
            div().flex().flex_1().min_h_0().child(page),
        );
        div().relative().flex().flex_1().min_h_0().child(page)
    }

    pub(crate) fn effective_theme_mode(&self) -> ThemeMode {
        match self.theme_mode {
            ThemeMode::System => {
                if self.system_dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                }
            }
            mode => mode,
        }
    }

    pub(crate) fn push_sys_log(&mut self, line: String) {
        self.sys_log.push(line);
        if self.sys_log.len() > 8 {
            self.sys_log.drain(..self.sys_log.len() - 8);
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.window_corners = window_corner_radii(window, px(radius::LG));
        let weak = cx.entity().downgrade();
        let back_listener = canvas(
            |_, _, _| {},
            move |_, _, window, _cx| {
                let weak_mouse = weak.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, _window, cx| {
                    if phase == DispatchPhase::Capture
                        && event.button == MouseButton::Navigate(NavigationDirection::Back)
                    {
                        let _ = weak_mouse.update(cx, |this, cx| this.navigate_back(cx));
                    }
                });
                let weak_action = weak.clone();
                window.on_action(
                    std::any::TypeId::of::<Escape>(),
                    move |_action, phase, _window, cx| {
                        if phase == DispatchPhase::Bubble {
                            let _ = weak_action.update(cx, |this, cx| this.navigate_back(cx));
                        }
                    },
                );
                // 兼容鼠标驱动把侧键映射为快捷键（Alt+Left）的情况。
                let weak_action = weak.clone();
                window.on_action(
                    std::any::TypeId::of::<NavigateBack>(),
                    move |_action, phase, _window, cx| {
                        if phase == DispatchPhase::Bubble {
                            let _ = weak_action.update(cx, |this, cx| this.navigate_back(cx));
                        }
                    },
                );
            },
        );
        div()
            .flex()
            .flex_col()
            .size_full()
            .track_focus(&self.focus_handle)
            .font_family(ui_font_family())
            .bg(rgba(self.palette.surface_page))
            .rounded_tl(self.window_corners.top_left)
            .rounded_tr(self.window_corners.top_right)
            .rounded_bl(self.window_corners.bottom_left)
            .rounded_br(self.window_corners.bottom_right)
            .overflow_hidden()
            .text_color(rgba(self.palette.text_secondary))
            .capture_any_mouse_down(|_, window, cx| {
                window.blur(cx);
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .child(back_listener.size_full()),
            )
            .child(self.titlebar(window, cx))
            .child(self.content(window, cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.close_all_menus(cx);
                    this.start_online_close(cx);
                }),
            )
            .capture_any_mouse_down(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                if event.button == MouseButton::Navigate(NavigationDirection::Back) {
                    this.navigate_back(cx);
                }
            }))
            .child(if self.rename_open {
                self.rename_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.add_open {
                self.add_dir_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.version_rename_open {
                self.version_rename_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.version_delete_target.is_some() {
                self.version_delete_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.instance_batch_delete.is_some() {
                self.instance_delete_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.pending_delete.is_some() {
                self.delete_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.close_confirm_open {
                self.quit_confirm_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.accounts.relay_confirm_open {
                self.relay_confirm_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.install.loader_open {
                self.install_loader_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(self.modpack_choice_dialog(window, cx))
            .child(if self.launch.alert.is_some() {
                self.launch_alert_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.skin.studio.model_dialog_open {
                self.studio_model_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(self.community_download_dialog(cx))
            .child(self.theme_delete_dialog(window, cx))
            .child(toast_stack(self, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::TaskTarget;
    use std::path::PathBuf;

    #[test]
    fn task_target_is_scoped_by_game_dir_and_version_shape() {
        let game = PathBuf::from("C:/game");
        let other = PathBuf::from("D:/game");
        let exact = TaskTarget::version(game.clone(), "26.3".to_string());
        assert!(exact.matches(&game, "26.3"));
        assert!(!exact.matches(&game, "26.3.1"));
        assert!(!exact.matches(&other, "26.3"));

        let prefix = TaskTarget::version_prefix(game.clone(), "Pack".to_string());
        assert!(prefix.matches(&game, "Pack-1.20.1"));
        assert!(prefix.matches(&game, "Pack-1.20.1_2"));
        assert!(!prefix.matches(&game, "Package-1.20.1"));
        assert!(!prefix.matches(&other, "Pack-1.20.1"));
    }
}
