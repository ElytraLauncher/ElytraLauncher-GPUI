//! 应用主体：状态、导航与页面组合。

use crate::core::account::accounts::OfflineAccounts;
use crate::core::config::settings::Settings;
use crate::core::game::resources::ResourceItem;
use crate::core::game::versions::{self, VersionEntry};
use crate::core::skin::avatar::steve_avatar;
use crate::ui::motion::HoverState;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::*;
use rust_i18n::t;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
mod accounts;
mod dialogs;
mod init;
mod install;
mod install_loader;
mod install_tasks;
mod launch;
mod navigation;
mod overlays;
mod preferences;
mod skin;
mod tools;

use crate::ui::pages::settings::SettingsTab;

actions!(elytra, [NavigateBack, Escape]);
use crate::ui::pages::instance::DetailTab;
use crate::ui::theme::*;

/// 探针默认游戏目录；正式化后改读配置。
pub(crate) const DEFAULT_GAME_DIR: &str = r"C:\environment\.minecraft";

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
            Nav::InstanceManage => t!("launch.action.selectVersion").to_string(),
            Nav::Skins => t!("skin.studio.title").to_string(),
        }
    }

    pub(crate) fn is_detail(self) -> bool {
        matches!(self, Nav::InstanceManage | Nav::Skins)
    }

    pub(crate) fn icon(self) -> IconName {
        match self {
            Nav::Launch => IconName::Play,
            Nav::Download => IconName::Download,
            Nav::Tasks => IconName::ListChecks,
            Nav::Settings => IconName::Settings,
            Nav::InstanceManage => IconName::LayoutGrid,
            Nav::Skins => IconName::User,
        }
    }
}

/// 版本下载任务（后台线程写入进度；UI 轮询刷新）。
pub(crate) struct InstallTaskState {
    pub title: String,
    pub version: String,
    pub progress: Arc<std::sync::Mutex<crate::core::install::version_install::InstallProgress>>,
    pub cancel: Arc<std::sync::atomic::AtomicBool>,
    pub done: Arc<std::sync::atomic::AtomicBool>,
    pub error: Arc<std::sync::Mutex<Option<String>>>,
}

pub(crate) struct Shell {
    pub(crate) launch: launch::LaunchState,
    pub(crate) accounts: accounts::AccountState,
    pub(crate) tools: tools::ToolsState,
    pub(crate) skin: skin::SkinState,
    pub(crate) install: install::InstallState,
    pub(crate) active: Nav,
    pub(crate) detail_tab: DetailTab,
    pub(crate) game_dir: PathBuf,
    pub(crate) detail_items: Vec<ResourceItem>,
    pub(crate) search_input: Entity<InputState>,
    pub(crate) instance_search: Entity<InputState>,
    pub(crate) instance_expanded: bool,
    pub(crate) instance_closing: bool,
    pub(crate) instance_detail: bool,
    pub(crate) dir_menu_open: bool,
    pub(crate) dir_menu_closing: bool,
    pub(crate) rename_open: bool,
    pub(crate) game_dir_name: String,
    pub(crate) rename_target: Option<String>,
    pub(crate) pending_delete: Option<(String, String)>,
    pub(crate) settings_tab: SettingsTab,
    pub(crate) open_select: Option<SharedString>,
    pub(crate) select_closing: Option<SharedString>,
    pub(crate) select_above: HashMap<SharedString, bool>,
    pub(crate) select_highlight: HashMap<SharedString, usize>,
    pub(crate) auto_menu_closing: Option<usize>,
    pub(crate) cf_key_input: Entity<InputState>,
    pub(crate) dl_urls_focused: bool,
    pub(crate) threads_slider: Entity<SliderState>,
    pub(crate) speed_slider: Entity<SliderState>,
    pub(crate) dl_detail_open: bool,
    pub(crate) dl_detail_closing: bool,
    pub(crate) dialog_closing: Option<&'static str>,
    pub(crate) last_back: Option<std::time::Instant>,
    pub(crate) auto_cmd_inputs: HashMap<u64, Entity<InputState>>,
    pub(crate) auto_timeout_inputs: HashMap<u64, Entity<InputState>>,
    pub(crate) auto_worlds: Vec<String>,
    pub(crate) auto_add_menu: Option<usize>,
    pub(crate) auto_next_step_id: u64,
    pub(crate) settings_tool: Option<usize>,
    pub(crate) rename_error: Option<String>,
    pub(crate) rename_state: Entity<InputState>,
    pub(crate) search_results: Vec<crate::core::community::Project>,
    pub(crate) search_error: Option<String>,
    pub(crate) searching: bool,
    pub(crate) dl_tab: usize,
    pub(crate) focus_handle: FocusHandle,
    pub(crate) palette: Palette,
    pub(crate) theme_kind: ThemeKind,
    pub(crate) theme_mode: ThemeMode,
    pub(crate) theme_anim: u64,
    pub(crate) chevron_key: u64,
    pub(crate) hover_states: HashMap<SharedString, HoverState>,
    pub(crate) settings: Settings,
    pub(crate) jdk_list: Vec<crate::core::jdk::JdkInfo>,
    pub(crate) jdk_loading: bool,
    pub(crate) jdk_error: Option<String>,
    pub(crate) jdk_notice: Option<String>,
    pub(crate) jdk_auto: bool,
    pub(crate) jdk_selected: Option<String>,
    pub(crate) jdk_download_major: u32,
    pub(crate) versions: Vec<VersionEntry>,
    pub(crate) sys_log: Vec<String>,
    pub(crate) selected: Option<usize>,
    pub(crate) last_action: String,
    pub(crate) _subs: Vec<Subscription>,
}

/// 读取默认皮肤（assets/steve.png）为 64×64 BGRA 像素缓冲。
fn load_skin_pixels() -> Vec<u8> {
    let mut buffer = vec![0u8; 64 * 64 * 4];
    if let Ok(image) = image::open("assets/steve.png") {
        let rgba = image.to_rgba8();
        for y in 0..64u32 {
            for x in 0..64u32 {
                let pixel = rgba.get_pixel(x.min(rgba.width() - 1), y.min(rgba.height() - 1));
                let offset = ((y * 64 + x) * 4) as usize;
                buffer[offset] = pixel[0];
                buffer[offset + 1] = pixel[1];
                buffer[offset + 2] = pixel[2];
                buffer[offset + 3] = pixel[3];
            }
        }
    }
    buffer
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
    for chunk in pixels.chunks_exact_mut(4) {
        chunk.swap(0, 2);
    }
}

/// 垂直翻转（GPUI 纹理行序自下而上）。
fn flip_rows(pixels: &mut [u8], width: u32, height: u32) {
    let stride = (width * 4) as usize;
    for row in 0..(height as usize / 2) {
        let top = row * stride;
        let bottom = (height as usize - 1 - row) * stride;
        for offset in 0..stride {
            pixels.swap(top + offset, bottom + offset);
        }
    }
}

/// 64×64 RGBA → 3D 预览图。
fn render_skin3d(pixels: &[u8], yaw: f32, pitch: f32, slim: bool) -> Option<Arc<RenderImage>> {
    let image = crate::core::skin::skin3d::render_skin_preview(pixels, yaw, pitch, 8.0, slim);
    let mut rgba = image.pixels;
    swap_rb(&mut rgba);
    let buffer = image::RgbaImage::from_raw(image.width, image.height, rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// 64×64 RGBA → 皮肤卡片缩略图（3D 侧视）。
fn render_skin_sheet(pixels: &[u8]) -> Arc<RenderImage> {
    let image = crate::core::skin::skin3d::render_skin(pixels, -0.38, 0.06, 4.0, false);
    let mut rgba = image.pixels;
    swap_rb(&mut rgba);
    let buffer = image::RgbaImage::from_raw(image.width, image.height, rgba).unwrap();
    Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]))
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
        let page = match self.active {
            Nav::Launch => self.launch_page(cx),
            Nav::Download => self.download_page(window, cx),
            Nav::Tasks => self.tasks_page(cx),
            Nav::Settings => self.settings_page(cx),
            Nav::InstanceManage => self.instance_page(cx),
            Nav::Skins => self.skins_page(cx),
        };
        let page = div().flex().flex_1().min_h_0().child(page);
        div()
            .relative()
            .flex()
            .flex_1()
            .min_h_0()
            .child(page.with_animation(
                SharedString::from(format!("page-{}", self.active as u8)),
                Animation::new(motion::NORMAL).with_easing(motion::ease),
                |el, delta| el.opacity(delta),
            ))
    }

    pub(crate) fn push_sys_log(&mut self, line: String) {
        self.sys_log.push(line);
        if self.sys_log.len() > 8 {
            self.sys_log.drain(..self.sys_log.len() - 8);
        }
    }

    pub(crate) fn section_title(&self, text: impl Into<SharedString>) -> impl IntoElement {
        div()
            .text_size(px(16.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgba(self.palette.text_primary))
            .child(text.into())
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .rounded(px(radius::LG))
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
            .child(self.titlebar(cx))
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
            .child(if self.pending_delete.is_some() {
                self.delete_dialog(window, cx)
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
    }
}
