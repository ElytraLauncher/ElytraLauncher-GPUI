use super::*;

impl Shell {
    pub(crate) fn export_launch_script(&mut self, version_id: &str, cx: &mut Context<Self>) {
        let ext = if cfg!(windows) { "bat" } else { "sh" };
        let file_name = t!(
            "settings.version.setup.export.scriptFileName",
            version = version_id,
            ext = ext
        )
        .to_string();
        let rx = cx.prompt_for_new_path(&self.game_dir, Some(&file_name));
        let version_id = version_id.to_string();
        let game_dir = self.game_dir.clone();
        let external_account = elytra_domain::auth::external::read();
        let offline_name = self
            .accounts
            .offline
            .last()
            .cloned()
            .unwrap_or_else(|| "Steve".to_string());
        download::sync(&game_dir);
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else {
                return;
            };
            let (tx, result_rx) = futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let (auth_mode, username, token, uuid, xuid) = match external_account {
                    Some(account) => (
                        "external".to_string(),
                        account.name,
                        account.access_token,
                        account.uuid,
                        String::new(),
                    ),
                    None => (
                        "offline".to_string(),
                        offline_name,
                        String::new(),
                        String::new(),
                        String::new(),
                    ),
                };
                let result = elytra_domain::util::block_on(async move {
                    let prep = elytra_domain::launcher::process::prepare_launch(
                        &version_id,
                        &auth_mode,
                        &username,
                        &token,
                        &uuid,
                        &xuid,
                    )
                    .await?;
                    let user_properties =
                        elytra_domain::launcher::skin::build_user_properties(&prep.auth);
                    let cmd = elytra_domain::launcher::args::build_launch_command(
                        &prep.java_path,
                        &prep.version_json,
                        &elytra_domain::launcher::args::LaunchRequest {
                            version_dir_name: &version_id,
                            mc_dir: &prep.mc_dir,
                            config: &prep.launcher_config,
                            auth: &prep.auth,
                            java_major_version: prep.java_major,
                            user_properties: &user_properties,
                        },
                    );
                    let script = elytra_domain::launcher::script::render_launch_script(
                        &cmd.args,
                        &prep.mc_dir,
                        &version_id,
                    );
                    std::fs::write(&path, script)
                        .map_err(|error| elytra_domain::error::CoreError::new(error.to_string()))
                })
                .map_err(|error| error.to_string());
                let _ = tx.send(result);
            });
            let result = result_rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.unknown").to_string()));
            this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        let message =
                            t!("settings.version.setup.export.scriptExported").to_string();
                        this.push_sys_log(message.clone());
                        this.show_toast(message, cx);
                    }
                    Err(error) => {
                        let message = format_error_text(&error);
                        this.push_sys_log(message.clone());
                        this.show_toast(message, cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn export_modpack(
        &mut self,
        version_id: &str,
        format: elytra_domain::task::ModpackExportFormat,
        cx: &mut Context<Self>,
    ) {
        let ext = match format {
            elytra_domain::task::ModpackExportFormat::Mrpack => "mrpack",
            elytra_domain::task::ModpackExportFormat::Curseforge => "zip",
        };
        let file_name = format!("{version_id}.{ext}");
        let rx = cx.prompt_for_new_path(&self.game_dir, Some(&file_name));
        let version_id = version_id.to_string();
        let title = t!(
            "settings.version.setup.export.modpackTaskName",
            version = version_id
        )
        .to_string();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                this.start_modpack_export_task(
                    version_id.clone(),
                    path.display().to_string(),
                    format,
                    title.clone(),
                    cx,
                );
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn start_modpack_export_task(
        &mut self,
        version_id: String,
        save_path: String,
        format: elytra_domain::task::ModpackExportFormat,
        title: String,
        cx: &mut Context<Self>,
    ) {
        download::sync(&self.game_dir);
        let ui = DomainTaskUi::new(0, title.clone());
        match elytra_domain::task::export::spawn_modpack_export(
            sink(&ui),
            version_id,
            save_path,
            format,
        ) {
            Ok(task_id) => {
                self.register_domain_task(task_id, title, &ui, None, cx);
                self.monitor_domain_task(ui, cx);
                let message = t!("settings.version.setup.export.modpackSubmitted").to_string();
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
            Err(error) => {
                let message = format_error_text(&error.to_string());
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }
}
