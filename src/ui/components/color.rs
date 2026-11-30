//! 工具页颜色色块。

use gpui_kit::*;

use crate::ui::ds::tone::Tone;
use crate::ui::theme::*;

/// 固定尺寸色块；调用方继续挂 `.on_click(...)`。
pub(crate) fn color_swatch(
    id: impl Into<SharedString>,
    color: u32,
    active: bool,
    size: f32,
    cx: &App,
) -> Stateful<Div> {
    let border = if active {
        Tone::Brand.color(cx)
    } else {
        Tone::Neutral.color(cx)
    };
    let mut swatch = div()
        .id(id.into())
        .size(px(size))
        .rounded(px(radius::XXS))
        .bg(rgba(color))
        .border_color(rgba(border))
        .cursor_pointer();
    swatch = if active {
        swatch.border_2()
    } else {
        swatch.border_1()
    };
    swatch
}
