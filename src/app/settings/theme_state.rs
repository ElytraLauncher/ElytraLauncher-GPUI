//! 主题与外观的 UI 状态。

use gpui_kit::{Corners, Pixels};

use crate::app::settings::appearance::ThemeEditor;
use crate::ui::theme::{Palette, ThemeKind, ThemeMode};

pub(crate) struct ThemeState {
    pub palette: Palette,
    pub kind: ThemeKind,
    pub custom_id: Option<String>,
    pub mode: ThemeMode,
    pub editor: Option<ThemeEditor>,
    pub delete_target: Option<String>,
    pub system_dark: bool,
    pub anim: u64,
    pub chevron_key: u64,
    pub window_corners: Corners<Pixels>,
}
