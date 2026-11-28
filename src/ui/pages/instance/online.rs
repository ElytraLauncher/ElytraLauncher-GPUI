//! 实例设置底部联机面板：EasyTier 主机/加入与状态快照。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, icon_action,
};
use crate::ui::components::controls;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

pub(crate) fn online_panel(shell: &Shell, cx: &mut Context<Shell>) -> AnyElement {
    let palette = shell.palette;
    let expanded = shell.accounts.online_expanded;
    let closing = shell.accounts.online_closing;
    let host_tab = shell.accounts.online_tab == 0;
    let view = &shell.online_session.view;
    let status = view.status_label();
    let active = !view.is_idle();
    let dot_color = if active {
        palette.brand
    } else {
        palette.text_tertiary
    };
    let trigger = shell
        .hoverable(
            "online-header",
            HoverConfig::new()
                .bg(palette.surface_card, palette.surface_hover)
                .radius(0.0),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .h(px(size::ONLINE_HEADER_H))
        .px(px(spacing::N12))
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
                .text_color(rgba(palette.text_secondary)),
        )
        .child(
            div()
                .text_size(px(font::SM))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba(palette.text_secondary))
                .child(t!("tools.online.title").to_string()),
        )
        .child(
            div()
                .flex_1()
                .text_size(px(font::XS))
                .text_color(rgba(palette.text_tertiary))
                .child(status.clone()),
        )
        .child(
            div()
                .size(px(size::STATUS_DOT))
                .rounded_full()
                .bg(rgba(dot_color)),
        )
        .child(
            Icon::new(IconName::ChevronDown)
                .size(px(size::ICON_SM))
                .text_color(rgba(palette.text_tertiary))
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
        let tab = |host: bool, label: String, cx: &mut Context<Shell>| -> Stateful<Div> {
            let active = host_tab == host;
            div()
                .id(SharedString::from(if host {
                    "online-tab-host"
                } else {
                    "online-tab-join"
                }))
                .flex_1()
                .h(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .cursor_pointer()
                .text_size(px(font::BASE))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba(if active {
                    palette.brand
                } else {
                    palette.text_secondary
                }))
                .bg(rgba(if active {
                    palette.surface_card
                } else {
                    color::TRANSPARENT
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.accounts.online_tab = if host { 0 } else { 1 };
                    cx.notify();
                }))
                .child(label)
        };
        let settings_link = div()
            .id("online-open-settings")
            .flex()
            .items_center()
            .gap(px(spacing::N4))
            .cursor_pointer()
            .text_size(px(font::XS))
            .text_color(rgba(palette.brand))
            .on_click(cx.listener(|this, _, _, cx| {
                this.active = crate::app::Nav::Settings;
                this.settings_tab = crate::ui::pages::settings::SettingsTab::Online;
                this.accounts.online_expanded = false;
                cx.notify();
            }))
            .child(t!("tools.online.openOnlineSettings").to_string());

        let mut status_area = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(spacing::N8))
            .py(px(spacing::N8))
            .child(
                div()
                    .size(px(size::STATUS_DOT))
                    .rounded_full()
                    .bg(rgba(dot_color)),
            )
            .child(
                div()
                    .text_size(px(font::SM))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(palette.text_secondary))
                    .child(status.clone()),
            );
        if active {
            status_area = status_area.child(
                div()
                    .flex_none()
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_tertiary))
                    .child(match view.path.as_deref() {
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
                    }),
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
            .border_t_1()
            .border_color(rgba(palette.border_default))
            .child(
                div()
                    .text_size(px(font::MD))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(palette.text_primary))
                    .mb(px(spacing::N4))
                    .child(t!("tools.online.hostSection").to_string()),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_tertiary))
                    .mb(px(spacing::N8))
                    .child(t!("tools.online.hostDesc1").to_string()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(font::XS))
                            .text_color(rgba(palette.text_tertiary))
                            .child(t!("tools.online.hostDesc2").to_string()),
                    )
                    .child(settings_link),
            )
            .children(host_blocked.then(|| {
                div()
                    .mb(px(spacing::N8))
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.warning))
                    .child(t!("tools.online.hostingInProgress").to_string())
            }))
            .children((view.status == "waiting").then(|| {
                div()
                    .mb(px(spacing::N8))
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("tools.online.waitingHint").to_string())
            }))
            .children(
                (view.status == "hosting" && !view.room_code.is_empty()).then(|| {
                    div()
                        .mb(px(spacing::N8))
                        .px(px(spacing::N12))
                        .py(px(spacing::N8))
                        .rounded(px(radius::SM))
                        .bg(rgba(palette.surface_hover))
                        .font_family("Consolas")
                        .text_size(px(font::MD))
                        .text_color(rgba(palette.brand))
                        .child(view.room_code.clone())
                }),
            )
            .children(view.error_host.clone().map(|error| {
                div()
                    .mb(px(spacing::N8))
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.danger))
                    .child(error)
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
            .border_t_1()
            .border_color(rgba(palette.border_default))
            .child(
                div()
                    .text_size(px(font::MD))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(palette.text_primary))
                    .mb(px(spacing::N4))
                    .child(t!("tools.online.joinSection").to_string()),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_tertiary))
                    .mb(px(spacing::N8))
                    .child(t!("tools.online.joinDesc").to_string()),
            )
            .children(join_blocked.then(|| {
                div()
                    .mb(px(spacing::N8))
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.warning))
                    .child(t!("tools.online.joiningInProgress").to_string())
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N10))
                    .py(px(spacing::N5))
                    .child(
                        div()
                            .w(px(size::ROOM_LABEL_W))
                            .text_size(px(font::BASE))
                            .text_color(rgba(palette.text_secondary))
                            .child(t!("tools.online.roomCode").to_string()),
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
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.brand))
                            .child(t!("tools.online.roomDisplayName").to_string()),
                    )
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(palette.text_tertiary))
                            .child(
                                t!("tools.online.joiningHint", port = port.to_string()).to_string(),
                            ),
                    )
            }))
            .children(view.error_guest.clone().map(|error| {
                div()
                    .mb(px(spacing::N8))
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.danger))
                    .child(error)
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
                    let color = match player.kind {
                        elytra_online::ProfileKind::Host => palette.brand,
                        _ => palette.text_tertiary,
                    };
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N6))
                        .px(px(spacing::N6))
                        .py(px(spacing::N3))
                        .rounded(px(radius::XS))
                        .bg(rgba(palette.surface_hover))
                        .child(div().size(px(6.)).rounded_full().bg(rgba(color)))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(font::XS))
                                .text_color(rgba(palette.text_primary))
                                .child(player.name.clone()),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(font::XXS))
                                .text_color(rgba(palette.text_tertiary))
                                .child(role),
                        )
                        .into_any_element()
                })
                .collect();
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N4))
                .pt(px(spacing::N10))
                .border_t_1()
                .border_color(rgba(palette.border_default))
                .child(
                    div()
                        .text_size(px(font::XS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.text_secondary))
                        .child(
                            t!(
                                "tools.online.players",
                                count = view.players.len().to_string()
                            )
                            .to_string(),
                        ),
                )
                .child(div().flex().flex_col().gap(px(spacing::N2)).children(rows))
                .into_any_element()
        };

        deferred(
            div()
                .id("online-pop")
                .absolute()
                .bottom_full()
                .left(px(spacing::N8))
                .right(px(spacing::N8))
                .mb(px(spacing::N8))
                .max_h(px(size::ONLINE_POP_MAX_H))
                .overflow_y_scroll()
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .px(px(spacing::N14))
                .py(px(spacing::N12))
                .bg(rgba(palette.surface_card))
                .border_1()
                .border_color(rgba(palette.border_default))
                .rounded(px(radius::LG))
                .shadow_lg()
                .flex()
                .flex_col()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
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
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .pb(px(spacing::N8))
                        .border_b_1()
                        .border_color(rgba(palette.border_default))
                        .text_size(px(font::SM))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.text_primary))
                        .child(t!("tools.online.title").to_string())
                        .child(
                            icon_action(
                                shell,
                                "online-close",
                                IconName::X,
                                IconActionTone::Neutral,
                                size::ICON_BOX_LG,
                                cx,
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.start_online_close(cx))),
                        ),
                )
                .child(status_area)
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(palette.text_tertiary))
                        .text_align(TextAlign::Right)
                        .mb(px(spacing::N6))
                        .child(t!("tools.online.protocol").to_string()),
                )
                .children((view.path.as_deref() == Some("relay")).then(|| {
                    div()
                        .mb(px(spacing::N6))
                        .text_size(px(font::XS))
                        .text_color(rgba(palette.warning))
                        .child(t!("tools.online.relayWarning").to_string())
                }))
                .child(
                    div()
                        .flex()
                        .gap(px(spacing::N4))
                        .p(px(spacing::N4))
                        .mb(px(spacing::N2))
                        .rounded(px(radius::MD))
                        .bg(rgba(palette.surface_hover))
                        .child(tab(true, t!("tools.online.hostSection").to_string(), cx))
                        .child(tab(false, t!("tools.online.joinSection").to_string(), cx)),
                )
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
        .into_any_element()
    } else {
        div().into_any_element()
    };

    div()
        .relative()
        .flex_shrink_0()
        .border_t_1()
        .border_color(rgba(palette.border_default))
        .child(trigger)
        .child(popover)
        .into_any_element()
}
