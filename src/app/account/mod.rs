use super::*;

/// 微软/离线/第三方账号与在线房间状态。
pub(crate) struct AccountState {
    pub(crate) auth_mode: AuthMode,
    /// 离线用户名历史；持久化由 `elytra_domain::auth::offline` 负责。
    pub(crate) offline: Vec<String>,
    /// 第三方账号列表；持久化由 domain secrets 负责，末尾为当前账号。
    pub(crate) external_accounts: Vec<elytra_domain::auth::external::ExternalAccount>,
    pub(crate) offline_input: Entity<InputState>,
    pub(crate) offline_open: bool,
    pub(crate) offline_closing: bool,
    pub(crate) offline_focused: bool,
    pub(crate) offline_focus_key: u64,
    pub(crate) ext_user_input: Entity<InputState>,
    pub(crate) ext_pass_input: Entity<InputState>,
    pub(crate) external_error: Option<String>,
    pub(crate) external_busy: bool,
    pub(crate) external_form_open: bool,
    pub(crate) preset_label_input: Entity<InputState>,
    pub(crate) preset_value_input: Entity<InputState>,
    pub(crate) online_node_input: Entity<InputState>,
    pub(crate) online_broadcast_input: Entity<InputState>,
    pub(crate) online_nickname_input: Entity<InputState>,
    pub(crate) online_room_input: Entity<InputState>,
    pub(crate) online_expanded: bool,
    pub(crate) online_tab: usize,
    pub(crate) online_closing: bool,
    pub(crate) avatar: Option<Arc<RenderImage>>,
    pub(crate) relay_confirm_open: bool,
}

/// 一次性导入旧版 `gpui-settings.toml [external].accounts` 到 domain 加密账号存储。
pub(crate) fn migrate_external_accounts() {
    if !elytra_domain::auth::external::read_all().is_empty() {
        return;
    }
    let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
    else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(dir.join("gpui-settings.toml")) else {
        return;
    };
    let Ok(value) = text.parse::<toml::Value>() else {
        return;
    };
    let Some(accounts) = value
        .get("external")
        .and_then(|external| external.get("accounts"))
        .and_then(|accounts| accounts.as_array())
    else {
        return;
    };
    for legacy in accounts {
        let Some(api_url) = legacy.get("api_url").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(uuid) = legacy.get("uuid").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(name) = legacy.get("username").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(access_token) = legacy.get("access_token").and_then(|v| v.as_str()) else {
            continue;
        };
        let account = elytra_domain::auth::external::ExternalAccount {
            api_url: api_url.to_string(),
            uuid: uuid.to_string(),
            name: name.to_string(),
            access_token: access_token.to_string(),
            site_username: None,
            server_name: legacy
                .get("server_name")
                .and_then(|v| v.as_str())
                .map(str::to_string),
            client_token: None,
            profiles: Vec::new(),
        };
        let _ = elytra_domain::auth::external::save(&account);
    }
}

/// 一次性导入旧版 exe 旁 `offline-accounts.json`，随后由 domain Settings.toml 接管。
fn migrate_offline_accounts() {
    if !elytra_domain::auth::offline::accounts().is_empty() {
        return;
    }
    let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
    else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(dir.join("offline-accounts.json")) else {
        return;
    };
    let Ok(list) = serde_json::from_str::<Vec<String>>(&text) else {
        return;
    };
    for name in list {
        let _ = elytra_domain::auth::offline::save(&name);
    }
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
        migrate_offline_accounts();
        migrate_external_accounts();
        let offline = elytra_domain::auth::offline::accounts();
        let external_accounts = elytra_domain::auth::external::read_all();
        let offline_last = offline.last().cloned();
        let offline_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("launch.auth.usernamePlaceholder").to_string())
                .default_value(offline_last.unwrap_or_default())
        });
        Self {
            auth_mode: AuthMode::Offline,
            offline,
            external_accounts,
            offline_input,
            offline_open: false,
            offline_closing: false,
            offline_focused: false,
            offline_focus_key: 0,
            ext_user_input,
            ext_pass_input,
            external_error: None,
            external_busy: false,
            external_form_open: false,
            preset_label_input,
            preset_value_input,
            online_node_input,
            online_broadcast_input,
            online_nickname_input,
            online_room_input,
            online_expanded: false,
            online_tab: 0,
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
            let result = elytra_domain::util::block_on(elytra_domain::auth::external::login(
                &server, &username, &password,
            ))
            .map_err(|error| error.to_string());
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
                        let _ = elytra_domain::auth::external::save(&account);
                        this.accounts.external_accounts = elytra_domain::auth::external::read_all();
                        this.accounts.external_form_open = false;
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
