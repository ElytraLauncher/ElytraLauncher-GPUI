//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::theme::*;

use crate::ui::components::controls;
use crate::ui::motion::HoverConfig;

impl Shell {
    pub(crate) fn settings_online_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let online_btn = |id: &'static str,
                          icon: Option<IconName>,
                          label: String,
                          action: controls::WindowActionHandler,
                          cx: &mut Context<Shell>|
         -> AnyElement {
            let mut button = ui_button(
                self,
                SharedString::from(format!("online-{id}")),
                ButtonTone::Secondary,
                false,
                cx,
            )
            .gap(px(spacing::N6))
            .h(px(size::BUTTON_H))
            .px(px(spacing::N14))
            .flex_none()
            .text_size(px(font::BASE));
            if let Some(icon) = icon {
                button = button.child(Icon::new(icon).size(px(size::ICON_SM)));
            }
            button
                .activate(cx, move |this, window, cx| {
                    action(this, window, cx);
                    cx.notify();
                })
                .child(label)
                .into_any_element()
        };
        let sec_title = |title: String| {
            div()
                .text_size(px(font::MD))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(palette.text_primary))
                .mb(px(spacing::N4))
                .child(title)
        };
        let sec_desc = |desc: String| {
            div()
                .w_full()
                .min_w(px(0.))
                .mb(px(spacing::N10))
                .text_size(px(font::SM))
                .line_height(relative(font::LH_NORMAL))
                .text_color(rgba(palette.text_tertiary))
                .child(desc)
        };

        let nodes = self.settings.online.nodes.clone();
        let node_rows: Vec<AnyElement> = nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .pl(px(spacing::N10))
                    .pr(px(spacing::N8))
                    .py(px(spacing::N6))
                    .bg(rgba(palette.surface_card))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .rounded(px(radius::SM))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .font_family("Consolas")
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.text_secondary))
                            .child(node.clone()),
                    )
                    .child(
                        if let Some(check) =
                            self.online_checks.iter().find(|check| &check.node == node)
                        {
                            let (label, color) = match check.status {
                                "ok" => (
                                    check.latency_ms.map_or_else(
                                        || t!("settings.online.nodeOk").to_string(),
                                        |ms| {
                                            t!("settings.online.nodeOkLatency", ms = ms.to_string())
                                                .to_string()
                                        },
                                    ),
                                    palette.brand,
                                ),
                                "unreachable" => (
                                    t!("settings.online.nodeUnreachable").to_string(),
                                    palette.danger,
                                ),
                                "invalid" => (
                                    t!("settings.online.nodeInvalid").to_string(),
                                    palette.danger,
                                ),
                                "not_node" => (
                                    t!("settings.online.nodeNotNode").to_string(),
                                    palette.danger,
                                ),
                                _ => (
                                    t!("settings.online.nodeUnchecked").to_string(),
                                    palette.text_tertiary,
                                ),
                            };
                            div()
                                .flex_none()
                                .text_size(px(font::SM))
                                .text_color(rgba(color))
                                .child(label)
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        },
                    )
                    .child(
                        self.hoverable(
                            SharedString::from(format!("online-node-del-{index}")),
                            HoverConfig::new()
                                .bg(color::TRANSPARENT, palette.danger_bg)
                                .fg(palette.text_tertiary, palette.danger)
                                .radius(radius::XS),
                            cx,
                        )
                        .size(px(size::ICON_BOX_LG))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::XS))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.settings.online.nodes.remove(index);
                            this.online_checks.clear();
                            this.settings.save();
                            this.persist_online_config();
                            cx.notify();
                        }))
                        .child(Icon::new(IconName::X).size(px(size::ICON_SM)))
                        .into_any_element(),
                    )
                    .into_any_element()
            })
            .collect();
        let empty = if nodes.is_empty() {
            div()
                .mt(px(spacing::N8))
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_tertiary))
                .child(t!("settings.online.noNodes").to_string())
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let add_node = online_btn(
            "add-node",
            Some(IconName::Plus),
            t!("settings.online.addNode").to_string(),
            std::rc::Rc::new(
                |this: &mut Shell, window: &mut Window, cx: &mut Context<Shell>| {
                    let value = this
                        .accounts
                        .online_node_input
                        .read(cx)
                        .value()
                        .trim()
                        .to_string();
                    if value.is_empty() {
                        return;
                    }
                    if this.settings.online.nodes.iter().any(|node| node == &value) {
                        this.push_sys_log(t!("settings.online.nodeExists").to_string());
                        return;
                    }
                    this.settings.online.nodes.push(value);
                    this.online_checks.clear();
                    this.settings.save();
                    this.persist_online_config();
                    this.accounts
                        .online_node_input
                        .update(cx, |state, cx| state.set_value("", window, cx));
                },
            ),
            cx,
        );
        let check_nodes = online_btn(
            "check",
            Some(IconName::SearchCheck),
            if self.online_checking {
                t!("settings.online.nodeChecking").to_string()
            } else {
                t!("settings.online.nodeCheck").to_string()
            },
            std::rc::Rc::new(
                |this: &mut Shell, _window: &mut Window, cx: &mut Context<Shell>| {
                    this.check_online_nodes(cx);
                },
            ),
            cx,
        );
        let save_nodes = online_btn(
            "save-nodes",
            Some(IconName::Save),
            t!("common.action.save").to_string(),
            std::rc::Rc::new(
                |this: &mut Shell, _window: &mut Window, _cx: &mut Context<Shell>| {
                    this.settings.save();
                    this.persist_online_config();
                    this.push_sys_log(t!("settings.online.savedConfig").to_string());
                },
            ),
            cx,
        );
        let coord_link = div()
            .id("online-coord-guide")
            .flex()
            .items_center()
            .gap(px(spacing::N4))
            .mb(px(spacing::N8))
            .cursor_pointer()
            .text_size(px(font::SM))
            .text_color(rgba(palette.brand))
            .on_click(cx.listener(|_this, _, _, cx| {
                cx.open_url("https://easytier.cn");
                cx.notify();
            }))
            .child(t!("settings.online.coordGuide").to_string())
            .child(Icon::new(IconName::ExternalLink).size(px(size::ICON_XS)));
        let coord_sec = div()
            .flex()
            .flex_col()
            .py(px(spacing::N12))
            .child(sec_title(t!("settings.online.coordTitle").to_string()))
            .child(sec_desc(
                t!(
                    "settings.online.coordDesc",
                    example = t!("settings.online.coordExample")
                )
                .to_string(),
            ))
            .child(coord_link)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(controls::text_field_sized(
                                self,
                                &self.accounts.online_node_input,
                                size::INPUT_H_LG,
                            )),
                    )
                    .child(add_node),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N6))
                    .mt(px(spacing::N8))
                    .children(node_rows)
                    .child(empty),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(spacing::N8))
                    .pt(px(spacing::N8))
                    .child(check_nodes)
                    .child(save_nodes),
            )
            .child(
                div()
                    .w_full()
                    .min_w(px(0.))
                    .mt(px(spacing::N8))
                    .text_size(px(font::SM))
                    .line_height(relative(font::LH_NORMAL))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("settings.online.nodeHint").to_string()),
            );

        let relay = controls::check_toggle(
            self,
            SharedString::from("online-relay"),
            self.settings.online.allow_relay,
            t!("settings.online.relayToggle").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if this.settings.online.allow_relay {
                this.settings.online.allow_relay = false;
                this.settings.save();
                this.persist_online_config();
            } else {
                this.close_all_transient_popups(cx);
                this.accounts.relay_confirm_open = true;
            }
            cx.notify();
        }));
        let relay_sec = div()
            .flex()
            .flex_col()
            .py(px(spacing::N12))
            .border_t_1()
            .border_color(rgba(palette.border_default))
            .child(sec_title(t!("settings.online.relayTitle").to_string()))
            .child(sec_desc(t!("settings.online.relayDesc").to_string()))
            .child(relay);

        let save_motd = online_btn(
            "save-motd",
            Some(IconName::Save),
            t!("common.action.save").to_string(),
            std::rc::Rc::new(
                |this: &mut Shell, _window: &mut Window, cx: &mut Context<Shell>| {
                    this.settings.online.broadcast = this
                        .accounts
                        .online_broadcast_input
                        .read(cx)
                        .value()
                        .to_string();
                    this.settings.save();
                    this.persist_online_config();
                    this.push_sys_log(t!("settings.online.savedMotd").to_string());
                },
            ),
            cx,
        );
        let motd_sec = div()
            .flex()
            .flex_col()
            .py(px(spacing::N12))
            .border_t_1()
            .border_color(rgba(palette.border_default))
            .child(sec_title(t!("settings.online.motdTitle").to_string()))
            .child(sec_desc(
                t!(
                    "settings.online.motdDesc",
                    example = t!("settings.online.motdExample")
                )
                .to_string(),
            ))
            .child(controls::text_field_sized(
                self,
                &self.accounts.online_broadcast_input,
                size::INPUT_H_LG,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .pt(px(spacing::N8))
                    .child(save_motd),
            );

        let save_nickname = online_btn(
            "save-nickname",
            Some(IconName::Save),
            t!("common.action.save").to_string(),
            std::rc::Rc::new(
                |this: &mut Shell, _window: &mut Window, cx: &mut Context<Shell>| {
                    this.settings.online.nickname = this
                        .accounts
                        .online_nickname_input
                        .read(cx)
                        .value()
                        .to_string();
                    this.settings.save();
                    this.persist_online_config();
                    this.push_sys_log(t!("settings.online.savedNickname").to_string());
                },
            ),
            cx,
        );
        let nickname_sec = div()
            .flex()
            .flex_col()
            .py(px(spacing::N12))
            .border_t_1()
            .border_color(rgba(palette.border_default))
            .child(sec_title(t!("settings.online.nicknameTitle").to_string()))
            .child(sec_desc(t!("settings.online.nicknameDesc").to_string()))
            .child(controls::text_field_sized(
                self,
                &self.accounts.online_nickname_input,
                size::INPUT_H_LG,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .pt(px(spacing::N8))
                    .child(save_nickname),
            );

        self.settings_card(
            t!("settings.online.title").to_string(),
            t!("settings.online.subtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .child(coord_sec)
                .child(relay_sec)
                .child(motd_sec)
                .child(nickname_sec)
                .into_any_element(),
        )
    }
}
