//! 应用根状态 `Shell`：字段为单一事实源，行为分散在 `app/*` 的 `impl Shell` 中。
//! UI 根入口在 `crate::ui::root`。

pub(crate) mod boot;
mod close;
mod dialogs;
mod navigation;
mod overlays;
pub(crate) mod popups;
mod ui_state;

pub(crate) use ui_state::{LogState, WindowUiState};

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
    pub(crate) settings: Settings,
    pub(crate) settings_ui: settings::SettingsUiState,
    pub(crate) window: WindowUiState,
    pub(crate) log: LogState,
    pub(crate) tools_ui: tools::ToolsUiState,
    pub(crate) online: online::OnlineUiState,
    pub(crate) update: update::UpdateUiState,
    pub(crate) last_action: String,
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
        self.log.sys_log.push(line);
        if self.log.sys_log.len() > 8 {
            self.log.sys_log.drain(..self.log.sys_log.len() - 8);
        }
    }
}
