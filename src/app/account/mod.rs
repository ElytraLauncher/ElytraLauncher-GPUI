use super::*;

use crate::ui::format::{format_error_full, format_error_text};
use crate::ui::skin::avatar::{head_from_base64, head_from_bytes, offline_head};
use crate::ui::skin::skins::STEVE_SKIN;
use elytra_domain::task::EventSink;
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum AuthMode {
    Premium,
    Offline,
    External,
}

/// 微软登录后台事件：授权 URL、完成结果或启动失败。
enum LoginEvent {
    AuthUrl(String),
    Complete {
        ok: bool,
        account: Option<elytra_domain::auth::model::MsAccount>,
        error: Option<String>,
    },
    Error(String),
}

struct LoginSink(UnboundedSender<LoginEvent>);

impl EventSink for LoginSink {
    fn send(&self, event: &'static str, payload: serde_json::Value) {
        if event != elytra_domain::events::MS_LOGIN_COMPLETE {
            return;
        }
        let ok = payload["ok"].as_bool().unwrap_or(false);
        let account = payload
            .get("account")
            .and_then(|value| serde_json::from_value(value.clone()).ok());
        let error = payload
            .get("error")
            .and_then(|value| value.as_str())
            .map(str::to_string);
        let _ = self
            .0
            .unbounded_send(LoginEvent::Complete { ok, account, error });
    }
}

/// 微软/离线/第三方账号与在线房间状态。
pub(crate) struct AccountState {
    pub(crate) auth_mode: AuthMode,
    /// 全部微软账号（登录时间升序，末尾 = 当前账号）。
    pub(crate) ms_accounts: Vec<elytra_domain::auth::model::MsAccount>,
    /// 当前微软账号（领域层加密存储的末项）。
    pub(crate) ms_account: Option<elytra_domain::auth::model::MsAccount>,
    pub(crate) premium_avatar: Option<Arc<RenderImage>>,
    pub(crate) premium_avatar_for: Option<String>,
    /// 账号菜单中每个微软账号的头部；按 uuid 缓存。
    pub(crate) account_heads: HashMap<String, Arc<RenderImage>>,
    account_head_loading: HashSet<String>,
    pub(crate) external_avatar: Option<Arc<RenderImage>>,
    pub(crate) external_avatar_for: Option<String>,
    /// 第三方角色列表头像；按 `api_url|profile_id` 缓存。
    pub(crate) external_role_heads: HashMap<String, Arc<RenderImage>>,
    external_role_head_loading: HashSet<String>,
    pub(crate) ms_logging_in: bool,
    login_gen: u64,
    login_task: Option<tokio::task::JoinHandle<()>>,
    /// 离线用户名历史；持久化由 `elytra_domain::auth::offline` 负责。
    pub(crate) offline: Vec<String>,
    pub(crate) offline_avatar: Option<Arc<RenderImage>>,
    pub(crate) offline_avatar_name: String,
    /// 历史用户名 → 头像（打开历史列表时按需生成）。
    pub(crate) offline_heads: HashMap<String, Arc<RenderImage>>,
    offline_avatar_gen: u64,
    offline_save_gen: u64,
    /// 第三方账号列表；持久化由 domain secrets 负责，末尾为当前账号。
    pub(crate) external_accounts: Vec<elytra_domain::auth::external::ExternalAccount>,
    pub(crate) offline_input: Entity<InputState>,
    pub(crate) offline_open: bool,
    pub(crate) menus_closing: bool,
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
    pub(crate) relay_confirm_open: bool,
    pub(crate) user_hovered: bool,
    pub(crate) accounts_open: bool,
    pub(crate) edit_open: bool,
    pub(crate) ext_roles_open: bool,
    pub(crate) accounts_busy: bool,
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
        let ms_accounts = elytra_domain::auth::model::read_all();
        let ms_account = ms_accounts.last().cloned();
        let auth_mode = match settings.auth_mode.as_deref() {
            Some("offline") => AuthMode::Offline,
            Some("external") => AuthMode::External,
            _ => AuthMode::Premium,
        };
        let offline_last = offline.last().cloned();
        let offline_avatar_name = offline_last.clone().unwrap_or_default();
        let offline_avatar = offline_head(&offline_avatar_name);
        let offline_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("launch.auth.usernamePlaceholder").to_string())
                .default_value(offline_last.unwrap_or_default())
        });
        Self {
            auth_mode,
            ms_accounts,
            ms_account,
            premium_avatar: None,
            premium_avatar_for: None,
            account_heads: HashMap::new(),
            account_head_loading: HashSet::new(),
            external_avatar: None,
            external_avatar_for: None,
            external_role_heads: HashMap::new(),
            external_role_head_loading: HashSet::new(),
            ms_logging_in: false,
            login_gen: 0,
            login_task: None,
            offline,
            offline_avatar,
            offline_avatar_name,
            offline_heads: HashMap::new(),
            offline_avatar_gen: 0,
            offline_save_gen: 0,
            external_accounts,
            offline_input,
            offline_open: false,
            menus_closing: false,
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
            relay_confirm_open: false,
            user_hovered: false,
            accounts_open: false,
            edit_open: false,
            ext_roles_open: false,
            accounts_busy: false,
        }
    }
}

mod external;
mod menu;
mod ms;
mod offline;
