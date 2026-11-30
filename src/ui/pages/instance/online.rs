//! 实例设置底部联机面板：EasyTier 主机/加入与状态快照。

use crate::ui::ds::divider::Divider;
use crate::ui::ds::hover::HoverRoot;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::surface::{Surface, hover_row};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::{Tone, dot};
use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, icon_action,
};
use crate::ui::components::controls;
use crate::ui::theme::*;

pub(crate) fn online_panel(shell: &Shell, cx: &mut Context<Shell>) -> AnyElement {
    let expanded = shell.accounts.online_expanded;
    let closing = shell.accounts.online_closing;
    let host_tab = shell.accounts.online_tab == 0;
    let view = &shell.online_session.view;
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
                .with_animation(
                    SharedString::from(format!("online-chevron-{expanded}")),
                    Animation::new(motion::FAST).with_easing(motion::ease),
                    move |icon, delta| {
                        let angle = if expanded {
                            std::f32::consts::PI * delta
                        } else {
                            std::f32::consts::PI * (1.0 - delta)
                        };
                        icon.rotate(radians(angle))
                    },
                ),
        );

    let popover = if expanded {
        let primary = |id: &'static str, icon: IconName, label: String, cx: &mut Context<Shell>| {
            action_button(
                shell,
                SharedString::from(id),
                Some(icon),
                label,
                ButtonTone::Primary,
                ButtonSize::Md,
                false,
                cx,
            )
        };
        let secondary =
            |id: &'static str, icon: IconName, label: String, cx: &mut Context<Shell>| {
                action_button(
                    shell,
                    SharedString::from(id),
                    Some(icon),
                    label,
                    ButtonTone::Secondary,
                    ButtonSize::Md,
                    false,
                    cx,
                )
            };
        let tab = |host: bool, label: String, cx: &mut Context<Shell>| -> HoverRoot {
            let active = host_tab == host;
            let mut row = hover_row(
                if host {
                    "online-tab-host"
                } else {
                    "online-tab-join"
                },
                cx,
            )
            .flex_1()
            .h(px(30.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::SM))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.accounts.online_tab = if host { 0 } else { 1 };
                cx.notify();
            }));
            if active {
                row = row.child(
                    Surface::card()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .rounded(px(radius::SM))
                        .border_0(),
                );
            }
            row.child(
                Text::new(label)
                    .size(TextSize::Base)
                    .weight(FontWeight::MEDIUM)
                    .tone(if active {
                        TextTone::Brand
                    } else {
                        TextTone::Secondary
                    }),
            )
        };
        let settings_link = div()
            .id("online-open-settings")
            .flex()
            .items_center()
            .gap(px(spacing::N4))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.active = crate::app::Nav::Settings;
                this.settings_tab = crate::ui::pages::settings::SettingsTab::Online;
                this.accounts.online_expanded = false;
                cx.notify();
            }))
            .child(
                Text::new(t!("tools.online.openOnlineSettings").to_string())
                    .tone(TextTone::Brand)
                    .size(TextSize::Xs),
            );

        let mut status_area = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(spacing::N8))
            .py(px(spacing::N8))
            .child(dot(
                if active { Tone::Brand } else { Tone::Neutral },
                size::STATUS_DOT,
                cx,
            ))
            .child(
                Text::new(status.clone())
                    .tone(TextTone::Secondary)
                    .size(TextSize::Sm)
                    .weight(FontWeight::MEDIUM),
            );
        if active {
            status_area = status_area.child(
                Text::new(match view.path.as_deref() {
                    Some("direct") => format!(
                        "{} {}",
                        t!("tools.online.pathDirect"),
                        view.latency_ms
                            .map(|ms| t!("tools.online.pathLatency", ms = ms.to_string())
                                .to_string())
                            .unwrap_or_default()
                    ),
                    Some("relay") => format!(
                        "{} {}",
                        t!("tools.online.pathRelay"),
                        view.latency_ms
                            .map(|ms| t!("tools.online.pathLatency", ms = ms.to_string())
                                .to_string())
                            .unwrap_or_default()
                    ),
                    _ => String::new(),
                })
                .tone(TextTone::Tertiary)
                .size(TextSize::Xs)
                .flex_none(),
            );
        }

        let host_blocked = view.is_joining();
        let join_blocked = view.is_hosting();
        let busy = view.busy;
        let mut host_actions = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(spacing::N8));
        if view.is_hosting() {
            if !view.room_code.is_empty() {
                host_actions = host_actions.child(
                    secondary(
                        "online-copy-room",
                        IconName::Copy,
                        t!("tools.online.copyRoomCode").to_string(),
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.online_copy_room(cx))),
                );
            }
            host_actions = host_actions.child(
                secondary(
                    "online-stop",
                    IconName::Unplug,
                    t!("tools.online.stop").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.online_stop(cx))),
            );
        } else if view.is_idle() {
            host_actions = host_actions.child(
                primary(
                    "online-start-host",
                    IconName::Link,
                    if busy {
                        t!("tools.online.startingHost").to_string()
                    } else {
                        t!("tools.online.startHost").to_string()
                    },
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.online_start_host(cx))),
            );
        }
        let host_section = div()
            .flex()
            .flex_col()
            .py(px(spacing::N12))
            .child(
                Text::new(t!("tools.online.hostSection").to_string())
                    .tone(TextTone::Primary)
                    .size(TextSize::Md)
                    .weight(FontWeight::SEMIBOLD)
                    .mb(px(spacing::N4)),
            )
            .child(
                Text::new(t!("tools.online.hostDesc1").to_string())
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs)
                    .mb(px(spacing::N8)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.online.hostDesc2").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs)
                            .flex_1(),
                    )
                    .child(settings_link),
            )
            .children(host_blocked.then(|| {
                Text::new(t!("tools.online.hostingInProgress").to_string())
                    .tone(TextTone::Warning)
                    .size(TextSize::Xs)
                    .mb(px(spacing::N8))
            }))
            .children((view.status == "waiting").then(|| {
                Text::new(t!("tools.online.waitingHint").to_string())
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs)
                    .mb(px(spacing::N8))
            }))
            .children(
                (view.status == "hosting" && !view.room_code.is_empty()).then(|| {
                    Surface::muted()
                        .mb(px(spacing::N8))
                        .px(px(spacing::N12))
                        .py(px(spacing::N8))
                        .rounded(px(radius::SM))
                        .border_0()
                        .child(
                            Text::new(view.room_code.clone())
                                .tone(TextTone::Brand)
                                .size(TextSize::Md)
                                .font_family("Consolas"),
                        )
                }),
            )
            .children(view.error_host.clone().map(|error| {
                Text::new(error)
                    .tone(TextTone::Danger)
                    .size(TextSize::Xs)
                    .mb(px(spacing::N8))
            }))
            .child(host_actions);

        let join_actions = if view.is_joining() {
            secondary(
                "online-stop-join",
                IconName::Unplug,
                t!("tools.online.stop").to_string(),
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.online_stop(cx)))
        } else {
            primary(
                "online-join",
                IconName::Link,
                if busy {
                    t!("tools.online.joining").to_string()
                } else {
                    t!("tools.online.join").to_string()
                },
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.online_join(cx)))
        };
        let join_section = div()
            .flex()
            .flex_col()
            .py(px(spacing::N12))
            .child(
                Text::new(t!("tools.online.joinSection").to_string())
                    .tone(TextTone::Primary)
                    .size(TextSize::Md)
                    .weight(FontWeight::SEMIBOLD)
                    .mb(px(spacing::N4)),
            )
            .child(
                Text::new(t!("tools.online.joinDesc").to_string())
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs)
                    .mb(px(spacing::N8)),
            )
            .children(join_blocked.then(|| {
                Text::new(t!("tools.online.joiningInProgress").to_string())
                    .tone(TextTone::Warning)
                    .size(TextSize::Xs)
                    .mb(px(spacing::N8))
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N10))
                    .py(px(spacing::N5))
                    .child(
                        Text::new(t!("tools.online.roomCode").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Base)
                            .w(px(size::ROOM_LABEL_W)),
                    )
                    .child(div().flex_1().child(controls::text_field(
                        shell,
                        &shell.accounts.online_room_input,
                    ))),
            )
            .children((view.is_joining() && view.local_port.is_some()).then(|| {
                let port = view.local_port.unwrap_or_default();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N2))
                    .mb(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.online.roomDisplayName").to_string())
                            .tone(TextTone::Brand)
                            .size(TextSize::Sm),
                    )
                    .child(
                        Text::new(
                            t!("tools.online.joiningHint", port = port.to_string()).to_string(),
                        )
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs),
                    )
            }))
            .children(view.error_guest.clone().map(|error| {
                Text::new(error)
                    .tone(TextTone::Danger)
                    .size(TextSize::Xs)
                    .mb(px(spacing::N8))
            }))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .pt(px(spacing::N8))
                    .child(join_actions),
            );

        let players = if view.players.is_empty() {
            div().into_any_element()
        } else {
            let rows: Vec<AnyElement> = view
                .players
                .iter()
                .map(|player| {
                    let role = match player.kind {
                        elytra_online::ProfileKind::Host => t!("tools.online.roleHost").to_string(),
                        elytra_online::ProfileKind::Local => {
                            t!("tools.online.roleSelf").to_string()
                        }
                        elytra_online::ProfileKind::Guest => {
                            t!("tools.online.roleGuest").to_string()
                        }
                    };
                    Surface::muted()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N6))
                        .px(px(spacing::N6))
                        .py(px(spacing::N3))
                        .rounded(px(radius::XS))
                        .border_0()
                        .child(dot(
                            match player.kind {
                                elytra_online::ProfileKind::Host => Tone::Brand,
                                _ => Tone::Neutral,
                            },
                            6.,
                            cx,
                        ))
                        .child(
                            Text::new(player.name.clone())
                                .tone(TextTone::Primary)
                                .size(TextSize::Xs)
                                .flex_1()
                                .min_w(px(0.))
                                .truncate(),
                        )
                        .child(
                            Text::new(role)
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Xxs)
                                .flex_none(),
                        )
                        .into_any_element()
                })
                .collect();
            div()
                .flex()
                .flex_col()
                .child(Divider::horizontal())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N4))
                        .pt(px(spacing::N10))
                        .child(
                            Text::new(
                                t!(
                                    "tools.online.players",
                                    count = view.players.len().to_string()
                                )
                                .to_string(),
                            )
                            .tone(TextTone::Secondary)
                            .size(TextSize::Xs)
                            .weight(FontWeight::SEMIBOLD),
                        )
                        .child(div().flex().flex_col().gap(px(spacing::N2)).children(rows)),
                )
                .into_any_element()
        };

        deferred(
            Surface::card()
                .absolute()
                .bottom_full()
                .left(px(spacing::N8))
                .right(px(spacing::N8))
                .mb(px(spacing::N8))
                .rounded(px(radius::LG))
                .shadow_lg()
                .overflow_hidden()
                .child(
                    div()
                        .id("online-pop")
                        .max_h(px(size::ONLINE_POP_MAX_H))
                        .overflow_y_scroll()
                        .on_scroll(|_, _, cx| cx.stop_propagation())
                        .px(px(spacing::N14))
                        .py(px(spacing::N12))
                        .flex()
                        .flex_col()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .pb(px(spacing::N8))
                                .child(
                                    Text::new(t!("tools.online.title").to_string())
                                        .tone(TextTone::Primary)
                                        .size(TextSize::Sm)
                                        .weight(FontWeight::SEMIBOLD),
                                )
                                .child(
                                    icon_action(
                                        shell,
                                        "online-close",
                                        IconName::X,
                                        IconActionTone::Neutral,
                                        size::ICON_BOX_LG,
                                        cx,
                                    )
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.start_online_close(cx)),
                                    ),
                                ),
                        )
                        .child(Divider::horizontal())
                        .child(status_area)
                        .child(
                            Text::new(t!("tools.online.protocol").to_string())
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Xs)
                                .text_align(TextAlign::Right)
                                .mb(px(spacing::N6)),
                        )
                        .children((view.path.as_deref() == Some("relay")).then(|| {
                            Text::new(t!("tools.online.relayWarning").to_string())
                                .tone(TextTone::Warning)
                                .size(TextSize::Xs)
                                .mb(px(spacing::N6))
                        }))
                        .child(
                            Surface::muted()
                                .flex()
                                .gap(px(spacing::N4))
                                .p(px(spacing::N4))
                                .mb(px(spacing::N2))
                                .rounded(px(radius::MD))
                                .border_0()
                                .child(tab(true, t!("tools.online.hostSection").to_string(), cx))
                                .child(tab(false, t!("tools.online.joinSection").to_string(), cx)),
                        )
                        .child(Divider::horizontal())
                        .child(shell.switch_in_horizontal(
                            SharedString::from(format!("online-tab-{host_tab}")),
                            div().w_full().child(if host_tab {
                                host_section.into_any_element()
                            } else {
                                join_section.into_any_element()
                            }),
                            host_tab,
                        ))
                        .child(players),
                )
                .with_animation(
                    SharedString::from(if closing {
                        "online-pop-out"
                    } else {
                        "online-pop"
                    }),
                    Animation::new(motion::NORMAL).with_easing(motion::ease),
                    move |el, delta| {
                        if closing {
                            el.opacity(1.0 - delta).mt(px(4.0 * delta))
                        } else {
                            el.opacity(delta).mt(px(4.0 * (1.0 - delta)))
                        }
                    },
                ),
        )
        .into_any_element()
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
