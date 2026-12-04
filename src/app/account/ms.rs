use super::*;

impl Shell {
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
        if let Err(error) = elytra_domain::auth::model::remove(&uuid) {
            self.show_toast(format_error_text(&error.to_string()), cx);
            cx.notify();
            return;
        }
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
                                    let name =
                                        account.map_or_else(String::default, |item| item.name);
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
                    Ok(encoded) => head_from_base64(&encoded),
                    Err(_) => None,
                };
                if this.accounts.premium_avatar.is_none() {
                    // 装饰性资源：失败回退默认 Steve，并允许下次挂载/切页/登录时重试。
                    this.accounts.premium_avatar = head_from_bytes(STEVE_SKIN);
                    this.accounts.premium_avatar_for = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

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
                        && let Some(head) = head_from_base64(&encoded)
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
}
