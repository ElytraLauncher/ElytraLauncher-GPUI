use super::*;

const ACTION_ROW_H: f32 = 30.0;

impl Shell {
    pub(crate) fn account_actions(&self, cx: &mut Context<Self>) -> AnyElement {
        let premium_account = self.accounts.ms_account.clone();
        let external_account = self.accounts.external_accounts.last().cloned();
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
                            .size(px(size::ICON_BOX))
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
                                    .size(px(size::ICON_BOX))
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
            div().h(px(ACTION_ROW_H)).into_any_element()
        } else if self.accounts.auth_mode == AuthMode::Premium {
            div()
                .h(px(ACTION_ROW_H))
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
                .h(px(ACTION_ROW_H))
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
        actions
    }
}
