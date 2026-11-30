//! 外链文本：统一品牌色、图标和打开行为。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

pub(crate) fn text_link(
    _shell: &Shell,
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
        .on_click(cx.listener(move |_this, _, _, cx| {
            cx.open_url(&url);
            cx.notify();
        }))
        .child(Text::new(label).size(TextSize::Sm).tone(TextTone::Brand));
    if icon {
        link = link.child(
            Icon::new(IconName::ExternalLink)
                .size(px(size::ICON_XS))
                .text_color(rgba(Tone::Brand.color(cx))),
        );
    }
    link.into_any_element()
}
