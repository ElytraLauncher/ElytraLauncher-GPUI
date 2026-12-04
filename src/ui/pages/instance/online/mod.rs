//! 实例设置底部联机面板：EasyTier 主机/加入与状态快照。

use crate::ui::ds::divider::Divider;
use crate::ui::ds::hover::HoverRoot;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::surface::{Surface, hover_row};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::{Tone, dot};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::controls;
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::theme::*;

mod popover;

use popover::online_popover;

pub(crate) fn online_panel(shell: &Shell, cx: &mut Context<Shell>) -> AnyElement {
    let expanded = shell.accounts.online_expanded;
    let view = &shell.online.session.view;
    let status = view.status_label();
    let active = !view.is_idle();
    let trigger = hover_row("online-header", cx)
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .h(px(size::ONLINE_HEADER_H))
        .px(px(spacing::N12))
        .rounded(px(0.))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(|this, _, _, cx| {
            if this.accounts.online_expanded {
                this.start_online_close(cx);
            } else {
                this.accounts.online_expanded = true;
                cx.notify();
            }
        }))
        .child(
            Icon::new(IconName::Users)
                .size(px(size::ICON_SM))
                .text_color(rgba(Tone::Neutral.color(cx))),
        )
        .child(
            Text::new(t!("tools.online.title").to_string())
                .tone(TextTone::Secondary)
                .size(TextSize::Sm)
                .weight(FontWeight::MEDIUM),
        )
        .child(
            Text::new(status.clone())
                .tone(TextTone::Tertiary)
                .size(TextSize::Xs)
                .flex_1(),
        )
        .child(dot(
            if active { Tone::Brand } else { Tone::Neutral },
            size::STATUS_DOT,
            cx,
        ))
        .child(
            Icon::new(IconName::ChevronDown)
                .size(px(size::ICON_SM))
                .text_color(rgba(Tone::Neutral.color(cx)))
                .rotate(radians(if expanded { std::f32::consts::PI } else { 0.0 })),
        );

    let popover = if expanded {
        online_popover(shell, cx)
    } else {
        div().into_any_element()
    };
    div()
        .relative()
        .flex_shrink_0()
        .child(Divider::horizontal())
        .child(trigger)
        .child(popover)
        .into_any_element()
}
