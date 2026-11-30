use crate::ui::ds::divider::Divider;
use crate::ui::ds::hover::{self, HoverStyle};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::icon_button::IconButton;
use crate::ui::ds::input::Input;
use crate::ui::ds::popover::Popover as AnimatedPopover;
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::spinner::Spinner;
use crate::ui::ds::surface::{Surface, card_container, hover_row};
use crate::ui::ds::tag::{Tag, TagTone};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{AuthMode, Nav, Shell};
use crate::ui::components::activation::on_activate;
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, button_sized, icon_action,
};
use crate::ui::components::tab::tab_with_icon;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::motion::HoverConfig;
use crate::ui::pages::settings::SettingsTab;
use crate::ui::skin::avatar::offline_head;
use crate::ui::theme::*;

fn account_menu_surface(
    id: &'static str,
    rows: Vec<AnyElement>,
    width: f32,
    max_height: f32,
    cx: &App,
) -> AnyElement {
    card_container(id, cx)
        .border_1()
        .rounded(px(radius::MD))
        .w(px(width))
        .max_h(px(max_height))
        .overflow_y_scrollbar()
        .p(px(spacing::N4))
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(spacing::N2))
        .children(rows)
        .into_any_element()
}

/// 离线名称输入框下划线：底层用分隔线，聚焦时叠加品牌色淡入。
fn focus_underline(focused: bool, key: u64, cx: &App) -> AnyElement {
    let brand = Tone::Brand.color(cx);
    div()
        .relative()
        .h(px(2.))
        .child(Divider::horizontal().h(px(2.0)))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .bg(rgba(brand))
                .with_animation(
                    SharedString::from(format!("auth-focus-{key}")),
                    Animation::new(motion::NORMAL).with_easing(motion::ease),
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
                ),
        )
        .into_any_element()
}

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
                            .line_height(font::LH_TIGHT)
                            .flex_1()
                            .min_w(px(0.0)),
                    )
                    .child(
                        button_sized(
                            self,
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
                            self,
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
                        self,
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
                        this.settings_tab = SettingsTab::External;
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
                        account_menu_surface("ms-accounts-panel", account_rows, 234., 220., cx)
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
                        account_menu_surface("ms-edit-panel", edit_rows, 180., 320., cx)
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
                        account_menu_surface("ext-roles-panel", role_rows, 210., 260., cx)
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
                            .child(self.transition(mode_key, motion::NORMAL, mode_body)),
                    )
                    .child(action_slot),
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
            this.settings.auth_mode = Some(
                match mode {
                    AuthMode::Premium => "premium",
                    AuthMode::Offline => "offline",
                    AuthMode::External => "external",
                }
                .to_string(),
            );
            this.settings.save();
            match mode {
                AuthMode::Premium => this.refresh_premium_avatar(cx),
                AuthMode::External => this.refresh_external_avatar(cx),
                AuthMode::Offline => {}
            }
            if this.accounts.offline_open {
                this.close_offline(cx);
            }
            this.accounts.offline_focused = false;
            // 重新挂载离线输入框时复位焦点动画，避免首次渲染播放一次淡出
            this.accounts.offline_focus_key = 0;
            cx.notify();
        })
    }

    fn offline_history(&self, cx: &Context<Self>) -> AnyElement {
        let open = self.accounts.offline_open;
        let accounts: Vec<String> = self.accounts.offline.iter().rev().cloned().collect();
        let rows: Vec<AnyElement> = if accounts.is_empty() {
            vec![
                Text::new(t!("launch.auth.noOfflineNames").to_string())
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Sm)
                    .px(px(spacing::N10))
                    .py(px(spacing::N7))
                    .into_any_element(),
            ]
        } else {
            accounts
                .into_iter()
                .take(6)
                .map(|name| {
                    let target = name.clone();
                    let upsert_name = name.clone();
                    let head = self.accounts.offline_heads.get(&name).cloned();
                    hover_row(SharedString::from(format!("hist-{name}")), cx)
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .px(px(spacing::N10))
                        .py(px(spacing::N7))
                        .cursor_pointer()
                        .child(if let Some(head) = head {
                            img(ImageSource::Render(head))
                                .size(px(size::ICON_BOX))
                                .rounded(px(radius::XS))
                                .into_any_element()
                        } else {
                            Surface::muted()
                                .size(px(size::ICON_BOX))
                                .border_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(radius::XS))
                                .child(
                                    Icon::new(IconName::UserRound)
                                        .size(px(size::ICON_SM))
                                        .text_color(rgba(Tone::Neutral.color(cx))),
                                )
                                .into_any_element()
                        })
                        .child(
                            Text::new(name.clone())
                                .tone(TextTone::Primary)
                                .size(TextSize::Base)
                                .flex_1(),
                        )
                        .child(
                            icon_action(
                                self,
                                SharedString::from(format!("hist-del-{name}")),
                                IconName::X,
                                IconActionTone::Danger,
                                size::ICON_BOX,
                                cx,
                            )
                            .tip(t!("launch.auth.removeUsername"))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    let _ = elytra_domain::auth::offline::remove(&target);
                                    this.accounts.offline.retain(|n| n != &target);
                                    cx.notify();
                                },
                            )),
                        )
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let _ = elytra_domain::auth::offline::save(&name);
                            this.accounts.offline_input.update(cx, |state, cx| {
                                state.set_value(name.clone(), window, cx);
                            });
                            this.accounts.offline.retain(|n| n != &upsert_name);
                            this.accounts.offline.push(upsert_name.clone());
                            this.accounts.offline_avatar = this
                                .accounts
                                .offline_heads
                                .get(&upsert_name)
                                .cloned()
                                .or_else(|| offline_head(&upsert_name));
                            this.accounts.offline_avatar_name = upsert_name.clone();
                            this.close_offline(cx);
                            cx.notify();
                        }))
                        .into_any_element()
                })
                .collect()
        };

        let shell = cx.entity();
        let chevron = {
            let chevron = Icon::new(IconName::ChevronDown).size(px(size::ICON_SM));
            let key = self.chevron_key;
            if key == 0 {
                chevron.into_any_element()
            } else {
                let open = self.accounts.offline_open;
                chevron
                    .with_animation(
                        SharedString::from(format!("chevron-{key}")),
                        Animation::new(motion::FAST),
                        move |icon, delta| {
                            let angle = if open {
                                std::f32::consts::PI * delta
                            } else {
                                std::f32::consts::PI * (1.0 - delta)
                            };
                            icon.rotate(radians(angle))
                        },
                    )
                    .into_any_element()
            }
        };
        let trigger = self
            .hoverable(
                "offline-history",
                HoverConfig::new()
                    .fg(
                        if self.accounts.offline_open {
                            Tone::Brand.color(cx)
                        } else {
                            Tone::Neutral.color(cx)
                        },
                        Tone::Brand.color(cx),
                    )
                    .radius(radius::SM),
                cx,
            )
            .tip(t!("launch.auth.history"))
            .flex()
            .items_center()
            .justify_center()
            .size(px(size::ICON_BOX_MD))
            .flex_none()
            .rounded(px(radius::SM))
            .cursor_pointer()
            .child(
                div()
                    .size(px(size::ICON_BOX))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(chevron),
            )
            .into_any_element();
        AnimatedPopover::new(SharedString::from("offline-history-pop"), trigger)
            .anchor(Anchor::TopRight)
            .offset(px(spacing::N4))
            .open(open)
            .on_open_change(move |open, _, cx| {
                shell.update(cx, |this, cx| {
                    if open {
                        this.close_all_transient_popups(cx);
                        this.accounts.offline_open = true;
                        this.chevron_key += 1;
                        this.ensure_offline_heads(cx);
                    } else {
                        this.close_offline(cx);
                    }
                    cx.notify();
                });
            })
            .content(move |_, cx| {
                card_container("offline-history-panel", cx)
                    .border_1()
                    .rounded(px(radius::MD))
                    .w(px(size::INPUT_ROW_W))
                    .max_h(px(320.))
                    .overflow_y_scrollbar()
                    .p(px(spacing::N4))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N2))
                            .p(px(spacing::N2))
                            .children(rows),
                    )
                    .into_any_element()
            })
            .into_any_element()
    }
}
