use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::Input;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{AuthMode, Shell};
use crate::theme::*;

impl Shell {
    pub(crate) fn account_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let offline = self.auth_mode == AuthMode::Offline;
        let premium = self.auth_mode == AuthMode::Premium;
        let current = self.offline.last().cloned().unwrap_or_default();

        let tabs = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(4.))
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
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div().flex().justify_center().child(
                        div()
                            .relative()
                            .w(px(size::INPUT_ROW_W))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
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
                                            .h(px(2.))
                                            .bg(rgb(self.palette.border_default)),
                                    )
                                    .child({
                                        let focused = self.offline_focused;
                                        let key = self.offline_focus_key;
                                        div()
                                            .absolute()
                                            .bottom_0()
                                            .left_0()
                                            .right_0()
                                            .h(px(2.))
                                            .bg(rgb(self.palette.brand))
                                            .with_animation(
                                                SharedString::from(format!("focus-{key}")),
                                                Animation::new(motion::NORMAL),
                                                move |el, delta| {
                                                    let opacity = if key == 0 {
                                                        0.0
                                                    } else if focused {
                                                        delta
                                                    } else {
                                                        1.0 - delta
                                                    };
                                                    el.opacity(opacity)
                                                },
                                            )
                                    })
                                    .child(
                                        Input::new(&self.offline_input)
                                            .appearance(false)
                                            .text_align(TextAlign::Center),
                                    ),
                            )
                            .child(
                                div()
                                    .id("offline-history")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(size::ICON_BOX_MD))
                                    .rounded(px(6.))
                                    .cursor_pointer()
                                    .text_color(if self.offline_open {
                                        rgb(self.palette.brand)
                                    } else {
                                        rgb(self.palette.text_tertiary)
                                    })
                                    .hover(|style| style.text_color(rgb(self.palette.brand)))
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation()
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.offline_open = !this.offline_open;
                                        this.chevron_key += 1;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .size(px(size::ICON_BOX))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child({
                                                let chevron =
                                                    Icon::new(IconName::ChevronDown).size(px(14.));
                                                let key = self.chevron_key;
                                                if key == 0 {
                                                    chevron.into_any_element()
                                                } else {
                                                    let open = self.offline_open;
                                                    chevron
                                                        .with_animation(
                                                            SharedString::from(format!(
                                                                "chevron-{key}"
                                                            )),
                                                            Animation::new(Duration::from_millis(
                                                                150,
                                                            )),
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
                    ),
                )
                .child(if self.offline_open {
                    self.offline_history(&*cx)
                } else {
                    div().into_any_element()
                })
                .into_any_element()
        } else if premium {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.))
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
                .gap(px(6.))
                .child(self.act_button(
                    "ext-login",
                    IconName::Link,
                    t!("launch.auth.loginExternal").to_string(),
                    cx,
                ))
                .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .flex_1()
            .child(tabs)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .flex_1()
                    .child(if current.is_empty() {
                        div()
                            .size(px(size::AVATAR))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                Icon::new(IconName::UserRound)
                                    .size(px(size::AVATAR))
                                    .text_color(rgb(self.palette.brand)),
                            )
                            .into_any_element()
                    } else {
                        div()
                            .size(px(size::AVATAR))
                            .flex()
                            .items_center()
                            .justify_center()
                            .children(self.avatar.clone().map(|image| {
                                img(ImageSource::Render(image)).size(px(size::AVATAR))
                            }))
                            .into_any_element()
                    })
                    .child(if offline && !current.is_empty() {
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(self.palette.text_primary))
                            .child(current.clone())
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .child(
                        div()
                            .w_full()
                            .min_h(px(48.))
                            .flex()
                            .flex_col()
                            .child(mode_body)
                            .with_animation(
                                SharedString::from(if offline {
                                    "auth-offline"
                                } else {
                                    "auth-premium"
                                }),
                                Animation::new(motion::NORMAL).with_easing(motion::ease),
                                |el, delta| el.opacity(delta),
                            ),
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
        let active = self.auth_mode == mode;
        self.hover_layer(
            SharedString::from(format!("auth-tab-{}", mode as u8)),
            if active {
                self.palette.brand_bg
            } else {
                0x00000000
            },
            self.palette.surface_hover,
            cx,
        )
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .py(px(6.))
        .rounded(px(6.))
        .cursor_pointer()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if active {
            rgb(self.palette.brand)
        } else {
            rgb(self.palette.text_tertiary)
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            this.auth_mode = mode;
            if this.offline_open {
                this.chevron_key += 1;
            }
            this.offline_open = false;
            this.offline_focused = false;
            // 重新挂载离线输入框时复位焦点动画，避免首次渲染播放一次淡出
            this.offline_focus_key = 0;
            cx.notify();
        }))
        .child(Icon::new(icon).size(px(16.)))
        .child(label)
    }

    fn act_button(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(10.))
            .py(px(4.))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(self.palette.border_default))
            .text_size(px(12.))
            .text_color(rgb(self.palette.text_secondary))
            .cursor_pointer()
            .hover(|style| {
                style
                    .border_color(rgb(self.palette.brand))
                    .text_color(rgb(self.palette.brand))
            })
            .on_click(cx.listener(|this, _, _, cx| {
                this.push_sys_log(t!("launch.auth.pendingMigration").to_string());
                cx.notify();
            }))
            .child(Icon::new(icon).size(px(14.)))
            .child(label)
    }

    fn offline_history(&self, cx: &Context<Self>) -> AnyElement {
        let accounts: Vec<String> = self.offline.accounts.iter().rev().cloned().collect();
        let rows: Vec<AnyElement> = if accounts.is_empty() {
            vec![
                div()
                    .px(px(10.))
                    .py(px(7.))
                    .text_size(px(12.))
                    .text_color(rgb(self.palette.text_tertiary))
                    .child(t!("launch.auth.noOfflineNames").to_string())
                    .into_any_element(),
            ]
        } else {
            accounts
                .into_iter()
                .take(6)
                .map(|name| {
                    let target = name.clone();
                    self.hover_layer(
                        SharedString::from(format!("hist-{name}")),
                        0x00000000,
                        self.palette.surface_hover,
                        cx,
                    )
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(6.))
                    .text_size(px(13.))
                    .text_color(rgb(self.palette.text_primary))
                    .cursor_pointer()
                    .child(
                        div()
                            .size(px(size::ICON_BOX))
                            .rounded(px(4.))
                            .bg(rgb(color::AVATAR_PLACEHOLDER)),
                    )
                    .child(div().flex_1().child(name.clone()))
                    .child(
                        div()
                            .id(SharedString::from(format!("hist-del-{name}")))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(size::ICON_BOX))
                            .rounded(px(4.))
                            .text_size(px(14.))
                            .text_color(rgb(self.palette.text_tertiary))
                            .cursor_pointer()
                            .hover(|style| {
                                style
                                    .text_color(rgb(self.palette.danger))
                                    .bg(rgba(self.palette.danger_bg))
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.offline.accounts.retain(|n| n != &target);
                                this.offline.save();
                                cx.notify();
                            }))
                            .child("×"),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.offline.upsert(&name);
                        this.offline.save();
                        this.offline_open = false;
                        this.chevron_key += 1;
                        cx.notify();
                    }))
                    .into_any_element()
                })
                .collect()
        };

        div()
            .absolute()
            .top_full()
            .left(px(40.))
            .right(px(40.))
            .mt(px(4.))
            .p(px(6.))
            .rounded(px(8.))
            .bg(rgb(self.palette.surface_card))
            .border_1()
            .border_color(rgb(self.palette.border_default))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(2.))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(rows)
            .with_animation("offline-pop", Animation::new(motion::FAST), |el, delta| {
                el.opacity(delta)
            })
            .into_any_element()
    }
}
