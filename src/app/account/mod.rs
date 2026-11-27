use super::*;

use crate::ui::format::format_error_full;
use elytra_domain::task::EventSink;
use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use std::time::Duration;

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
        let offline_avatar = crate::ui::skin::avatar::offline_head(&offline_avatar_name);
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
            relay_confirm_open: false,
            user_hovered: false,
            accounts_open: false,
            edit_open: false,
            ext_roles_open: false,
            accounts_busy: false,
        }
    }
}

impl Shell {
    /// 移除当前微软账号（与 Tauri 启动页「退出」一致：只移除当前项）。
    pub(crate) fn remove_ms_account(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.accounts.ms_account.clone() else {
            return;
        };
        self.remove_ms_account_uuid(account.uuid, cx);
    }

    pub(crate) fn remove_ms_account_uuid(&mut self, uuid: String, cx: &mut Context<Self>) {
        let name = self
            .accounts
            .ms_accounts
            .iter()
            .find(|account| account.uuid == uuid)
            .map(|account| account.name.clone())
            .unwrap_or_default();
        let _ = elytra_domain::auth::model::remove(&uuid);
        self.accounts.account_heads.remove(&uuid);
        self.accounts.account_head_loading.remove(&uuid);
        self.accounts.ms_accounts = elytra_domain::auth::model::read_all();
        self.accounts.ms_account = self.accounts.ms_accounts.last().cloned();
        self.accounts.accounts_open = false;
        self.refresh_premium_avatar(cx);
        if !name.is_empty() {
            self.show_toast(
                t!("launch.auth.accountRemoved", name = name).to_string(),
                cx,
            );
        }
        cx.notify();
    }

    pub(crate) fn close_account_menus(&mut self, cx: &mut Context<Self>) {
        if self.accounts.accounts_open || self.accounts.edit_open || self.accounts.ext_roles_open {
            self.accounts.accounts_open = false;
            self.accounts.edit_open = false;
            self.accounts.ext_roles_open = false;
            cx.notify();
        }
    }

    pub(crate) fn toggle_accounts_menu(&mut self, cx: &mut Context<Self>) {
        if self.accounts.accounts_open {
            self.accounts.accounts_open = false;
        } else {
            self.accounts.ms_accounts = elytra_domain::auth::model::read_all();
            self.accounts.ms_account = self.accounts.ms_accounts.last().cloned();
            self.accounts.edit_open = false;
            self.accounts.ext_roles_open = false;
            self.accounts.accounts_open = true;
            self.ensure_account_heads(cx);
        }
        cx.notify();
    }

    pub(crate) fn toggle_edit_menu(&mut self, cx: &mut Context<Self>) {
        self.accounts.edit_open = !self.accounts.edit_open;
        if self.accounts.edit_open {
            self.accounts.accounts_open = false;
            self.accounts.ext_roles_open = false;
        }
        cx.notify();
    }

    pub(crate) fn toggle_ext_roles(&mut self, cx: &mut Context<Self>) {
        self.accounts.ext_roles_open = !self.accounts.ext_roles_open;
        if self.accounts.ext_roles_open {
            self.accounts.accounts_open = false;
            self.accounts.edit_open = false;
            self.ensure_external_role_heads(cx);
            self.refresh_external_account(cx);
        }
        cx.notify();
    }

    pub(crate) fn switch_ms_account(&mut self, uuid: String, cx: &mut Context<Self>) {
        if self.accounts.accounts_busy {
            return;
        }
        self.accounts.accounts_busy = true;
        self.accounts.accounts_open = false;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        elytra_domain::util::spawn(async move {
            let result = async {
                let account = elytra_domain::auth::model::read_all()
                    .into_iter()
                    .find(|account| account.uuid == uuid)
                    .ok_or_else(|| {
                        elytra_domain::error::CoreError::keyed(
                            "errors.auth.accountNotFound",
                            t!("errors.auth.accountNotFound").to_string(),
                        )
                    })?;
                let refreshed = elytra_domain::auth::microsoft::refresh_login(&account)
                    .await
                    .map_err(|error| {
                        elytra_domain::error::CoreError::keyed(
                            "errors.login.failed",
                            error.to_string(),
                        )
                    })?;
                elytra_domain::auth::model::save(&refreshed)?;
                Ok::<(), elytra_domain::error::CoreError>(())
            }
            .await
            .map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(String::new()));
            this.update(cx, |this, cx| {
                this.accounts.accounts_busy = false;
                match result {
                    Ok(()) => {
                        this.accounts.ms_accounts = elytra_domain::auth::model::read_all();
                        this.accounts.ms_account = this.accounts.ms_accounts.last().cloned();
                        this.refresh_premium_avatar(cx);
                        if let Some(name) = this
                            .accounts
                            .ms_account
                            .as_ref()
                            .map(|item| item.name.clone())
                        {
                            this.show_toast(
                                t!("launch.auth.loggedIn", name = name).to_string(),
                                cx,
                            );
                        }
                    }
                    Err(error) => this.show_login_alert(error, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn switch_external_role(
        &mut self,
        role_id: String,
        role_name: String,
        cx: &mut Context<Self>,
    ) {
        let Some(account) = self.accounts.external_accounts.last().cloned() else {
            return;
        };
        self.accounts.ext_roles_open = false;
        let toast_name = role_name.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        elytra_domain::util::spawn(async move {
            let result = elytra_domain::auth::external::switch_role(
                &account.api_url,
                &account.uuid,
                &role_id,
                &role_name,
            )
            .await
            .map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(String::new()));
            this.update(cx, |this, cx| {
                match result {
                    Ok(_) => {
                        this.accounts.external_accounts = elytra_domain::auth::external::read_all();
                        this.refresh_external_avatar(cx);
                        this.ensure_external_role_heads(cx);
                        this.show_toast(
                            t!("launch.auth.switchedRole", name = toast_name).to_string(),
                            cx,
                        );
                    }
                    Err(error) => {
                        this.show_toast(
                            t!(
                                "launch.auth.switchRoleFailed",
                                error = format_error_full(&error)
                            )
                            .to_string(),
                            cx,
                        );
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 第三方皮肤站的衣柜地址：`{scheme}://{host}/user/closet`。
    pub(crate) fn external_closet_url(&self) -> Option<String> {
        let api = &self.accounts.external_accounts.last()?.api_url;
        let scheme_end = api.find("://").map(|index| index + 3)?;
        let rest = &api[scheme_end..];
        let host_len = rest.find('/').unwrap_or(rest.len());
        let host = &rest[..host_len];
        if host.is_empty() {
            return None;
        }
        Some(format!("{}://{host}/user/closet", &api[..scheme_end - 3]))
    }

    pub(crate) fn open_external_closet(&mut self, cx: &mut Context<Self>) {
        if let Some(url) = self.external_closet_url() {
            cx.open_url(&url);
        }
        cx.notify();
    }

    /// 拉取当前微软账号的皮肤并渲染头像；账号未变时跳过。
    pub(crate) fn refresh_premium_avatar(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.accounts.ms_account.clone() else {
            self.accounts.premium_avatar = None;
            self.accounts.premium_avatar_for = None;
            cx.notify();
            return;
        };
        if self.accounts.premium_avatar_for.as_deref() == Some(account.uuid.as_str()) {
            return;
        }
        let uuid = account.uuid.clone();
        self.accounts.premium_avatar_for = Some(uuid.clone());
        self.accounts.premium_avatar = None;
        let fetch_uuid = uuid.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        elytra_domain::util::spawn(async move {
            let result = async {
                let (url, _model) =
                    elytra_domain::auth::mojang::skin_profile_with_fallback(&fetch_uuid).await?;
                elytra_domain::auth::account::fetch_b64(&url, "avatar").await
            }
            .await
            .map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(String::new()));
            this.update(cx, |this, cx| {
                if this.accounts.premium_avatar_for.as_deref() != Some(uuid.as_str()) {
                    return;
                }
                this.accounts.premium_avatar = match result {
                    Ok(encoded) => crate::ui::skin::avatar::head_from_base64(&encoded),
                    Err(_) => None,
                };
                if this.accounts.premium_avatar.is_none() {
                    // 装饰性资源：失败回退默认 Steve，并允许下次挂载/切页/登录时重试。
                    this.accounts.premium_avatar = crate::ui::skin::avatar::head_from_bytes(
                        crate::ui::skin::skins::STEVE_SKIN,
                    );
                    this.accounts.premium_avatar_for = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// 账号菜单打开时按需拉取各账号头部；失败保留占位图标，下次打开重试。
    pub(crate) fn ensure_account_heads(&mut self, cx: &mut Context<Self>) {
        let pending: Vec<String> = self
            .accounts
            .ms_accounts
            .iter()
            .map(|account| account.uuid.clone())
            .filter(|uuid| {
                !self.accounts.account_heads.contains_key(uuid)
                    && !self.accounts.account_head_loading.contains(uuid)
            })
            .collect();
        for uuid in pending {
            self.accounts.account_head_loading.insert(uuid.clone());
            let fetch_uuid = uuid.clone();
            let (tx, rx) = futures::channel::oneshot::channel();
            elytra_domain::util::spawn(async move {
                let result = async {
                    let (url, _model) =
                        elytra_domain::auth::mojang::skin_profile_with_fallback(&fetch_uuid)
                            .await?;
                    elytra_domain::auth::account::fetch_b64(&url, "avatar").await
                }
                .await
                .map_err(|error| error.to_string());
                let _ = tx.send(result);
            });
            cx.spawn(async move |this, cx| {
                let result = rx.await.unwrap_or_else(|_| Err(String::new()));
                this.update(cx, |this, cx| {
                    this.accounts.account_head_loading.remove(&uuid);
                    if this
                        .accounts
                        .ms_accounts
                        .iter()
                        .any(|account| account.uuid == uuid)
                        && let Ok(encoded) = result
                        && let Some(head) = crate::ui::skin::avatar::head_from_base64(&encoded)
                    {
                        this.accounts.account_heads.insert(uuid.clone(), head);
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// 拉取当前第三方账号的站点皮肤并渲染头像；失败回退默认 Steve 并允许下次重试。
    pub(crate) fn refresh_external_avatar(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.accounts.external_accounts.last().cloned() else {
            self.accounts.external_avatar = None;
            self.accounts.external_avatar_for = None;
            cx.notify();
            return;
        };
        let key = format!("{}|{}", account.api_url, account.uuid);
        if self.accounts.external_avatar_for.as_deref() == Some(key.as_str()) {
            return;
        }
        self.accounts.external_avatar_for = Some(key.clone());
        self.accounts.external_avatar = None;
        let api_url = account.api_url.clone();
        let uuid = account.uuid.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        elytra_domain::util::spawn(async move {
            let result = async {
                let (url, _model) =
                    elytra_domain::auth::external::external_skin_info(&api_url, &uuid).await?;
                elytra_domain::auth::account::fetch_b64(&url, "avatar").await
            }
            .await
            .map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(String::new()));
            this.update(cx, |this, cx| {
                if this.accounts.external_avatar_for.as_deref() != Some(key.as_str()) {
                    return;
                }
                let fallback =
                    || crate::ui::skin::avatar::head_from_bytes(crate::ui::skin::skins::STEVE_SKIN);
                match result {
                    Ok(encoded) => {
                        this.accounts.external_avatar =
                            crate::ui::skin::avatar::head_from_base64(&encoded).or_else(fallback);
                    }
                    Err(_) => {
                        this.accounts.external_avatar = fallback();
                        this.accounts.external_avatar_for = None;
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// 角色面板打开/刷新后按需拉取各角色头部；失败保留占位，下次打开重试。
    pub(crate) fn ensure_external_role_heads(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.accounts.external_accounts.last().cloned() else {
            return;
        };
        let api_url = account.api_url.clone();
        let pending: Vec<(String, String)> = account
            .profiles
            .iter()
            .filter_map(|profile| {
                let key = format!("{api_url}|{}", profile.id);
                if self.accounts.external_role_heads.contains_key(&key)
                    || self.accounts.external_role_head_loading.contains(&key)
                {
                    return None;
                }
                Some((profile.id.clone(), key))
            })
            .collect();
        for (role_id, key) in pending {
            self.accounts.external_role_head_loading.insert(key.clone());
            let fetch_api = api_url.clone();
            let fetch_id = role_id.clone();
            let check_api = api_url.clone();
            let check_id = role_id.clone();
            let (tx, rx) = futures::channel::oneshot::channel();
            elytra_domain::util::spawn(async move {
                let result = async {
                    let (url, _model) =
                        elytra_domain::auth::external::external_skin_info(&fetch_api, &fetch_id)
                            .await?;
                    elytra_domain::auth::account::fetch_b64(&url, "avatar").await
                }
                .await
                .map_err(|error| error.to_string());
                let _ = tx.send(result);
            });
            cx.spawn(async move |this, cx| {
                let result = rx.await.unwrap_or_else(|_| Err(String::new()));
                this.update(cx, |this, cx| {
                    this.accounts.external_role_head_loading.remove(&key);
                    let still_present =
                        this.accounts
                            .external_accounts
                            .last()
                            .is_some_and(|account| {
                                account.api_url == check_api
                                    && account
                                        .profiles
                                        .iter()
                                        .any(|profile| profile.id == check_id)
                            });
                    if still_present
                        && let Ok(encoded) = result
                        && let Some(head) = crate::ui::skin::avatar::head_from_base64(&encoded)
                    {
                        this.accounts.external_role_heads.insert(key.clone(), head);
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// 离线用户名输入防抖：250ms 后重建头像（Steve/Alex 由用户名哈希决定）。
    pub(crate) fn schedule_offline_avatar(&mut self, cx: &mut Context<Self>) {
        self.accounts.offline_avatar_gen += 1;
        let generation = self.accounts.offline_avatar_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;
            this.update(cx, |this, cx| {
                if this.accounts.offline_avatar_gen != generation {
                    return;
                }
                let name = this
                    .accounts
                    .offline_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                if this.accounts.offline_avatar_name == name {
                    return;
                }
                this.accounts.offline_avatar_name = name.clone();
                let head = crate::ui::skin::avatar::offline_head(&name);
                this.accounts.offline_avatar = head.clone();
                if let Some(head) = head {
                    this.accounts.offline_heads.insert(name, head);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 离线用户名输入 1s 防抖后写入历史（Tauri 同语义）。
    pub(crate) fn schedule_offline_save(&mut self, cx: &mut Context<Self>) {
        self.accounts.offline_save_gen += 1;
        let generation = self.accounts.offline_save_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1000))
                .await;
            this.update(cx, |this, cx| {
                if this.accounts.offline_save_gen != generation {
                    return;
                }
                let name = this
                    .accounts
                    .offline_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                if name.is_empty() {
                    return;
                }
                let _ = elytra_domain::auth::offline::save(&name);
                this.accounts.offline.retain(|item| item != &name);
                this.accounts.offline.push(name.clone());
                if let Some(head) = crate::ui::skin::avatar::offline_head(&name) {
                    this.accounts.offline_heads.insert(name, head);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 打开历史用户名列表前，按需生成 2D 头像缓存。
    pub(crate) fn ensure_offline_heads(&mut self, cx: &mut Context<Self>) {
        let names: Vec<String> = self
            .accounts
            .offline
            .iter()
            .rev()
            .take(6)
            .cloned()
            .collect();
        let mut changed = false;
        for name in names {
            if self.accounts.offline_heads.contains_key(&name) {
                continue;
            }
            if let Some(head) = crate::ui::skin::avatar::offline_head(&name) {
                self.accounts.offline_heads.insert(name, head);
                changed = true;
            }
        }
        if changed {
            cx.notify();
        }
    }

    /// 启动微软 OAuth：绑定本地回调端口，浏览器完成后由领域层落库并回传账号。
    pub(crate) fn start_ms_login(&mut self, cx: &mut Context<Self>) {
        if self.accounts.ms_logging_in {
            return;
        }
        if let Some(task) = self.accounts.login_task.take() {
            task.abort();
        }
        self.accounts.ms_logging_in = true;
        self.accounts.login_gen += 1;
        let generation = self.accounts.login_gen;
        let (tx, rx) = unbounded::<LoginEvent>();
        let task_tx = tx.clone();
        let task = elytra_domain::util::spawn(async move {
            let result: Result<(), String> = async {
                let state = elytra_domain::auth::microsoft::generate_state()
                    .map_err(|error| error.to_string())?;
                let pkce = elytra_domain::auth::microsoft::generate_pkce()
                    .map_err(|error| error.to_string())?;
                let listener = tokio::net::TcpListener::bind((
                    "127.0.0.1",
                    elytra_domain::auth::microsoft::CALLBACK_PORT,
                ))
                .await
                .map_err(|error| {
                    format!(
                        "@i18n:errors.login.callbackFailed\n{}\n{error}",
                        t!("errors.login.callbackFailed")
                    )
                })?;
                let auth_url = elytra_domain::auth::microsoft::build_auth_url(&state, &pkce)
                    .map_err(|error| error.to_string())?;
                let _ = task_tx.unbounded_send(LoginEvent::AuthUrl(auth_url));
                let sink: Arc<dyn EventSink> = Arc::new(LoginSink(task_tx.clone()));
                elytra_domain::auth::account::wait_callback(sink, listener, &state, &pkce).await;
                Ok(())
            }
            .await;
            if let Err(error) = result {
                let _ = task_tx.unbounded_send(LoginEvent::Error(error));
            }
        });
        self.accounts.login_task = Some(task);
        self.spawn_login_events(generation, rx, cx);
        cx.notify();
    }

    /// 取消进行中的微软登录：终止回调任务以释放端口，界面回到可重试态。
    pub(crate) fn cancel_ms_login(&mut self, cx: &mut Context<Self>) {
        if !self.accounts.ms_logging_in {
            return;
        }
        self.accounts.ms_logging_in = false;
        self.accounts.login_gen += 1;
        if let Some(task) = self.accounts.login_task.take() {
            task.abort();
        }
        cx.notify();
    }

    fn spawn_login_events(
        &mut self,
        generation: u64,
        mut rx: UnboundedReceiver<LoginEvent>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            while let Some(event) = rx.next().await {
                let keep = this
                    .update(cx, |this, cx| {
                        if this.accounts.login_gen != generation {
                            return false;
                        }
                        match event {
                            LoginEvent::AuthUrl(url) => cx.open_url(&url),
                            LoginEvent::Error(error) => {
                                this.finish_ms_login_failure(error, cx);
                            }
                            LoginEvent::Complete { ok, account, error } => {
                                if ok && account.is_some() {
                                    this.accounts.ms_logging_in = false;
                                    this.accounts.ms_accounts =
                                        elytra_domain::auth::model::read_all();
                                    this.accounts.ms_account =
                                        this.accounts.ms_accounts.last().cloned();
                                    this.refresh_premium_avatar(cx);
                                    let name = account.map(|item| item.name).unwrap_or_default();
                                    let message =
                                        t!("launch.auth.loggedIn", name = name).to_string();
                                    this.push_sys_log(message.clone());
                                    this.show_toast(message, cx);
                                    cx.notify();
                                } else {
                                    this.finish_ms_login_failure(
                                        error.unwrap_or_else(|| {
                                            t!("launch.alert.loginFailed").to_string()
                                        }),
                                        cx,
                                    );
                                }
                            }
                        }
                        true
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }

    fn finish_ms_login_failure(&mut self, error: String, cx: &mut Context<Self>) {
        self.accounts.ms_logging_in = false;
        self.accounts.login_gen += 1;
        self.show_login_alert(error, cx);
    }

    /// 刷新当前第三方账号的角色与皮肤凭证；启动链路本身也会静默刷新。
    pub(crate) fn refresh_external_account(&mut self, cx: &mut Context<Self>) {
        if self.accounts.external_busy {
            return;
        }
        let Some(account) = self.accounts.external_accounts.last().cloned() else {
            return;
        };
        self.accounts.external_busy = true;
        self.accounts.external_error = None;
        let (tx, rx) = futures::channel::oneshot::channel();
        elytra_domain::util::spawn(async move {
            let result =
                elytra_domain::auth::external::refresh_account(&account.api_url, &account.uuid)
                    .await
                    .map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.external.request").to_string()));
            this.update(cx, |this, cx| {
                this.accounts.external_busy = false;
                match result {
                    Ok(account) => {
                        let _ = elytra_domain::auth::external::save(&account);
                        this.accounts.external_accounts = elytra_domain::auth::external::read_all();
                        this.refresh_external_avatar(cx);
                        this.ensure_external_role_heads(cx);
                        this.push_sys_log(t!("launch.auth.refreshed").to_string());
                        this.show_toast(t!("launch.auth.refreshed").to_string(), cx);
                    }
                    Err(error) => {
                        this.show_toast(
                            t!(
                                "launch.auth.refreshFailed",
                                error = format_error_full(&error)
                            )
                            .to_string(),
                            cx,
                        );
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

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
                        this.refresh_external_avatar(cx);
                        this.ensure_external_role_heads(cx);
                        this.push_sys_log(t!("logs.externalLogin").to_string());
                        this.show_toast(t!("logs.externalLogin").to_string(), cx);
                    }
                    Err(error) => {
                        this.accounts.external_error = Some(format_error_full(&error));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
