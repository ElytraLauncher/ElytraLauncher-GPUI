use super::*;

/// 微软/离线/第三方账号与在线房间状态。
pub(crate) struct AccountState {
    pub(crate) auth_mode: AuthMode,
    pub(crate) offline: OfflineAccounts,
    pub(crate) offline_input: Entity<InputState>,
    pub(crate) offline_open: bool,
    pub(crate) offline_closing: bool,
    pub(crate) offline_focused: bool,
    pub(crate) offline_focus_key: u64,
    pub(crate) ext_user_input: Entity<InputState>,
    pub(crate) ext_pass_input: Entity<InputState>,
    pub(crate) external_error: Option<String>,
    pub(crate) external_busy: bool,
    pub(crate) preset_label_input: Entity<InputState>,
    pub(crate) preset_value_input: Entity<InputState>,
    pub(crate) online_node_input: Entity<InputState>,
    pub(crate) online_broadcast_input: Entity<InputState>,
    pub(crate) online_nickname_input: Entity<InputState>,
    pub(crate) online_room_input: Entity<InputState>,
    pub(crate) online_expanded: bool,
    pub(crate) online_closing: bool,
    pub(crate) avatar: Option<Arc<RenderImage>>,
    pub(crate) relay_confirm_open: bool,
}

impl AccountState {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Shell>, settings: &Settings) -> Self {
        let ext_user_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.external.accountPlaceholder").to_string())
        });
        let ext_pass_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("settings.external.password").to_string())
        });
        let preset_label_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.external.labelPlaceholder").to_string())
        });
        let preset_value_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.external.urlPlaceholder").to_string())
        });
        let online_node_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("settings.online.nodeInputPlaceholder").to_string())
        });
        let online_broadcast_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.online.broadcast.clone())
                .placeholder(t!("settings.online.motdPlaceholder").to_string())
        });
        let online_nickname_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(settings.online.nickname.clone())
                .placeholder(t!("settings.online.nicknamePlaceholder").to_string())
        });
        let online_room_input = cx
            .new(|cx| InputState::new(window, cx).placeholder("U/XXXX-XXXX-XXXX-XXXX".to_string()));
        let offline = OfflineAccounts::load();
        let offline_last = offline.last().cloned();
        let offline_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("launch.auth.usernamePlaceholder").to_string())
                .default_value(offline_last.unwrap_or_default())
        });
        Self {
            auth_mode: AuthMode::Offline,
            offline,
            offline_input,
            offline_open: false,
            offline_closing: false,
            offline_focused: false,
            offline_focus_key: 0,
            ext_user_input,
            ext_pass_input,
            external_error: None,
            external_busy: false,
            preset_label_input,
            preset_value_input,
            online_node_input,
            online_broadcast_input,
            online_nickname_input,
            online_room_input,
            online_expanded: false,
            online_closing: false,
            avatar: steve_avatar(),
            relay_confirm_open: false,
        }
    }
}

impl Shell {
    /// 第三方皮肤站登录：后台请求后写入账号列表并设为当前。
    pub(crate) fn login_external(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let server = self.settings.external.server.clone();
        let server_name = self
            .settings
            .external
            .presets
            .iter()
            .find(|preset| preset.value == server)
            .map(|preset| preset.label.clone())
            .unwrap_or_else(|| server.clone());
        let username = self
            .accounts
            .ext_user_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let password = self.accounts.ext_pass_input.read(cx).value().to_string();
        if server.trim().is_empty() {
            self.accounts.external_error = Some(t!("errors.external.server").to_string());
            cx.notify();
            return;
        }
        if username.is_empty() || password.is_empty() {
            self.accounts.external_error = Some(t!("errors.external.credentials").to_string());
            cx.notify();
            return;
        }
        self.accounts.external_busy = true;
        self.accounts.external_error = None;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = crate::core::account::auth::authenticate(
                &server,
                &server_name,
                &username,
                &password,
            );
            let _ = tx.send(result);
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.external.request").to_string()));
            this.update_in(cx, |this, window, cx| {
                this.accounts.external_busy = false;
                match result {
                    Ok(account) => {
                        this.settings.external.accounts.push(account);
                        this.settings.external.active =
                            Some(this.settings.external.accounts.len() - 1);
                        this.settings.save();
                        this.accounts
                            .ext_pass_input
                            .update(cx, |state, cx| state.set_value("", window, cx));
                        this.push_sys_log(t!("logs.externalLogin").to_string());
                    }
                    Err(error) => this.accounts.external_error = Some(error),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
