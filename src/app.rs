//! 应用主体：状态、导航与页面组合。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::*;
use rust_i18n::t;

use crate::accounts::OfflineAccounts;
use crate::avatar::steve_avatar;
use crate::resources::ResourceItem;
use crate::settings::Settings;
use crate::theme::*;
use crate::ui::dialog;
use crate::ui::motion::HoverState;
use crate::ui::pages::settings::SettingsTab;
use crate::ui::version::DetailTab;
use crate::versions::{self, VersionEntry};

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
    pub(crate) instance_detail: bool,
    pub(crate) instance_nav_forward: bool,
    pub(crate) dir_menu_open: bool,
    pub(crate) rename_open: bool,
    pub(crate) game_dir_name: String,
    pub(crate) rename_target: Option<String>,
    pub(crate) pending_delete: Option<(String, String)>,
    pub(crate) settings_tab: SettingsTab,
    pub(crate) open_select: Option<SharedString>,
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
    pub(crate) jvm_focused: bool,
    pub(crate) game_focused: bool,
    pub(crate) motd_focused: bool,
    pub(crate) dl_urls_focused: bool,
    pub(crate) tool_status_input: Entity<InputState>,
    pub(crate) motd_input: Entity<TextareaState>,
    pub(crate) motd_text: String,
    pub(crate) tool_dl_urls_input: Entity<TextareaState>,
    pub(crate) tool_dl_dir_input: Entity<InputState>,
    pub(crate) tool_dl_max_files: u32,
    pub(crate) tool_dl_segments: u32,
    pub(crate) tool_give_input: Entity<InputState>,
    pub(crate) tool_entity_input: Entity<InputState>,
    pub(crate) tool_command_input: Entity<InputState>,
    pub(crate) tool_seed_input: Entity<InputState>,
    pub(crate) tool_status_edition: String,
    pub(crate) mem_slider: Entity<SliderState>,
    pub(crate) threads_slider: Entity<SliderState>,
    pub(crate) speed_slider: Entity<SliderState>,
    pub(crate) settings_tool: Option<usize>,
    pub(crate) tool_nav_forward: bool,
    pub(crate) rename_error: Option<String>,
    pub(crate) rename_state: Entity<InputState>,
    pub(crate) search_results: Vec<crate::community::Project>,
    pub(crate) search_error: Option<String>,
    pub(crate) searching: bool,
    pub(crate) palette: Palette,
    pub(crate) theme_kind: ThemeKind,
    pub(crate) auth_mode: AuthMode,
    pub(crate) offline: OfflineAccounts,
    pub(crate) offline_input: Entity<InputState>,
    pub(crate) offline_open: bool,
    pub(crate) offline_focused: bool,
    pub(crate) offline_focus_key: u64,
    pub(crate) chevron_key: u64,
    pub(crate) hover_states: HashMap<SharedString, HoverState>,
    pub(crate) avatar: Option<Arc<RenderImage>>,
    pub(crate) settings: Settings,
    pub(crate) versions: Vec<VersionEntry>,
    pub(crate) sys_log: Vec<String>,
    pub(crate) selected: Option<usize>,
    pub(crate) last_action: String,
    pub(crate) _subs: Vec<Subscription>,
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
        let tool_dl_dir_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.download.saveDirPlaceholder").to_string())
        });
        let tool_give_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("minecraft:diamond_sword".to_string())
        });
        let tool_entity_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("minecraft:zombie".to_string()));
        let tool_command_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("/give @p diamond 1".to_string()));
        let tool_seed_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("tools.seedmap.seedPlaceholder").to_string())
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
        subs.push(cx.subscribe_in(
            &instance_search,
            window,
            |_, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        for (input, _) in [(&launch_title_input, ())] {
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
        let mut shell = Self {
            active: Nav::Launch,
            detail_tab: DetailTab::Worlds,
            game_dir,
            detail_items: Vec::new(),
            search_input,
            instance_search,
            instance_expanded: true,
            instance_detail: false,
            instance_nav_forward: true,
            dir_menu_open: false,
            rename_open: false,
            game_dir_name,
            rename_target: None,
            pending_delete: None,
            settings_tab: SettingsTab::Launch,
            open_select: None,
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
            jvm_focused: false,
            game_focused: false,
            motd_focused: false,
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
            tool_dl_segments: 8,
            tool_give_input,
            tool_entity_input,
            tool_command_input,
            tool_seed_input,
            settings_tool: None,
            tool_nav_forward: true,
            rename_error: None,
            rename_state,
            search_results: Vec::new(),
            search_error: None,
            searching: false,
            palette,
            theme_kind,
            auth_mode: AuthMode::Offline,
            offline,
            offline_input,
            offline_open: false,
            offline_focused: false,
            offline_focus_key: 0,
            chevron_key: 0,
            hover_states: HashMap::new(),
            avatar,
            settings,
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
        self.versions = crate::versions::scan_versions(&self.game_dir);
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

    fn delete_dialog(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let Some((_, name)) = self.pending_delete.clone() else {
            return div().into_any_element();
        };
        let body = div()
            .text_size(px(font::SM))
            .text_color(rgba(self.palette.text_secondary))
            .child(t!("settings.version.setup.deleteConfirm", name = name).to_string());
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                cx.listener(|this, _, _, cx| {
                    this.pending_delete = None;
                    cx.notify();
                }),
            ),
            dialog::confirm_button(
                t!("settings.version.setup.delete").to_string(),
                &self.palette,
                cx.listener(|this, _, _, cx| {
                    if let Some((kind, name)) = this.pending_delete.take() {
                        this.delete_resource(&kind, &name);
                    }
                    cx.notify();
                }),
            ),
        ];
        dialog::overlay(
            dialog::DialogSpec {
                title: t!("settings.version.setup.deleteTitle").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.palette,
            cx.listener(|this, _, _, cx| {
                this.pending_delete = None;
                cx.notify();
            }),
        )
    }

    pub(crate) fn refresh_detail_items(&mut self) {
        let Some(dir) = self.current_version_dir() else {
            self.detail_items.clear();
            return;
        };
        self.detail_items = crate::resources::scan_resources(&dir, self.detail_tab.dir_name());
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

    fn rename_dialog(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(crate::ui::controls::text_field(self, &self.rename_state))
            .child(if let Some(err) = self.rename_error.clone() {
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(0xE5484DFF))
                    .child(err)
                    .into_any_element()
            } else {
                div().into_any_element()
            });
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                cx.listener(|this, _, _, cx| {
                    this.rename_open = false;
                    cx.notify();
                }),
            ),
            dialog::confirm_button(
                t!("settings.version.setup.common.confirm").to_string(),
                &self.palette,
                cx.listener(|this, _, _, cx| {
                    let name = this.rename_state.read(cx).value().trim().to_string();
                    let Some(path) = this.rename_target.clone() else {
                        return;
                    };
                    match this.settings.rename_dir(&path, &name) {
                        Ok(()) => {
                            this.settings.save();
                            this.game_dir_name = name;
                            this.rename_open = false;
                            this.rename_error = None;
                        }
                        Err(err) => this.rename_error = Some(err),
                    }
                    cx.notify();
                }),
            ),
        ];
        dialog::overlay(
            dialog::DialogSpec {
                title: t!("settings.version.select.rename").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.palette,
            cx.listener(|this, _, _, cx| {
                this.rename_open = false;
                cx.notify();
            }),
        )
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
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgba(self.palette.surface_page))
            .rounded(px(radius::XL))
            .overflow_hidden()
            .text_color(rgba(self.palette.text_secondary))
            .child(self.titlebar(cx))
            .child(self.content(window, cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.start_online_close(cx);
                }),
            )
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
    }
}
