//! 工具页颜色色块。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

/// 固定尺寸色块；调用方继续挂 `.on_click(...)`。
pub(crate) fn color_swatch(
    shell: &Shell,
    id: impl Into<SharedString>,
    color: u32,
    active: bool,
    size: f32,
) -> Stateful<Div> {
    let mut swatch = div()
        .id(id.into())
        .size(px(size))
        .rounded(px(radius::XXS))
        .bg(rgba(color))
        .border_color(rgba(if active {
            shell.palette.brand
        } else {
            shell.palette.border_strong
        }))
        .cursor_pointer();
    swatch = if active {
        swatch.border_2()
    } else {
        swatch.border_1()
    };
    swatch
}
