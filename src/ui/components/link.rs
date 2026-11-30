//! 外链文本：统一品牌色、图标和打开行为。

use crate::ui::ds::icon::Icon;
use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

pub(crate) fn text_link(
    shell: &Shell,
    id: impl Into<SharedString>,
    label: String,
    url: &str,
    icon: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let url = url.to_string();
    let mut link = div()
        .id(id.into())
        .flex()
        .items_center()
        .gap(px(spacing::N3))
        .cursor_pointer()
        .text_size(px(font::SM))
        .text_color(rgba(shell.palette.brand))
        .on_click(cx.listener(move |_this, _, _, cx| {
            cx.open_url(&url);
            cx.notify();
        }))
        .child(label);
    if icon {
        link = link.child(
            Icon::new(IconName::ExternalLink)
                .size(px(size::ICON_XS))
                .text_color(rgba(shell.palette.brand)),
        );
    }
    link.into_any_element()
}
