use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::Input;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{AuthMode, PopupId, Shell};
use crate::ui::components::activation::on_activate;
use crate::ui::components::tab::tab_with_icon;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn account_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let offline = self.accounts.auth_mode == AuthMode::Offline;
        let premium = self.accounts.auth_mode == AuthMode::Premium;
        let current = self.accounts.offline.last().cloned().unwrap_or_default();

        let tabs = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(spacing::N4))
            .w_full()
            .child(self.auth_tab(
                AuthMode::Premium,
                IconName::ShieldCheck,
                t!("launch.auth.premium").to_string(),
                cx,
            ))
            .child(self.auth_tab(
                AuthMode::Offline,
                IconName::UserRound,
                t!("launch.auth.offline").to_string(),
                cx,
            ))
            .child(self.auth_tab(
                AuthMode::External,
                IconName::Link,
                t!("launch.auth.external").to_string(),
                cx,
            ));

        let mode_body = if offline {
            div()
                .relative()
                .w_full()
                .h(px(size::AUTH_BODY_H))
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .child(
                    div().flex().justify_center().child(
                        div()
                            .relative()
                            .w(px(size::INPUT_ROW_W))
                            .flex_none()
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N8))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .relative()
                                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation()
                                            })
                                            .child(
                                                div()
                                                    .absolute()
                                                    .bottom_0()
                                                    .left_0()
                                                    .right_0()
                                                    .child(self.focus_line(
                                                        self.accounts.offline_focused,
                                                        self.accounts.offline_focus_key,
                                                        self.palette.border_default,
                                                        self.palette.brand,
                                                    )),
                                            )
                                            .child(
                                                Input::new(&self.accounts.offline_input)
                                                    .appearance(false)
                                                    .text_align(TextAlign::Center),
                                            ),
                                    )
                                    .child(
                                        self.hoverable(
                                            "offline-history",
                                            HoverConfig::new()
                                                .fg(
                                                    if self.accounts.offline_open {
                                                        self.palette.brand
                                                    } else {
                                                        self.palette.text_tertiary
                                                    },
                                                    self.palette.brand,
                                                )
                                                .radius(radius::SM),
                                            &*cx,
                                        )
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .size(px(size::ICON_BOX_MD))
                                        .flex_none()
                                        .rounded(px(radius::SM))
                                        .cursor_pointer()
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                            cx.stop_propagation()
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            cx.stop_propagation();
                                            if this.accounts.offline_open {
                                                this.close_offline(cx);
                                            } else if this.open_popup(PopupId::OfflineAccount, cx) {
                                                this.accounts.offline_closing = false;
                                                this.accounts.offline_open = true;
                                                this.chevron_key += 1;
                                                cx.notify();
                                            }
                                        }))
                                        .child(
                                            div()
                                                .size(px(size::ICON_BOX))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child({
                                                    let chevron = Icon::new(IconName::ChevronDown)
                                                        .size(px(size::ICON_SM));
                                                    let key = self.chevron_key;
                                                    if key == 0 {
                                                        chevron.into_any_element()
                                                    } else {
                                                        let open = self.accounts.offline_open;
                                                        chevron
                                                            .with_animation(
                                                                SharedString::from(format!(
                                                                    "chevron-{key}"
                                                                )),
                                                                Animation::new(motion::FAST),
                                                                move |icon, delta| {
                                                                    let angle = if open {
                                                                        std::f32::consts::PI * delta
                                                                    } else {
                                                                        std::f32::consts::PI
                                                                            * (1.0 - delta)
                                                                    };
                                                                    icon.rotate(radians(angle))
                                                                },
                                                            )
                                                            .into_any_element()
                                                    }
                                                }),
                                        ),
                                    ),
                            )
                            .child(
                                if self.accounts.offline_open || self.accounts.offline_closing {
                                    self.offline_history(&*cx)
                                } else {
                                    div().into_any_element()
                                },
                            ),
                    ),
                )
                .into_any_element()
        } else if premium {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(spacing::N6))
                .child(
                    div()
                        .text_size(px(font::MD))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("launch.auth.notLoggedIn").to_string()),
                )
                .child(self.act_button(
                    "ms-login",
                    IconName::ShieldCheck,
                    t!("launch.auth.loginMicrosoft").to_string(),
                    cx,
                ))
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(spacing::N10))
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("launch.auth.externalNotLoggedIn").to_string()),
                )
                .child(self.act_button(
                    "ext-login",
                    IconName::Link,
                    t!("launch.auth.loginExternal").to_string(),
                    cx,
                ))
                .into_any_element()
        };

        let mode_key = match self.accounts.auth_mode {
            AuthMode::Offline => "auth-offline",
            AuthMode::Premium => "auth-premium",
            AuthMode::External => "auth-external",
        };

        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N16))
            .flex_1()
            .child(tabs)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(spacing::N12))
                    .flex_1()
                    .child(if current.is_empty() {
                        div()
                            .id("avatar-open-skins")
                            .size(px(size::AVATAR))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.accounts.auth_mode == AuthMode::Premium {
                                    this.open_skins(cx);
                                } else {
                                    this.push_sys_log(t!("skin.microsoftOnly").to_string());
                                    cx.notify();
                                }
                            }))
                            .child(
                                Icon::new(IconName::UserRound)
                                    .size(px(size::AVATAR))
                                    .text_color(rgba(self.palette.brand)),
                            )
                            .into_any_element()
                    } else {
                        div()
                            .id("avatar-open-skins")
                            .size(px(size::AVATAR))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.accounts.auth_mode == AuthMode::Premium {
                                    this.open_skins(cx);
                                } else {
                                    this.push_sys_log(t!("skin.microsoftOnly").to_string());
                                    cx.notify();
                                }
                            }))
                            .children(self.accounts.avatar.clone().map(|image| {
                                img(ImageSource::Render(image)).size(px(size::AVATAR))
                            }))
                            .into_any_element()
                    })
                    .child(
                        div()
                            .w_full()
                            .h(px(size::AUTH_BODY_H))
                            .flex()
                            .flex_col()
                            .justify_center()
                            .child(self.transition(mode_key, motion::NORMAL, mode_body)),
                    ),
            )
    }

    fn auth_tab(
        &self,
        mode: AuthMode,
        icon: IconName,
        label: String,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.accounts.auth_mode == mode;
        let element = tab_with_icon(
            self,
            SharedString::from(format!("auth-tab-{}", mode as u8)),
            icon,
            label,
            active,
            cx,
        )
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .border_color(rgba(color::TRANSPARENT))
        .text_size(px(font::BASE));
        on_activate(element, cx, move |this, _, cx| {
            this.accounts.auth_mode = mode;
            if this.accounts.offline_open {
                this.close_offline(cx);
            }
            this.accounts.offline_focused = false;
            // 重新挂载离线输入框时复位焦点动画，避免首次渲染播放一次淡出
            this.accounts.offline_focus_key = 0;
            cx.notify();
        })
    }

    fn act_button(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.hoverable(
            id,
            HoverConfig::new()
                .border(self.palette.border_default, self.palette.brand)
                .fg(self.palette.text_secondary, self.palette.brand)
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(spacing::N4))
        .px(px(spacing::N10))
        .py(px(spacing::N4))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(self.palette.border_default))
        .text_size(px(font::SM))
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, cx| {
            this.push_sys_log(t!("launch.auth.pendingMigration").to_string());
            cx.notify();
        }))
        .child(Icon::new(icon).size(px(size::ICON_SM)))
        .child(label)
    }

    fn offline_history(&self, cx: &Context<Self>) -> AnyElement {
        let open = self.accounts.offline_open;
        let accounts: Vec<String> = self.accounts.offline.iter().rev().cloned().collect();
        let rows: Vec<AnyElement> = if accounts.is_empty() {
            vec![
                div()
                    .px(px(spacing::N10))
                    .py(px(spacing::N7))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("launch.auth.noOfflineNames").to_string())
                    .into_any_element(),
            ]
        } else {
            accounts
                .into_iter()
                .take(6)
                .map(|name| {
                    let target = name.clone();
                    let upsert_name = name.clone();
                    self.hoverable(
                        SharedString::from(format!("hist-{name}")),
                        HoverConfig::new()
                            .bg(color::TRANSPARENT, self.palette.surface_hover)
                            .radius(radius::SM),
                        cx,
                    )
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .px(px(spacing::N10))
                    .py(px(spacing::N7))
                    .rounded(px(radius::SM))
                    .text_size(px(font::BASE))
                    .text_color(rgba(self.palette.text_primary))
                    .cursor_pointer()
                    .child(
                        div()
                            .size(px(size::ICON_BOX))
                            .rounded(px(radius::XS))
                            .bg(rgba(self.palette.border_default)),
                    )
                    .child(div().flex_1().child(name.clone()))
                    .child(
                        self.hoverable(
                            SharedString::from(format!("hist-del-{name}")),
                            HoverConfig::new()
                                .bg(color::TRANSPARENT, self.palette.danger_bg)
                                .fg(self.palette.text_tertiary, self.palette.danger)
                                .radius(radius::XS),
                            cx,
                        )
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(size::ICON_BOX))
                        .rounded(px(radius::XS))
                        .text_size(px(font::MD))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            let _ = elytra_domain::auth::offline::remove(&target);
                            this.accounts.offline.retain(|n| n != &target);
                            cx.notify();
                        }))
                        .child("×"),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let _ = elytra_domain::auth::offline::save(&name);
                        this.accounts.offline.retain(|n| n != &upsert_name);
                        this.accounts.offline.push(upsert_name.clone());
                        this.close_offline(cx);
                    }))
                    .into_any_element()
                })
                .collect()
        };

        div()
            .absolute()
            .top_full()
            .left(px(0.))
            .right(px(0.))
            .mt(px(spacing::N4))
            .p(px(spacing::N6))
            .rounded(px(radius::MD))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(rows)
            .with_animation(
                SharedString::from(if open {
                    "offline-pop"
                } else {
                    "offline-pop-out"
                }),
                Animation::new(motion::FAST),
                move |el, delta| {
                    if open {
                        el.opacity(delta)
                    } else {
                        el.opacity(1.0 - delta)
                    }
                },
            )
            .into_any_element()
    }
}
