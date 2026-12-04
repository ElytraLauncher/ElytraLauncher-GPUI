//! 设置页与全局自动任务的 UI 状态。

use std::collections::HashMap;

use gpui_kit::Entity;

use crate::ui::ds::input::InputState;
use crate::ui::pages::settings::SettingsTab;

pub(crate) struct SettingsUiState {
    pub tab: SettingsTab,
    pub auto_cmd_inputs: HashMap<u64, Entity<InputState>>,
    pub auto_timeout_inputs: HashMap<u64, Entity<InputState>>,
    pub auto_worlds: Vec<String>,
    pub auto_next_step_id: u64,
}
