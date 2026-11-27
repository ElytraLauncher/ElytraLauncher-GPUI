//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, icon_action,
};
use crate::ui::components::card::{SectionLevel, section_heading};
use crate::ui::components::empty::empty_hint;
use crate::ui::components::link::text_link;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::theme::*;

use crate::ui::components::controls;

impl Shell {
    pub(crate) fn settings_online_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let online_btn = |id: &'static str,
                          icon: Option<IconName>,
                          label: String,
                          action: controls::WindowActionHandler,
                          cx: &mut Context<Shell>|
         -> AnyElement {
            action_button(
                self,
                SharedString::from(format!("online-{id}")),
                icon,
                label,
                ButtonTone::Secondary,
                ButtonSize::Md,
                false,
                cx,
            )
            .activate(cx, move |this, window, cx| {
                action(this, window, cx);
                cx.notify();
            })
            .into_any_element()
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
                        icon_action(
                            self,
                            SharedString::from(format!("online-node-del-{index}")),
                            IconName::X,
                            IconActionTone::Danger,
                            size::ICON_BOX_LG,
                            cx,
                        )
                        .tip(t!("common.action.delete"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.settings.online.nodes.remove(index);
                            this.online_checks.clear();
                            this.settings.save();
                            this.persist_online_config();
                            cx.notify();
                        })),
                    )
                    .into_any_element()
            })
            .collect();
        let empty = if nodes.is_empty() {
            div()
                .mt(px(spacing::N8))
                .child(empty_hint(self, t!("settings.online.noNodes").to_string()))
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
                        this.show_toast(t!("settings.online.nodeExists").to_string(), cx);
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
                |this: &mut Shell, _window: &mut Window, cx: &mut Context<Shell>| {
                    this.settings.save();
                    this.persist_online_config();
                    this.push_sys_log(t!("settings.online.savedConfig").to_string());
                    this.show_toast(t!("settings.online.savedConfig").to_string(), cx);
                },
            ),
            cx,
        );
        let coord_link = div().mb(px(spacing::N8)).child(text_link(
            self,
            "online-coord-guide",
            t!("settings.online.coordGuide").to_string(),
            "https://easytier.cn",
            true,
            cx,
        ));
        let coord_sec = div()
            .flex()
            .flex_col()
            .py(px(spacing::N12))
            .child(section_heading(
                self,
                t!("settings.online.coordTitle").to_string(),
                Some(
                    t!(
                        "settings.online.coordDesc",
                        example = t!("settings.online.coordExample")
                    )
                    .to_string(),
                ),
                SectionLevel::Section,
                None,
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
            .child(section_heading(
                self,
                t!("settings.online.relayTitle").to_string(),
                Some(t!("settings.online.relayDesc").to_string()),
                SectionLevel::Section,
                None,
            ))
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
                    this.show_toast(t!("settings.online.savedMotd").to_string(), cx);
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
            .child(section_heading(
                self,
                t!("settings.online.motdTitle").to_string(),
                Some(
                    t!(
                        "settings.online.motdDesc",
                        example = t!("settings.online.motdExample")
                    )
                    .to_string(),
                ),
                SectionLevel::Section,
                None,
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
                    this.show_toast(t!("settings.online.savedNickname").to_string(), cx);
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
            .child(section_heading(
                self,
                t!("settings.online.nicknameTitle").to_string(),
                Some(t!("settings.online.nicknameDesc").to_string()),
                SectionLevel::Section,
                None,
            ))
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
