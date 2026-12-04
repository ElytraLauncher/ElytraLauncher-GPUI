//! 下载页与下载设置的 UI 状态。

use gpui_kit::{Entity, ScrollHandle};

use crate::ui::ds::input::InputState;
use crate::ui::ds::slider::SliderState;
use crate::ui::pages::download::DownloadTab;

pub(crate) struct DownloadState {
    pub tab: DownloadTab,
    pub expanded: [bool; 4],
    pub closing: Option<usize>,
    pub visible: [usize; 4],
    pub detail_open: bool,
    pub detail_closing: bool,
    pub urls_focused: bool,
    pub error: Option<String>,
    pub scroll: ScrollHandle,
    pub cf_key_input: Entity<InputState>,
    pub threads_slider: Entity<SliderState>,
    pub speed_slider: Entity<SliderState>,
}
