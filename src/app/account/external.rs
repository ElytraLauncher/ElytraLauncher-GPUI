use super::*;

impl Shell {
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
                let fallback = || head_from_bytes(STEVE_SKIN);
                match result {
                    Ok(encoded) => {
                        this.accounts.external_avatar =
                            head_from_base64(&encoded).or_else(fallback);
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
                        && let Some(head) = head_from_base64(&encoded)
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
