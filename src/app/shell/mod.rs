//! 应用根状态 `Shell`：字段为单一事实源，行为分散在 `app/*` 的 `impl Shell` 中。
//! UI 根入口在 `crate::ui::root`。

pub(crate) mod boot;
mod close;
mod dialogs;
mod navigation;
mod overlays;
pub(crate) mod popups;

use super::*;

pub(crate) struct Shell {
    pub(crate) launch: launch::LaunchState,
    pub(crate) accounts: account::AccountState,
    pub(crate) tools: tools::ToolsState,
    pub(crate) skin: skin::SkinState,
    pub(crate) install: install::InstallState,
    pub(crate) instance: instance::InstanceState,
    pub(crate) community: community::CommunityState,
    pub(crate) download: download::DownloadState,
    pub(crate) theme: settings::ThemeState,
    pub(crate) jdk: settings::JdkState,
    pub(crate) maps: maps::MapsState,
    pub(crate) popup: shell::popups::PopupState,
    pub(crate) toast: toast::ToastState,
    /// 本地整合包与既有实例冲突时等待用户选择更新/新建。
    pub(crate) modpack_choice: Option<install::modpack::ModpackChoice>,
    pub(crate) interrupted_tasks: Vec<elytra_domain::task::store::InterruptedJob>,
    pub(crate) interrupted_loading: bool,
    pub(crate) active: Nav,
    pub(crate) viewport_width: f32,
    pub(crate) launch_tab: LaunchTab,
    pub(crate) game_dir: PathBuf,
    pub(crate) versions: Vec<VersionEntry>,
    pub(crate) selected: Option<usize>,
    pub(crate) settings_tab: SettingsTab,
    pub(crate) settings: Settings,
    pub(crate) dialog_closing: Option<&'static str>,
    pub(crate) close_confirm_open: bool,
    pub(crate) close_remember: bool,
    pub(crate) allow_quit: bool,
    pub(crate) tray_available: bool,
    pub(crate) last_back: Option<std::time::Instant>,
    pub(crate) auto_cmd_inputs: HashMap<u64, Entity<InputState>>,
    pub(crate) auto_timeout_inputs: HashMap<u64, Entity<InputState>>,
    pub(crate) auto_worlds: Vec<String>,
    pub(crate) auto_next_step_id: u64,
    pub(crate) tools_tab: usize,
    pub(crate) tool_prev: Option<usize>,
    pub(crate) tool_transition_gen: u64,
    pub(crate) online_checks: Vec<OnlineNodeCheck>,
    pub(crate) online_session: online::OnlineState,
    pub(crate) online_checking: bool,
    pub(crate) update_state: UpdateState,
    pub(crate) update_info: Option<LauncherUpdateInfo>,
    pub(crate) update_error: Option<String>,
    pub(crate) update_download: UpdateDownloadState,
    pub(crate) sys_log: Vec<String>,
    pub(crate) log_text: Option<String>,
    pub(crate) log_loading: bool,
    pub(crate) last_action: String,
    pub(crate) focus_handle: FocusHandle,
    pub(crate) _subs: Vec<Subscription>,
}

impl Shell {
    pub(crate) fn effective_theme_mode(&self) -> ThemeMode {
        match self.theme.mode {
            ThemeMode::System => {
                if self.theme.system_dark {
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
