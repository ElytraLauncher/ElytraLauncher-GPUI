//! 应用主体：状态、导航与页面组合。

use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::*;
use rust_i18n::t;

use crate::core::accounts::OfflineAccounts;
use crate::core::avatar::steve_avatar;
use crate::core::resources::ResourceItem;
use crate::core::settings::Settings;
use crate::core::versions::{self, VersionEntry};
use crate::ui::motion::HoverState;
mod dialogs;

use crate::ui::pages::settings::SettingsTab;

actions!(elytra, [NavigateBack]);
use crate::ui::theme::*;
use crate::ui::version::DetailTab;

/// 探针默认游戏目录；正式化后改读配置。
pub(crate) const DEFAULT_GAME_DIR: &str = r"C:\environment\.minecraft";

#[derive(Clone, Copy, PartialEq, Eq)]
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
        }
    }

    pub(crate) fn is_detail(self) -> bool {
        matches!(self, Nav::InstanceManage)
    }

    pub(crate) fn icon(self) -> IconName {
        match self {
            Nav::Launch => IconName::Play,
            Nav::Download => IconName::Download,
            Nav::Tasks => IconName::ListChecks,
            Nav::Settings => IconName::Settings,
            Nav::InstanceManage => IconName::LayoutGrid,
        }
    }
}

pub(crate) struct Shell {
    pub(crate) active: Nav,
    pub(crate) detail_tab: DetailTab,
    pub(crate) game_dir: PathBuf,
    pub(crate) detail_items: Vec<ResourceItem>,
    pub(crate) search_input: Entity<InputState>,
    pub(crate) instance_search: Entity<InputState>,
    pub(crate) instance_expanded: bool,
    pub(crate) instance_closing: bool,
    pub(crate) instance_detail: bool,
    pub(crate) instance_nav_forward: bool,
    pub(crate) dir_menu_open: bool,
    pub(crate) dir_menu_closing: bool,
    pub(crate) rename_open: bool,
    pub(crate) game_dir_name: String,
    pub(crate) rename_target: Option<String>,
    pub(crate) pending_delete: Option<(String, String)>,
    pub(crate) settings_tab: SettingsTab,
    pub(crate) open_select: Option<SharedString>,
    pub(crate) select_closing: Option<SharedString>,
    pub(crate) auto_menu_closing: Option<usize>,
    pub(crate) launch_title_input: Entity<InputState>,
    pub(crate) jvm_args_input: Entity<InputState>,
    pub(crate) game_args_input: Entity<InputState>,
    pub(crate) jvm_args: Vec<String>,
    pub(crate) game_args: Vec<String>,
    pub(crate) jvm_args_scroll: ScrollHandle,
    pub(crate) game_args_scroll: ScrollHandle,
    pub(crate) win_w_input: Entity<InputState>,
    pub(crate) win_h_input: Entity<InputState>,
    pub(crate) ext_user_input: Entity<InputState>,
    pub(crate) ext_pass_input: Entity<InputState>,
    pub(crate) preset_label_input: Entity<InputState>,
    pub(crate) preset_value_input: Entity<InputState>,
    pub(crate) cf_key_input: Entity<InputState>,
    pub(crate) online_node_input: Entity<InputState>,
    pub(crate) online_broadcast_input: Entity<InputState>,
    pub(crate) online_nickname_input: Entity<InputState>,
    pub(crate) online_room_input: Entity<InputState>,
    pub(crate) online_expanded: bool,
    pub(crate) online_closing: bool,
    pub(crate) dl_urls_focused: bool,
    pub(crate) tool_status_input: Entity<InputState>,
    pub(crate) motd_input: Entity<TextareaState>,
    pub(crate) motd_text: String,
    pub(crate) tool_dl_urls_input: Entity<TextareaState>,
    pub(crate) tool_dl_dir_input: Entity<InputState>,
    pub(crate) tool_dl_max_files: u32,
    pub(crate) tool_dl_files_input: Entity<InputState>,
    pub(crate) tool_dl_segments_input: Entity<InputState>,
    pub(crate) tool_dl_segments: u32,
    pub(crate) give_version: usize,
    pub(crate) give_item: Option<usize>,
    pub(crate) give_item_query: Entity<InputState>,
    pub(crate) give_item_open: bool,
    pub(crate) give_item_closing: bool,
    pub(crate) give_name: Entity<InputState>,
    pub(crate) give_lore: Entity<TextareaState>,
    pub(crate) give_color: String,
    pub(crate) give_hex: Entity<InputState>,
    pub(crate) give_unbreakable: bool,
    pub(crate) give_hide_tooltip: bool,
    pub(crate) give_enchant_id: Option<String>,
    pub(crate) give_enchant_level: Entity<InputState>,
    pub(crate) give_enchantments: Vec<(String, u32)>,
    pub(crate) give_attribute_id: Option<String>,
    pub(crate) give_attribute_amount: Entity<InputState>,
    pub(crate) give_attributes: Vec<(String, f32)>,
    pub(crate) give_raw_modern: Entity<TextareaState>,
    pub(crate) give_raw_legacy: Entity<TextareaState>,
    pub(crate) entity_version: usize,
    pub(crate) entity_id: Option<usize>,
    pub(crate) entity_query: Entity<InputState>,
    pub(crate) entity_open: bool,
    pub(crate) entity_closing: bool,
    pub(crate) entity_flags: [bool; 6],
    pub(crate) entity_name: Entity<InputState>,
    pub(crate) entity_health: Entity<InputState>,
    pub(crate) entity_era_modern: bool,
    pub(crate) entity_profession: Option<usize>,
    pub(crate) entity_vtype: Option<usize>,
    pub(crate) entity_level: Entity<InputState>,
    pub(crate) entity_trades: Vec<crate::core::nbt::VillagerTrade>,
    pub(crate) entity_buy: Entity<InputState>,
    pub(crate) entity_buy_count: Entity<InputState>,
    pub(crate) entity_sell: Entity<InputState>,
    pub(crate) entity_sell_count: Entity<InputState>,
    pub(crate) entity_max_uses: Entity<InputState>,
    pub(crate) entity_reward_exp: bool,
    pub(crate) entity_extra: Entity<TextareaState>,
    pub(crate) command_active: usize,
    pub(crate) command_inputs: HashMap<String, Entity<InputState>>,
    pub(crate) command_areas: HashMap<String, Entity<TextareaState>>,
    pub(crate) command_selects: HashMap<String, String>,
    pub(crate) command_checks: HashMap<String, bool>,
    pub(crate) skin_pixels: Vec<u8>,
    pub(crate) skin_color: u32,
    pub(crate) skin_eraser: bool,
    pub(crate) skin_drag: bool,
    pub(crate) skin_undo: Vec<Vec<u8>>,
    pub(crate) skin_image: Option<Arc<RenderImage>>,
    pub(crate) skin_bounds: Rc<std::cell::Cell<Bounds<Pixels>>>,
    pub(crate) game_running: bool,
    pub(crate) game_pid: Option<u32>,
    pub(crate) tool_seed_input: Entity<InputState>,
    pub(crate) tool_status_edition: String,
    pub(crate) mem_slider: Entity<SliderState>,
    pub(crate) threads_slider: Entity<SliderState>,
    pub(crate) speed_slider: Entity<SliderState>,
    pub(crate) dl_detail_open: bool,
    pub(crate) dl_detail_closing: bool,
    pub(crate) relay_confirm_open: bool,
    pub(crate) dialog_closing: Option<&'static str>,
    pub(crate) last_back: Option<std::time::Instant>,
    pub(crate) auto_cmd_inputs: HashMap<u64, Entity<InputState>>,
    pub(crate) auto_timeout_inputs: HashMap<u64, Entity<InputState>>,
    pub(crate) auto_worlds: Vec<String>,
    pub(crate) auto_add_menu: Option<usize>,
    pub(crate) auto_next_step_id: u64,
    pub(crate) settings_tool: Option<usize>,
    pub(crate) tool_nav_forward: bool,
    pub(crate) rename_error: Option<String>,
    pub(crate) rename_state: Entity<InputState>,
    pub(crate) search_results: Vec<crate::core::community::Project>,
    pub(crate) search_error: Option<String>,
    pub(crate) searching: bool,
    pub(crate) focus_handle: FocusHandle,
    pub(crate) palette: Palette,
    pub(crate) theme_kind: ThemeKind,
    pub(crate) auth_mode: AuthMode,
    pub(crate) offline: OfflineAccounts,
    pub(crate) offline_input: Entity<InputState>,
    pub(crate) offline_open: bool,
    pub(crate) offline_closing: bool,
    pub(crate) offline_focused: bool,
    pub(crate) offline_focus_key: u64,
    pub(crate) chevron_key: u64,
    pub(crate) hover_states: HashMap<SharedString, HoverState>,
    pub(crate) avatar: Option<Arc<RenderImage>>,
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
                buffer[offset] = pixel[2];
                buffer[offset + 1] = pixel[1];
                buffer[offset + 2] = pixel[0];
                buffer[offset + 3] = pixel[3];
            }
        }
    }
    buffer
}

/// 64×64 像素缓冲 → 512×512 最近邻放大图像（BGRA 序）。
pub(crate) fn build_skin_image(pixels: &[u8]) -> Option<Arc<RenderImage>> {
    let mut rgba = vec![0u8; 512 * 512 * 4];
    for y in 0..512u32 {
        for x in 0..512u32 {
            let src_x = x / 8;
            let src_y = y / 8;
            let src = ((src_y * 64 + src_x) * 4) as usize;
            let dst = ((y * 512 + x) * 4) as usize;
            rgba[dst..dst + 4].copy_from_slice(&pixels[src..src + 4]);
        }
    }
    let buffer = image::RgbaImage::from_raw(512, 512, rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// 界面字体：与 Tauri 版的三端中文栈保持一致。
pub(crate) fn ui_font_family() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "Microsoft YaHei"
    }
    #[cfg(target_os = "macos")]
    {
        "PingFang SC"
    }
    #[cfg(target_os = "linux")]
    {
        "Noto Sans CJK SC"
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        "sans-serif"
    }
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
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>, mut settings: Settings) -> Self {
        let default_dir = std::env::var_os("ELY_GAME_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(DEFAULT_GAME_DIR));
        let game_dir = settings
            .active_dir
            .as_deref()
            .map(std::path::PathBuf::from)
            .unwrap_or(default_dir);
        settings.ensure_dir(&game_dir.display().to_string());
        settings.save();
        let game_dir_name = settings
            .dir_name_of(&game_dir.display().to_string())
            .map(str::to_string)
            .unwrap_or_else(|| {
                game_dir
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            });
        let rename_state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.version.select.renameLabel").to_string())
        });
        let launch_title_input = cx.new(|cx| {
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
        let jvm_args: Vec<String> = settings
            .launch
            .jvm_args
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_string)
            .collect();
        let game_args: Vec<String> = settings
            .launch
            .game_args
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::to_string)
            .collect();
        let win_w_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.launch.win_w.to_string())
                .placeholder(t!("settings.launch.width").to_string())
        });
        let win_h_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.launch.win_h.to_string())
                .placeholder(t!("settings.launch.height").to_string())
        });
        let ext_user_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.external.accountPlaceholder").to_string())
        });
        let ext_pass_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("settings.external.password").to_string())
        });
        let preset_label_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.external.labelPlaceholder").to_string())
        });
        let preset_value_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.external.urlPlaceholder").to_string())
        });
        let cf_key_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.download.curseforgeKey.placeholderNone").to_string())
        });
        let online_node_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.online.nodeInputPlaceholder").to_string())
        });
        let online_broadcast_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.online.broadcast.clone())
                .placeholder(t!("settings.online.motdPlaceholder").to_string())
        });
        let online_nickname_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.online.nickname.clone())
                .placeholder(t!("settings.online.nicknamePlaceholder").to_string())
        });
        let online_room_input = cx
            .new(|cx| InputState::new(window, cx).placeholder("U/XXXX-XXXX-XXXX-XXXX".to_string()));
        let skin_pixels = load_skin_pixels();
        let skin_image = build_skin_image(&skin_pixels);
        let skin_bounds = Rc::new(std::cell::Cell::new(Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(0.), px(0.)),
        }));
        let mut command_inputs: HashMap<String, Entity<InputState>> = HashMap::new();
        let mut command_areas: HashMap<String, Entity<TextareaState>> = HashMap::new();
        let mut command_selects: HashMap<String, String> = HashMap::new();
        let mut command_checks: HashMap<String, bool> = HashMap::new();
        for def in crate::core::command::COMMANDS {
            for field in def.fields {
                let key = format!("{}:{}", def.id, field.key);
                match field.kind {
                    crate::core::command::FieldKind::Text
                    | crate::core::command::FieldKind::Num
                    | crate::core::command::FieldKind::Item => {
                        command_inputs.insert(
                            key,
                            cx.new(|cx| {
                                InputState::new(window, cx).default_value(field.default.to_string())
                            }),
                        );
                    }
                    crate::core::command::FieldKind::Textarea => {
                        command_areas.insert(key, cx.new(|cx| TextareaState::new(window, cx)));
                    }
                    crate::core::command::FieldKind::Check => {
                        command_checks.insert(key, field.default == "true");
                    }
                    _ => {
                        command_selects.insert(key, field.default.to_string());
                    }
                }
            }
        }
        let entity_query = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.entity.entityPlaceholder").to_string())
        });
        let entity_name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.entity.customNamePlaceholder").to_string())
        });
        let entity_health = cx.new(|cx| InputState::new(window, cx).default_value("0"));
        let entity_level = cx.new(|cx| InputState::new(window, cx).default_value("2"));
        let entity_buy = cx.new(|cx| InputState::new(window, cx).placeholder("diamond"));
        let entity_buy_count = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let entity_sell = cx.new(|cx| InputState::new(window, cx).placeholder("emerald"));
        let entity_sell_count = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let entity_max_uses = cx.new(|cx| InputState::new(window, cx).default_value("8"));
        let entity_extra = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(t!("tools.entity.extraPlaceholder").to_string())
        });
        let give_item_query = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("tools.give.itemPlaceholder").to_string())
        });
        let give_name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.give.customNamePlaceholder").to_string())
        });
        let give_lore = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder(t!("tools.give.lorePlaceholder").to_string())
        });
        let give_hex = cx.new(|cx| InputState::new(window, cx).placeholder("#RRGGBB".to_string()));
        let give_enchant_level = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let give_attribute_amount = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let give_raw_modern = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(t!("tools.give.rawPlaceholderModern").to_string())
        });
        let give_raw_legacy = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(t!("tools.give.rawPlaceholderLegacy").to_string())
        });
        let tool_status_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.status.addressPlaceholder").to_string())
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
        let mem_capacity = if mem_auto {
            auto_max.max(1024) as f32
        } else {
            avail_mb.max(settings.launch.mem_mb).max(1024) as f32
        };
        let mem_slider = cx.new(|_| {
            SliderState::new()
                .max(mem_capacity)
                .min(256.)
                .step(256.)
                .default_value(mem_range)
        });
        let threads_slider = cx.new(|_| {
            SliderState::new()
                .max(256.)
                .min(1.)
                .step(1.)
                .default_value(settings.download.concurrency as f32)
        });
        let speed_slider = cx.new(|_| {
            SliderState::new()
                .max(10240.)
                .min(0.)
                .step(256.)
                .default_value(settings.download.max_speed_kb as f32)
        });
        let motd_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder(t!("tools.motd.placeholder").to_string())
        });
        let tool_dl_urls_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder(t!("tools.download.urlsPlaceholder").to_string())
        });
        let tool_dl_files_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("3")
                .placeholder("3")
        });
        let tool_seed_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("tools.seedmap.seedPlaceholder").to_string())
        });
        let tool_dl_segments_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("8")
                .placeholder("8")
        });
        let tool_dl_dir_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.download.saveDirPlaceholder").to_string())
        });
        let theme_kind = settings.theme_kind();
        let palette = *theme_kind.palette();
        let offline = OfflineAccounts::load();
        let offline_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("launch.auth.usernamePlaceholder").to_string())
        });
        let instance_search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.version.select.searchPlaceholder").to_string())
        });
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("community.searchPlaceholder").to_string())
        });
        let avatar = steve_avatar();
        let versions = versions::scan_versions(&game_dir);
        let selected = (!versions.is_empty()).then_some(0);

        let mut subs = Vec::new();
        for input in command_inputs.values() {
            subs.push(
                cx.subscribe_in(input, window, |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            );
        }
        for area in command_areas.values() {
            subs.push(
                cx.subscribe_in(area, window, |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            );
        }
        for input in [
            &entity_query,
            &entity_name,
            &entity_health,
            &entity_level,
            &entity_buy,
            &entity_buy_count,
            &entity_sell,
            &entity_sell_count,
            &entity_max_uses,
        ] {
            subs.push(
                cx.subscribe_in(input, window, |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            );
        }
        subs.push(
            cx.subscribe_in(&entity_extra, window, |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
        );
        for input in [
            &give_item_query,
            &give_name,
            &give_hex,
            &give_enchant_level,
            &give_attribute_amount,
        ] {
            subs.push(
                cx.subscribe_in(input, window, |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            );
        }
        for area in [&give_lore, &give_raw_modern, &give_raw_legacy] {
            subs.push(
                cx.subscribe_in(area, window, |_, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }),
            );
        }
        subs.push(
            cx.subscribe_in(&cf_key_input, window, |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
        );
        subs.push(cx.subscribe_in(
            &instance_search,
            window,
            |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        {
            let (input, _) = (&launch_title_input, ());
            subs.push(
                cx.subscribe_in(input, window, |this, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.sync_launch_inputs(cx);
                    }
                }),
            );
        }
        subs.push(cx.subscribe_in(
            &jvm_args_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_jvm_arg(window, cx);
                }
            },
        ));
        subs.push(
            cx.subscribe(&mem_slider, |this, _state, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    let start = ((value.start().round() as u32) / 256) * 256;
                    let end = ((value.end().round() as u32) / 256) * 256;
                    this.settings.launch.min_mem = Some(start.max(256));
                    this.settings.launch.mem_mb = end.max(start + 256);
                    this.settings.launch.mem_mode = "Custom".into();
                    this.settings.save();
                    cx.notify();
                }
            }),
        );
        subs.push(
            cx.subscribe(&threads_slider, |this, _state, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    this.settings.download.concurrency = value.end().round() as u32;
                    this.settings.save();
                    cx.notify();
                }
            }),
        );
        subs.push(
            cx.subscribe(&speed_slider, |this, _state, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    this.settings.download.max_speed_kb = (value.end().round() as u32 / 256) * 256;
                    this.settings.save();
                    cx.notify();
                }
            }),
        );
        subs.push(cx.subscribe_in(
            &motd_input,
            window,
            |this, state, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.motd_text = state.read(cx).value().to_string();
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &game_args_input,
            window,
            |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.add_game_arg(window, cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &win_w_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_launch_inputs(cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &win_h_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_launch_inputs(cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &offline_input,
            window,
            |this, _, event: &InputEvent, _, cx| {
                match event {
                    InputEvent::Focus => {
                        this.offline_focused = true;
                        this.offline_focus_key += 1;
                    }
                    InputEvent::Blur => {
                        this.offline_focused = false;
                        this.offline_focus_key += 1;
                    }
                    _ => return,
                }
                cx.notify();
            },
        ));
        let jdk_list = settings.jdk.scanned.clone();
        let jdk_auto = settings.jdk.auto;
        let jdk_selected = settings.jdk.path.clone();
        let mut auto_tasks = settings.auto_tasks.clone();
        let mut auto_next_step_id = 1u64;
        let mut auto_cmd_inputs: HashMap<u64, Entity<InputState>> = HashMap::new();
        let mut auto_timeout_inputs: HashMap<u64, Entity<InputState>> = HashMap::new();
        for phase in 0..3 {
            for step in auto_tasks.phase_mut(phase).iter_mut() {
                if step.id == 0 {
                    step.id = auto_next_step_id;
                    auto_next_step_id += 1;
                }
                if let crate::core::settings::AutoTaskAction::Command {
                    command,
                    timeout_secs,
                } = &step.action
                {
                    let id = step.id;
                    let command = command.clone();
                    let timeout = *timeout_secs;
                    auto_cmd_inputs.insert(
                        id,
                        cx.new(|cx| InputState::new(window, cx).default_value(command)),
                    );
                    auto_timeout_inputs.insert(
                        id,
                        cx.new(|cx| InputState::new(window, cx).default_value(timeout.to_string())),
                    );
                }
            }
        }
        settings.auto_tasks = auto_tasks;
        settings.save();
        let auto_worlds = crate::core::versions::scan_worlds(&game_dir);
        let mut shell = Self {
            active: Nav::Launch,
            detail_tab: DetailTab::Worlds,
            game_dir,
            detail_items: Vec::new(),
            search_input,
            instance_search,
            instance_expanded: true,
            instance_closing: false,
            instance_detail: false,
            instance_nav_forward: true,
            dir_menu_open: false,
            dir_menu_closing: false,
            rename_open: false,
            game_dir_name,
            rename_target: None,
            pending_delete: None,
            settings_tab: SettingsTab::Launch,
            open_select: None,
            select_closing: None,
            auto_menu_closing: None,
            launch_title_input,
            jvm_args_input,
            game_args_input,
            jvm_args,
            game_args,
            jvm_args_scroll: ScrollHandle::new(),
            game_args_scroll: ScrollHandle::new(),
            win_w_input,
            win_h_input,
            ext_user_input,
            ext_pass_input,
            preset_label_input,
            preset_value_input,
            cf_key_input,
            online_node_input,
            online_broadcast_input,
            online_nickname_input,
            online_room_input,
            online_expanded: false,
            online_closing: false,
            dl_urls_focused: false,
            tool_status_input,
            tool_status_edition: "java".into(),
            mem_slider,
            threads_slider,
            speed_slider,
            motd_input,
            motd_text: String::new(),
            tool_dl_urls_input,
            tool_dl_dir_input,
            tool_dl_max_files: 3,
            tool_dl_files_input,
            tool_dl_segments_input,
            tool_dl_segments: 8,
            give_version: crate::core::give_data::VERSION_OPTIONS.len() - 1,
            give_item: None,
            give_item_query,
            give_item_open: false,
            give_item_closing: false,
            give_name,
            give_lore,
            give_color: String::new(),
            give_hex,
            give_unbreakable: false,
            give_hide_tooltip: false,
            give_enchant_id: None,
            give_enchant_level,
            give_enchantments: Vec::new(),
            give_attribute_id: None,
            give_attribute_amount,
            give_attributes: Vec::new(),
            give_raw_modern,
            give_raw_legacy,
            entity_version: crate::core::give_data::VERSION_OPTIONS.len() - 1,
            entity_id: None,
            entity_query,
            entity_open: false,
            entity_closing: false,
            entity_flags: [false; 6],
            entity_name,
            entity_health,
            entity_era_modern: true,
            entity_profession: Some(9),
            entity_vtype: Some(0),
            entity_level,
            entity_trades: Vec::new(),
            entity_buy,
            entity_buy_count,
            entity_sell,
            entity_sell_count,
            entity_max_uses,
            entity_reward_exp: true,
            entity_extra,
            command_active: 0,
            command_inputs,
            command_areas,
            command_selects,
            command_checks,
            skin_pixels,
            skin_color: 0x2F8F4EFF,
            skin_eraser: false,
            skin_drag: false,
            skin_undo: Vec::new(),
            skin_image,
            skin_bounds,
            game_running: false,
            game_pid: None,
            tool_seed_input,
            dl_detail_open: false,
            dl_detail_closing: false,
            relay_confirm_open: false,
            dialog_closing: None,
            last_back: None,
            auto_cmd_inputs,
            auto_timeout_inputs,
            auto_worlds,
            auto_add_menu: None,
            auto_next_step_id,
            settings_tool: None,
            tool_nav_forward: true,
            rename_error: None,
            rename_state,
            search_results: Vec::new(),
            search_error: None,
            searching: false,
            focus_handle: cx.focus_handle(),
            palette,
            theme_kind,
            auth_mode: AuthMode::Offline,
            offline,
            offline_input,
            offline_open: false,
            offline_closing: false,
            offline_focused: false,
            offline_focus_key: 0,
            chevron_key: 0,
            hover_states: HashMap::new(),
            avatar,
            settings,
            jdk_list,
            jdk_loading: false,
            jdk_error: None,
            jdk_notice: None,
            jdk_auto,
            jdk_selected,
            jdk_download_major: 17,
            versions,
            selected,
            sys_log: Vec::new(),
            last_action: String::new(),
            _subs: subs,
        };
        shell.refresh_detail_items();
        shell
    }

    pub(crate) fn set_game_dir(&mut self, path: PathBuf) {
        self.settings.ensure_dir(&path.display().to_string());
        self.settings.save();
        self.game_dir_name = self
            .settings
            .dir_name_of(&path.display().to_string())
            .unwrap_or_default()
            .to_string();
        self.game_dir = path;
        self.versions = crate::core::versions::scan_versions(&self.game_dir);
        self.selected = (!self.versions.is_empty()).then_some(0);
        self.refresh_detail_items();
    }

    pub(crate) fn add_jvm_arg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.jvm_args_input.read(cx).value().trim().to_string();
        if text.is_empty() {
            return;
        }
        self.jvm_args.push(text);
        self.jvm_args_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.persist_args();
        cx.notify();
    }

    pub(crate) fn add_game_arg(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.game_args_input.read(cx).value().trim().to_string();
        if text.is_empty() {
            return;
        }
        self.game_args.push(text);
        self.game_args_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.persist_args();
        cx.notify();
    }

    pub(crate) fn remove_jvm_arg(&mut self, index: usize) {
        if index < self.jvm_args.len() {
            self.jvm_args.remove(index);
            self.persist_args();
        }
    }

    pub(crate) fn remove_game_arg(&mut self, index: usize) {
        if index < self.game_args.len() {
            self.game_args.remove(index);
            self.persist_args();
        }
    }

    fn persist_args(&mut self) {
        self.settings.launch.jvm_args = self.jvm_args.join("\n");
        self.settings.launch.game_args = self.game_args.join("\n");
        self.settings.save();
    }

    fn sync_launch_inputs(&mut self, cx: &mut Context<Self>) {
        self.settings.launch.window_title = self.launch_title_input.read(cx).value().to_string();
        if let Ok(value) = self.win_w_input.read(cx).value().trim().parse::<u32>() {
            self.settings.launch.win_w = value;
        }
        if let Ok(value) = self.win_h_input.read(cx).value().trim().parse::<u32>() {
            self.settings.launch.win_h = value;
        }
        self.settings.save();
        cx.notify();
    }

    pub(crate) fn current_version_dir(&self) -> Option<PathBuf> {
        let version = self.selected.and_then(|index| self.versions.get(index))?;
        Some(self.game_dir.join("versions").join(&version.id))
    }

    pub(crate) fn toggle_resource(&mut self, kind: &str, name: &str) {
        let Some(dir) = self.current_version_dir().map(|dir| dir.join(kind)) else {
            return;
        };
        let enabled = dir.join(name);
        let disabled = dir.join(format!("{name}.disabled"));
        let result = if enabled.exists() {
            std::fs::rename(&enabled, &disabled)
        } else {
            std::fs::rename(&disabled, &enabled)
        };
        if let Err(err) = result {
            self.push_sys_log(format!("切换资源状态失败: {err}"));
        }
        self.refresh_detail_items();
    }

    pub(crate) fn delete_resource(&mut self, kind: &str, name: &str) {
        let Some(dir) = self.current_version_dir().map(|dir| dir.join(kind)) else {
            return;
        };
        let enabled = dir.join(name);
        let target = if enabled.exists() {
            enabled
        } else {
            dir.join(format!("{name}.disabled"))
        };
        let result = if target.is_dir() {
            std::fs::remove_dir_all(&target)
        } else {
            std::fs::remove_file(&target)
        };
        if let Err(err) = result {
            self.push_sys_log(format!("删除资源失败: {err}"));
        }
        self.refresh_detail_items();
    }

    pub(crate) fn refresh_detail_items(&mut self) {
        let Some(dir) = self.current_version_dir() else {
            self.detail_items.clear();
            return;
        };
        self.detail_items =
            crate::core::resources::scan_resources(&dir, self.detail_tab.dir_name());
    }

    pub(crate) fn add_auto_step(
        &mut self,
        phase: usize,
        kind: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::core::settings::{AutoTaskAction, AutoTaskStep, BackupScope};
        let id = self.auto_next_step_id;
        self.auto_next_step_id += 1;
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
        if matches!(&action, AutoTaskAction::Command { .. }) {
            self.auto_cmd_inputs
                .insert(id, cx.new(|cx| InputState::new(window, cx)));
            self.auto_timeout_inputs.insert(
                id,
                cx.new(|cx| InputState::new(window, cx).default_value("120")),
            );
        }
        self.settings
            .auto_tasks
            .phase_mut(phase)
            .push(AutoTaskStep {
                id,
                enabled: true,
                action,
            });
        self.auto_add_menu = None;
        self.settings.save();
        cx.notify();
    }

    pub(crate) fn remove_auto_step(&mut self, phase: usize, index: usize, cx: &mut Context<Self>) {
        let removed = {
            let steps = self.settings.auto_tasks.phase_mut(phase);
            if index >= steps.len() {
                return;
            }
            steps.remove(index)
        };
        self.auto_cmd_inputs.remove(&removed.id);
        self.auto_timeout_inputs.remove(&removed.id);
        self.settings.save();
        cx.notify();
    }

    /// 把各命令输入框的值写回任务配置并落盘。
    pub(crate) fn save_auto_tasks(&mut self, cx: &mut Context<Self>) {
        let commands: HashMap<u64, String> = self
            .auto_cmd_inputs
            .iter()
            .map(|(id, input)| (*id, input.read(cx).value().to_string()))
            .collect();
        let timeouts: HashMap<u64, u32> = self
            .auto_timeout_inputs
            .iter()
            .map(|(id, input)| (*id, input.read(cx).value().trim().parse().unwrap_or(120)))
            .collect();
        for phase in 0..3 {
            for step in self.settings.auto_tasks.phase_mut(phase).iter_mut() {
                if let crate::core::settings::AutoTaskAction::Command {
                    command,
                    timeout_secs,
                } = &mut step.action
                {
                    if let Some(value) = commands.get(&step.id) {
                        *command = value.clone();
                    }
                    if let Some(value) = timeouts.get(&step.id) {
                        *timeout_secs = *value;
                    }
                }
            }
        }
        self.settings.save();
        self.push_sys_log(t!("settings.autoTasks.savedGlobal").to_string());
        cx.notify();
    }

    /// 刷新 JDK 列表：后台扫描，空结果保留旧缓存。
    pub(crate) fn refresh_jdks(&mut self, cx: &mut Context<Self>) {
        if self.jdk_loading {
            return;
        }
        self.jdk_loading = true;
        self.jdk_error = None;
        self.jdk_notice = None;
        cx.notify();
        let game_dir = self.game_dir.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = crate::core::jdk::auto_scan(Some(&game_dir.join("runtime")));
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await;
            this.update(cx, |this, cx| {
                this.jdk_loading = false;
                if let Ok(list) = result
                    && !list.is_empty()
                {
                    this.jdk_list = list;
                    this.sync_jdk_cache();
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 选系统文件夹扫描 JDK，结果并入列表。
    pub(crate) fn scan_custom_jdk_dir(&mut self, cx: &mut Context<Self>) {
        if self.jdk_loading {
            return;
        }
        self.jdk_loading = true;
        self.jdk_error = None;
        self.jdk_notice = None;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = crate::core::jdk::pick_folder().map(|path| {
                let text = path.to_string_lossy().into_owned();
                let scanned = crate::core::jdk::scan_custom_dir(&text);
                (text, scanned)
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await;
            this.update(cx, |this, cx| {
                this.jdk_loading = false;
                match result {
                    Ok(None) => {}
                    Ok(Some((_, Err(error)))) => this.jdk_error = Some(error),
                    Ok(Some((_, Ok(list)))) => {
                        for info in list {
                            if !this.jdk_list.iter().any(|j| j.path == info.path) {
                                this.jdk_list.push(info);
                            }
                        }
                        this.sync_jdk_cache();
                    }
                    Err(_) => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn select_jdk_auto(&mut self) {
        self.jdk_auto = true;
        self.jdk_selected = None;
        self.settings.jdk.auto = true;
        self.settings.jdk.path = None;
        self.settings.save();
    }

    pub(crate) fn select_jdk(&mut self, info: crate::core::jdk::JdkInfo) {
        self.jdk_auto = false;
        self.jdk_selected = Some(info.path.clone());
        self.settings.jdk.auto = false;
        self.settings.jdk.path = Some(info.path);
        self.settings.save();
    }

    fn sync_jdk_cache(&mut self) {
        self.settings.jdk.scanned = self.jdk_list.clone();
        self.settings.save();
    }

    /// JDK 下载入口：下载器尚未接入，仅在面板上提示。
    pub(crate) fn download_jdk(&mut self, cx: &mut Context<Self>) {
        self.jdk_notice = Some(t!("settings.jdk.downloadUnavailable").to_string());
        cx.notify();
    }

    /// 按当前可用内存重建内存滑块（SliderState 的上限不可变，只能重建）。
    pub(crate) fn refresh_mem_slider(&mut self, cx: &mut Context<Self>) {
        let (_, avail) = memory_info();
        let auto = self.settings.launch.mem_mode == "Auto";
        let (min, max) = if auto {
            auto_memory_range()
        } else {
            (
                self.settings.launch.min_mem.unwrap_or(1024),
                self.settings.launch.mem_mb.min(avail.max(1024)),
            )
        };
        let capacity = if auto {
            max.max(1024)
        } else {
            avail.max(max).max(1024)
        };
        self.mem_slider = cx.new(|_| {
            SliderState::new()
                .max(capacity as f32)
                .min(256.)
                .step(256.)
                .default_value((min as f32, max as f32))
        });
        self._subs.push(
            cx.subscribe(&self.mem_slider, |this, _state, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    let (_, avail) = memory_info();
                    let start = ((value.start().round() as u32) / 256) * 256;
                    let end = ((value.end().round() as u32) / 256) * 256;
                    this.settings.launch.min_mem = Some(start.max(256));
                    this.settings.launch.mem_mb = end.max(start + 256).min(avail.max(start + 256));
                    this.settings.launch.mem_mode = "Custom".into();
                    this.settings.save();
                    cx.notify();
                }
            }),
        );
    }

    /// 收起对话框：先播放收起动画，160ms 后清理打开状态。
    pub(crate) fn close_dialog(&mut self, id: &'static str, cx: &mut Context<Self>) {
        if self.dialog_closing.is_some() {
            return;
        }
        let open = match id {
            "rename" => self.rename_open,
            "delete" => self.pending_delete.is_some(),
            "relay" => self.relay_confirm_open,
            _ => false,
        };
        if !open {
            return;
        }
        self.dialog_closing = Some(id);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.dialog_closing == Some(id) {
                    match id {
                        "rename" => this.rename_open = false,
                        "delete" => this.pending_delete = None,
                        "relay" => this.relay_confirm_open = false,
                        _ => {}
                    }
                    this.dialog_closing = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起实例列表与下载细分面板（带收起动画，160ms 后移除）。
    pub(crate) fn close_instance_list(&mut self, cx: &mut Context<Self>) {
        if !self.instance_expanded {
            return;
        }
        self.instance_expanded = false;
        self.instance_closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.instance_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起下载设置的细分面板（带收起动画）。
    pub(crate) fn close_dl_detail(&mut self, cx: &mut Context<Self>) {
        if !self.dl_detail_open {
            return;
        }
        self.dl_detail_open = false;
        self.dl_detail_closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.dl_detail_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起目录菜单（带收起动画，160ms 后移除）。
    pub(crate) fn close_dir_menu(&mut self, cx: &mut Context<Self>) {
        if !self.dir_menu_open {
            return;
        }
        self.dir_menu_open = false;
        self.dir_menu_closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.dir_menu_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起离线账号弹层（带收起动画，160ms 后移除）。
    pub(crate) fn close_offline(&mut self, cx: &mut Context<Self>) {
        if !self.offline_open {
            return;
        }
        self.offline_open = false;
        self.offline_closing = true;
        self.chevron_key += 1;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.offline_closing = false;
                this.offline_focused = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起物品搜索浮层（带收起动画）。
    pub(crate) fn close_give_items(&mut self, cx: &mut Context<Self>) {
        if !self.give_item_open {
            return;
        }
        self.give_item_open = false;
        self.give_item_closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.give_item_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起实体搜索浮层（带收起动画）。
    pub(crate) fn close_entity_list(&mut self, cx: &mut Context<Self>) {
        if !self.entity_open {
            return;
        }
        self.entity_open = false;
        self.entity_closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.entity_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起下拉：先标记 closing 播放收起动画，160ms 后真正移除。
    pub(crate) fn close_select(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.open_select.take() else {
            return;
        };
        self.select_closing = Some(id.clone());
        self.open_select = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.select_closing.as_ref() == Some(&id) {
                    this.select_closing = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起自动任务添加菜单（同收起动画）。
    pub(crate) fn close_auto_menu(&mut self, cx: &mut Context<Self>) {
        let Some(phase) = self.auto_add_menu.take() else {
            return;
        };
        self.auto_menu_closing = Some(phase);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.auto_menu_closing == Some(phase) {
                    this.auto_menu_closing = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 启动当前实例（离线账号 + 本地已装配版本）。
    pub(crate) fn start_game(&mut self, cx: &mut Context<Self>) {
        if self.game_running {
            return;
        }
        let Some(version) = self
            .selected
            .and_then(|index| self.versions.get(index))
            .cloned()
        else {
            self.push_sys_log(t!("launch.status.noVersion").to_string());
            cx.notify();
            return;
        };
        let Some(jdk) = self.jdk_list.first() else {
            self.push_sys_log("未找到 Java 运行时，请先在设置中扫描 JDK".to_string());
            cx.notify();
            return;
        };
        let java = std::path::PathBuf::from(&jdk.path)
            .join("bin")
            .join(if cfg!(windows) { "java.exe" } else { "java" });
        let username = self
            .offline
            .last()
            .cloned()
            .unwrap_or_else(|| "Player".to_string());
        let (auto_min, auto_max) = auto_memory_range();
        let (max_mem, min_mem) = if self.settings.launch.mem_mode == "Auto" {
            (auto_max, auto_min)
        } else {
            (
                self.settings.launch.mem_mb,
                self.settings.launch.min_mem.unwrap_or(1024),
            )
        };
        let request = crate::core::launch::LaunchRequest {
            game_dir: self.game_dir.clone(),
            version_id: version.id.clone(),
            java,
            username: username.clone(),
            uuid: crate::core::launch::offline_uuid(&username),
            access_token: "0".to_string(),
            user_type: "legacy".to_string(),
            jvm_args: self.jvm_args.clone(),
            game_args: self.game_args.clone(),
            window_w: self.settings.launch.win_w,
            window_h: self.settings.launch.win_h,
            max_memory_mb: max_mem,
            min_memory_mb: min_mem,
            gc_args: Vec::new(),
            window_title: Some(self.settings.launch.window_title.clone()),
            game_lang: self.settings.launch.game_lang.clone(),
        };
        match crate::core::launch::build_command(&request) {
            Ok(command) => {
                let (tx, rx) = futures::channel::oneshot::channel();
                match crate::core::launch::spawn_game(command, &self.game_dir, move |code| {
                    let _ = tx.send(code);
                }) {
                    Ok(pid) => {
                        self.game_running = true;
                        self.game_pid = Some(pid);
                        self.push_sys_log(format!("已启动 {}（pid {pid}）", version.id));
                        cx.spawn(async move |this, cx| {
                            let code = rx.await.unwrap_or(-1);
                            this.update(cx, |this, cx| {
                                this.game_running = false;
                                this.game_pid = None;
                                this.push_sys_log(format!("游戏退出（{code}）"));
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                    }
                    Err(error) => self.push_sys_log(error),
                }
            }
            Err(error) => self.push_sys_log(error),
        }
        cx.notify();
    }

    /// 后退（鼠标侧键 / 返回入口）：按层级逐级退出。
    pub(crate) fn navigate_back(&mut self, cx: &mut Context<Self>) {
        let now = std::time::Instant::now();
        if self
            .last_back
            .is_some_and(|last| now.duration_since(last).as_millis() < 120)
        {
            return;
        }
        self.last_back = Some(now);
        if self.open_select.is_some()
            || self.auto_add_menu.is_some()
            || self.dir_menu_open
            || self.offline_open
        {
            self.close_all_menus(cx);
            return;
        }
        if self.rename_open || self.pending_delete.is_some() || self.relay_confirm_open {
            let id = if self.rename_open {
                "rename"
            } else if self.pending_delete.is_some() {
                "delete"
            } else {
                "relay"
            };
            self.close_dialog(id, cx);
            return;
        }
        if self.active == Nav::Settings && self.settings_tool.is_some() {
            self.settings_tool = None;
            self.tool_nav_forward = false;
            self.hover_states.clear();
            cx.notify();
            return;
        }
        if self.active == Nav::Launch && self.instance_detail {
            self.instance_detail = false;
            self.instance_nav_forward = false;
            cx.notify();
            return;
        }
        if self.active != Nav::Launch {
            self.active = Nav::Launch;
            cx.notify();
        }
    }

    /// 关闭全部弹出层（点击页面其他位置时调用）。
    pub(crate) fn close_all_menus(&mut self, cx: &mut Context<Self>) {
        if self.open_select.is_some() {
            self.close_select(cx);
        }
        if self.auto_add_menu.is_some() {
            self.close_auto_menu(cx);
        }
        if self.dir_menu_open {
            self.close_dir_menu(cx);
        }
        if self.offline_open {
            self.close_offline(cx);
        }
        if self.give_item_open {
            self.close_give_items(cx);
        }
        if self.entity_open {
            self.close_entity_list(cx);
        }
    }

    pub(crate) fn start_online_close(&mut self, cx: &mut Context<Self>) {
        if !self.online_expanded || self.online_closing {
            return;
        }
        self.online_closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.online_expanded = false;
                this.online_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn apply_theme(&mut self, kind: ThemeKind, cx: &mut Context<Self>) {
        self.theme_kind = kind;
        self.settings.set_theme(kind);
        self.settings.save();
        let palette = *kind.palette();
        let theme = gpui_kit::component::Theme::global_mut(cx);
        theme.colors.input = rgba(palette.border_default).into();
        theme.colors.ring = rgba(palette.brand).into();
        theme.colors.border = rgba(palette.border_default).into();
        theme.colors.background = rgba(palette.surface_card).into();
        theme.colors.muted_foreground = rgba(palette.text_tertiary).into();
        theme.colors.muted_foreground = rgba(palette.text_tertiary).into();
        theme.colors.primary = rgba(palette.brand).into();
        theme.colors.primary_foreground = rgba(0xFFFFFFFF).into();
        theme.colors.accent = rgba(palette.brand_bg).into();
        theme.colors.secondary = rgba(palette.surface_card).into();
        theme.colors.muted = rgba(palette.surface_hover).into();
        theme.colors.slider_bar = rgba(palette.brand).into();
        theme.colors.slider_thumb = rgba(0xFFFFFFFF).into();
        theme.focus_ring = false;
        theme.scrollbar_mode = gpui_kit::base::ScrollbarMode::Always;
        theme.tokens = (&theme.colors).into();
        let mut highlight = (*theme.highlight_theme).clone();
        highlight.style.editor_background = Some(rgba(palette.surface_card).into());
        theme.highlight_theme = std::sync::Arc::new(highlight);
        let from = self.palette;
        let to = *kind.palette();
        cx.spawn(async move |this, cx| {
            let start = std::time::Instant::now();
            let duration = motion::SLOW.as_secs_f32();
            loop {
                let progress = (start.elapsed().as_secs_f32() / duration).min(1.0);
                let eased = motion::ease(progress);
                let alive = this
                    .update(cx, |this, cx| {
                        this.palette = lerp_palette(&from, &to, eased);
                        cx.notify();
                    })
                    .is_ok();
                if !alive || progress >= 1.0 {
                    break;
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(16))
                    .await;
            }
        })
        .detach();
    }

    pub(crate) fn content(&self, _window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = match self.active {
            Nav::Launch => self.launch_page(cx),
            Nav::Download => self.download_page(cx),
            Nav::Tasks => self.tasks_page(cx),
            Nav::Settings => self.settings_page(cx),
            Nav::InstanceManage => self.instance_page(cx),
        };
        let page = div().flex().flex_1().min_h_0().child(page);
        div()
            .relative()
            .flex()
            .flex_1()
            .min_h_0()
            .child(page.with_animation(
                SharedString::from(format!("page-{}", self.active as u8)),
                Animation::new(motion::SWITCH).with_easing(motion::ease),
                |el, delta| el.opacity(delta).ml(px(24.0 * (1.0 - delta))),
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

    pub(crate) fn placeholder_card(
        &self,
        title: impl Into<SharedString>,
        hint: impl Into<SharedString>,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .p(px(14.))
            .rounded(px(8.))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .shadow_sm()
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(self.palette.text_primary))
                    .child(title.into()),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(hint.into()),
            )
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
            .rounded(px(radius::XL))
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
            .child(if self.relay_confirm_open {
                self.relay_confirm_dialog(window, cx)
            } else {
                div().into_any_element()
            })
    }
}
