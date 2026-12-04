use super::*;

impl Shell {
    pub(crate) fn account_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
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

        let mode_body = self.account_mode_body(cx);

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
            .p(px(spacing::N3))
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

        let actions = self.account_actions(cx);

        let has_actions = !self.accounts.ms_logging_in
            && match self.accounts.auth_mode {
                AuthMode::Premium => self.accounts.ms_account.is_some(),
                AuthMode::External => !self.accounts.external_accounts.is_empty(),
                AuthMode::Offline => false,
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
