use super::*;

impl Shell {
    pub(crate) fn account_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let offline = self.accounts.auth_mode == AuthMode::Offline;
        let premium = self.accounts.auth_mode == AuthMode::Premium;
        let premium_account = self.accounts.ms_account.clone();
        let external_account = self.accounts.external_accounts.last().cloned();
        let current_avatar = match self.accounts.auth_mode {
            AuthMode::Premium => self.accounts.premium_avatar.clone(),
            AuthMode::Offline => self.accounts.offline_avatar.clone(),
            AuthMode::External => self.accounts.external_avatar.clone(),
        };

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
        };

        let mode_key = match self.accounts.auth_mode {
            AuthMode::Offline => "auth-offline",
            AuthMode::Premium => "auth-premium",
            AuthMode::External => "auth-external",
        };
        let body_height = if self.accounts.auth_mode == AuthMode::Premium
            && premium_account.is_some()
            && !self.accounts.ms_logging_in
        {
            24.0
        } else if self.accounts.auth_mode == AuthMode::External && external_account.is_some() {
            40.0
        } else {
            size::AUTH_BODY_H
        };

        let avatar_can_open = match self.accounts.auth_mode {
            AuthMode::Premium => premium_account.is_some(),
            AuthMode::External => external_account.is_some(),
            AuthMode::Offline => false,
        };
        let avatar_tip = match self.accounts.auth_mode {
            AuthMode::Premium if avatar_can_open => Some(t!("launch.auth.wardrobe").to_string()),
            AuthMode::External if avatar_can_open => Some(t!("launch.auth.siteCloset").to_string()),
            _ => None,
        };
        let avatar_content = match current_avatar.clone() {
            Some(image) => img(ImageSource::Render(image))
                .size(px(size::AVATAR))
                .into_any_element(),
            None => Icon::new(IconName::UserRound)
                .size(px(size::AVATAR))
                .text_color(rgba(Tone::Brand.color(cx)))
                .into_any_element(),
        };
        let avatar_base = div()
            .id("avatar-open-skins-base")
            .size(px(size::AVATAR + 6.0))
            .p(px(3.0))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| match this.accounts.auth_mode {
                AuthMode::Premium => {
                    this.refresh_premium_avatar(cx);
                    this.open_skins(cx);
                }
                AuthMode::External => {
                    this.refresh_external_avatar(cx);
                    this.open_external_closet(cx);
                }
                AuthMode::Offline => {
                    this.push_sys_log(t!("skin.microsoftOnly").to_string());
                    cx.notify();
                }
            }))
            .child(avatar_content);
        let avatar = if let Some(tip) = avatar_tip {
            hover::root("avatar-open-skins", HoverStyle::avatar(cx), cx)
                .size(px(size::AVATAR + 6.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .tip(tip)
                .child(avatar_base)
                .into_any_element()
        } else {
            avatar_base.into_any_element()
        };

        let menu_sep = || Divider::horizontal().my(px(spacing::N4));
        let menu_item = |id: &'static str, label: String, cx: &mut Context<Self>| {
            hover_row(id, cx)
                .px(px(spacing::N10))
                .py(px(spacing::N7))
                .cursor_pointer()
                .child(
                    Text::new(label)
                        .tone(TextTone::Primary)
                        .size(TextSize::Base),
                )
        };

        let now = chrono::Utc::now().timestamp().max(0) as u64;
        let mut account_rows: Vec<AnyElement> = Vec::new();
        if self.accounts.ms_accounts.is_empty() {
            account_rows.push(
                Text::new(t!("launch.auth.noAccounts").to_string())
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Sm)
                    .px(px(spacing::N10))
                    .py(px(spacing::N7))
                    .into_any_element(),
            );
        }
        for account in &self.accounts.ms_accounts {
            let current = self
                .accounts
                .ms_account
                .as_ref()
                .is_some_and(|item| item.uuid == account.uuid);
            let warn = account.expires_at.saturating_sub(now) < 300;
            let uuid = account.uuid.clone();
            let switch_id = uuid.clone();
            let delete_id = uuid.clone();
            let head = self.accounts.account_heads.get(&uuid).cloned().or_else(|| {
                (self.accounts.premium_avatar_for.as_deref() == Some(uuid.as_str()))
                    .then(|| self.accounts.premium_avatar.clone())
                    .flatten()
            });
            let row = hover_row(SharedString::from(format!("ms-account-row-{uuid}")), cx)
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .px(px(spacing::N10))
                .py(px(spacing::N7))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.accounts.menus_closing = true;
                    this.switch_ms_account(switch_id.clone(), cx);
                }))
                .child(head.map_or_else(
                    || {
                        Icon::new(IconName::UserRound)
                            .size(px(size::ICON_MD))
                            .text_color(rgba(Tone::Neutral.color(cx)))
                            .into_any_element()
                    },
                    |head| {
                        img(ImageSource::Render(head))
                            .size(px(20.0))
                            .flex_none()
                            .rounded(px(radius::SM))
                            .into_any_element()
                    },
                ))
                .child(
                    Text::new(account.name.clone())
                        .tone(if current {
                            TextTone::Brand
                        } else {
                            TextTone::Primary
                        })
                        .size(TextSize::Base)
                        .weight(if current {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .flex_1()
                        .min_w(px(0.0))
                        .truncate(),
                )
                .children(warn.then(|| Tag::tone("!", TagTone::Danger)))
                .children(current.then(|| {
                    Icon::new(IconName::Check)
                        .size(px(size::ICON_SM))
                        .text_color(rgba(Tone::Brand.color(cx)))
                }))
                .child(
                    icon_action(
                        self,
                        SharedString::from(format!("ms-account-del-{uuid}")),
                        IconName::X,
                        IconActionTone::Danger,
                        20.0,
                        cx,
                    )
                    .tip(t!("launch.auth.removeAccount"))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.accounts.menus_closing = true;
                        this.remove_ms_account_uuid(delete_id.clone(), cx);
                    })),
                );
            account_rows.push(row.into_any_element());
        }
        account_rows.push(menu_sep().into_any_element());
        account_rows.push(
            menu_item("ms-account-new", t!("launch.auth.loginNew").to_string(), cx)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.accounts.accounts_open = false;
                    this.accounts.menus_closing = true;
                    this.start_ms_login(cx);
                }))
                .into_any_element(),
        );

        let edit_rows = vec![
            menu_item(
                "ms-edit-password",
                t!("launch.auth.changePassword").to_string(),
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.accounts.edit_open = false;
                this.accounts.menus_closing = true;
                cx.open_url("https://account.live.com/password/change");
                cx.notify();
            }))
            .into_any_element(),
            menu_item("ms-edit-name", t!("launch.auth.changeName").to_string(), cx)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.accounts.edit_open = false;
                    this.accounts.menus_closing = true;
                    cx.open_url("https://www.minecraft.net/msa");
                    cx.notify();
                }))
                .into_any_element(),
        ];

        let mut role_rows: Vec<AnyElement> = Vec::new();
        if let Some(account) = &external_account {
            if account.profiles.is_empty() {
                role_rows.push(
                    Text::new(t!("launch.auth.noRoles").to_string())
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Sm)
                        .px(px(spacing::N10))
                        .py(px(spacing::N7))
                        .into_any_element(),
                );
            }
            for profile in &account.profiles {
                let current = profile.id == account.uuid;
                let role_head = self
                    .accounts
                    .external_role_heads
                    .get(&format!("{}|{}", account.api_url, profile.id))
                    .cloned()
                    .or_else(|| {
                        (profile.id == account.uuid)
                            .then(|| self.accounts.external_avatar.clone())
                            .flatten()
                    });
                let role_id = profile.id.clone();
                let role_name = profile.name.clone();
                role_rows.push(
                    hover_row(SharedString::from(format!("ext-role-{}", profile.id)), cx)
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .px(px(spacing::N10))
                        .py(px(spacing::N7))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.accounts.menus_closing = true;
                            this.switch_external_role(role_id.clone(), role_name.clone(), cx);
                        }))
                        .child(role_head.map_or_else(
                            || {
                                Icon::new(IconName::UserRound)
                                    .size(px(size::ICON_MD))
                                    .text_color(rgba(Tone::Neutral.color(cx)))
                                    .into_any_element()
                            },
                            |head| {
                                img(ImageSource::Render(head))
                                    .size(px(20.0))
                                    .flex_none()
                                    .rounded(px(radius::XS))
                                    .into_any_element()
                            },
                        ))
                        .child(
                            Text::new(profile.name.clone())
                                .tone(if current {
                                    TextTone::Brand
                                } else {
                                    TextTone::Primary
                                })
                                .size(TextSize::Base)
                                .flex_1()
                                .min_w(px(0.0))
                                .truncate(),
                        )
                        .children(current.then(|| {
                            Icon::new(IconName::Check)
                                .size(px(size::ICON_SM))
                                .text_color(rgba(Tone::Brand.color(cx)))
                        }))
                        .into_any_element(),
                );
            }
        }

        let action_icon = |id: &'static str, icon: IconName| IconButton::new(id, icon).size(30.0);

        let has_actions = !self.accounts.ms_logging_in
            && match self.accounts.auth_mode {
                AuthMode::Premium => premium_account.is_some(),
                AuthMode::External => external_account.is_some(),
                AuthMode::Offline => false,
            };
        let actions_visible = self.accounts.user_hovered
            || self.accounts.accounts_open
            || self.accounts.edit_open
            || self.accounts.ext_roles_open
            || self.accounts.menus_closing;
        let actions: AnyElement = if !has_actions {
            div().into_any_element()
        } else if !actions_visible {
            div().h(px(30.0)).into_any_element()
        } else if self.accounts.auth_mode == AuthMode::Premium {
            div()
                .h(px(30.0))
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .child({
                    let shell = cx.entity();
                    AnimatedPopover::new(
                        SharedString::from("ms-accounts-menu"),
                        action_icon("ms-accounts", IconName::Users)
                            .tooltip(t!("launch.auth.accountList")),
                    )
                    .anchor(Anchor::TopLeft)
                    .offset(px(spacing::N4))
                    .open(self.accounts.accounts_open)
                    .on_open_change(move |open, _, cx| {
                        shell.update(cx, |this, cx| {
                            if open {
                                this.accounts.ms_accounts = elytra_domain::auth::model::read_all();
                                this.accounts.ms_account =
                                    this.accounts.ms_accounts.last().cloned();
                                this.accounts.edit_open = false;
                                this.accounts.ext_roles_open = false;
                                this.accounts.accounts_open = true;
                                this.ensure_account_heads(cx);
                            } else {
                                this.accounts.accounts_open = false;
                                this.accounts.menus_closing = false;
                            }
                            cx.notify();
                        });
                    })
                    .content(move |_, cx| {
                        account_menu_surface(
                            "ms-accounts-panel",
                            account_rows,
                            PanelSize::Md,
                            220.,
                            cx,
                        )
                    })
                })
                .child({
                    let shell = cx.entity();
                    AnimatedPopover::new(
                        SharedString::from("ms-edit-menu"),
                        action_icon("ms-edit", IconName::Pencil)
                            .tooltip(t!("launch.auth.editInfo")),
                    )
                    .anchor(Anchor::TopLeft)
                    .offset(px(spacing::N4))
                    .open(self.accounts.edit_open)
                    .on_open_change(move |open, _, cx| {
                        shell.update(cx, |this, cx| {
                            this.accounts.edit_open = open;
                            if open {
                                this.accounts.accounts_open = false;
                                this.accounts.ext_roles_open = false;
                            } else {
                                this.accounts.menus_closing = false;
                            }
                            cx.notify();
                        });
                    })
                    .content(move |_, cx| {
                        account_menu_surface("ms-edit-panel", edit_rows, PanelSize::Sm, 320., cx)
                    })
                })
                .child(
                    action_icon("ms-logout", IconName::LogOut)
                        .tooltip(t!("launch.auth.removeCurrent"))
                        .on_click(cx.listener(|this, _, _, cx| this.remove_ms_account(cx))),
                )
                .into_any_element()
        } else {
            div()
                .h(px(30.0))
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .child({
                    let shell = cx.entity();
                    AnimatedPopover::new(
                        SharedString::from("ext-roles-menu"),
                        action_icon("ext-roles", IconName::RotateCcw)
                            .tooltip(t!("launch.auth.switchRole"))
                            .opacity(if self.accounts.external_busy {
                                0.5
                            } else {
                                1.0
                            }),
                    )
                    .anchor(Anchor::TopLeft)
                    .offset(px(spacing::N4))
                    .open(self.accounts.ext_roles_open)
                    .on_open_change(move |open, _, cx| {
                        shell.update(cx, |this, cx| {
                            this.accounts.ext_roles_open = open;
                            if open {
                                this.accounts.accounts_open = false;
                                this.accounts.edit_open = false;
                                this.ensure_external_role_heads(cx);
                                this.refresh_external_account(cx);
                            } else {
                                this.accounts.menus_closing = false;
                            }
                            cx.notify();
                        });
                    })
                    .content(move |_, cx| {
                        account_menu_surface("ext-roles-panel", role_rows, PanelSize::Md, 260., cx)
                    })
                })
                .child(
                    action_icon("ext-refresh", IconName::RefreshCw)
                        .tooltip(t!("launch.auth.refreshRole"))
                        .opacity(if self.accounts.external_busy {
                            0.5
                        } else {
                            1.0
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.refresh_external_account(cx);
                        })),
                )
                .into_any_element()
        };

        let action_slot = div()
            .w_full()
            .h(px(if has_actions { 30.0 } else { 0.0 }))
            .flex()
            .justify_center()
            .child(actions);

        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N16))
            .flex_1()
            .child(tabs)
            .child(
                div()
                    .id("launch-user-area")
                    .relative()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(spacing::N12))
                    .flex_1()
                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                        if this.accounts.user_hovered != *hovered {
                            this.accounts.user_hovered = *hovered;
                            cx.notify();
                        }
                    }))
                    .child(avatar)
                    .child(
                        div()
                            .w_full()
                            .h(px(body_height))
                            .flex()
                            .flex_col()
                            .justify_center()
                            .child(transition::fade(mode_key, motion::NORMAL, mode_body)),
                    )
                    .child(action_slot),
            )
    }
}
