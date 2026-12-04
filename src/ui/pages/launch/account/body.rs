use super::*;

impl Shell {
    pub(crate) fn account_mode_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let offline = self.accounts.auth_mode == AuthMode::Offline;
        let premium = self.accounts.auth_mode == AuthMode::Premium;
        let premium_account = self.accounts.ms_account.clone();
        let external_account = self.accounts.external_accounts.last().cloned();
        if offline {
            div()
                .relative()
                .w_full()
                .h(px(size::AUTH_BODY_H))
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .child(
                    div().flex().justify_center().child(
                        div().relative().w(px(size::INPUT_ROW_W)).flex_none().child(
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
                                            div().absolute().bottom_0().left_0().right_0().child(
                                                focus_underline(
                                                    self.accounts.offline_focused,
                                                    self.accounts.offline_focus_key,
                                                    cx,
                                                ),
                                            ),
                                        )
                                        .child(
                                            Input::new(&self.accounts.offline_input)
                                                .appearance(false)
                                                .text_align(TextAlign::Center),
                                        ),
                                )
                                .child(self.offline_history(cx)),
                        ),
                    ),
                )
                .into_any_element()
        } else if premium {
            if self.accounts.ms_logging_in {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(spacing::N8))
                    .child(Spinner::new())
                    .child(
                        Text::new(t!("launch.auth.completeInBrowser").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .line_height(font::LH_TIGHT),
                    )
                    .child(
                        button_sized(
                            "ms-login-cancel",
                            ButtonTone::Secondary,
                            ButtonSize::Sm,
                            false,
                            cx,
                        )
                        .flex_none()
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_ms_login(cx)))
                        .child(t!("launch.auth.cancel").to_string()),
                    )
                    .into_any_element()
            } else if let Some(account) = &premium_account {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(
                        Text::new(account.name.clone())
                            .tone(TextTone::Primary)
                            .size(TextSize::Md)
                            .weight(FontWeight::SEMIBOLD)
                            .max_w_full()
                            .truncate(),
                    )
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(
                        Text::new(t!("launch.auth.notLoggedIn").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Md)
                            .weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        action_button(
                            "ms-login",
                            Some(IconName::ShieldCheck),
                            t!("launch.auth.loginMicrosoft").to_string(),
                            ButtonTone::Secondary,
                            ButtonSize::Sm,
                            false,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.start_ms_login(cx);
                        })),
                    )
                    .into_any_element()
            }
        } else if let Some(account) = &external_account {
            let server = account
                .server_name
                .clone()
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| account.api_url.clone());
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(spacing::N4))
                .child(
                    Text::new(account.name.clone())
                        .tone(TextTone::Primary)
                        .size(TextSize::Md)
                        .weight(FontWeight::SEMIBOLD)
                        .max_w_full()
                        .truncate(),
                )
                .child(
                    Text::new(server)
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs)
                        .max_w_full()
                        .truncate(),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(spacing::N10))
                .child(
                    Text::new(t!("launch.auth.externalNotLoggedIn").to_string())
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Sm),
                )
                .child(
                    action_button(
                        "ext-login",
                        Some(IconName::Link),
                        t!("launch.auth.loginExternal").to_string(),
                        ButtonTone::Secondary,
                        ButtonSize::Sm,
                        false,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.active = Nav::Settings;
                        this.settings_ui.tab = SettingsTab::External;
                        cx.notify();
                    })),
                )
                .into_any_element()
        }
    }
}
