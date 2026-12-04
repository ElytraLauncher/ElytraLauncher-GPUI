use super::*;

impl Shell {
    pub(crate) fn close_launch_alert(&mut self, cx: &mut Context<Self>) {
        if self.launch.alert.take().is_some() {
            cx.notify();
        }
    }

    pub(crate) fn show_login_alert(&mut self, error: String, cx: &mut Context<Self>) {
        let summary = format_error_text(&error);
        let detail = CoreError::from_legacy(&error)
            .detail()
            .unwrap_or_default()
            .to_string();
        self.launch.alert = Some(LaunchAlert {
            title: t!("launch.alert.loginFailed").to_string(),
            summary,
            detail,
            copy: error,
            actions: vec![alert_action(
                t!("launch.alert.relogin").to_string(),
                true,
                LaunchAlertAction::StartMsLogin,
            )],
        });
        cx.notify();
    }

    pub(crate) fn run_launch_alert_action(
        &mut self,
        action: LaunchAlertAction,
        cx: &mut Context<Self>,
    ) {
        match action {
            LaunchAlertAction::OpenPath(path) => {
                cx.open_with_system(&path);
            }
            LaunchAlertAction::OpenVersionFolder(version) => {
                let path = self.game_dir.join("versions").join(version);
                let _ = std::fs::create_dir_all(&path);
                cx.open_with_system(&path);
            }
            LaunchAlertAction::OpenJavaSettings => {
                self.active = Nav::Settings;
                self.settings_ui.tab = SettingsTab::Launch;
            }
            LaunchAlertAction::OpenLoginSettings => {
                self.active = Nav::Settings;
                self.settings_ui.tab = SettingsTab::External;
            }
            LaunchAlertAction::RepairVersion(version) => {
                self.repair_version(&version, cx);
            }
            LaunchAlertAction::DownloadJava(major) => {
                self.start_jdk_install(major, cx);
            }
            LaunchAlertAction::UseJdk(path) => {
                if let Some(info) = self.jdk.list.iter().find(|jdk| jdk.path == path).cloned() {
                    let version = info.version.clone();
                    self.select_jdk(info);
                    self.show_toast(
                        t!("launch.alert.javaSelected", version = version).to_string(),
                        cx,
                    );
                    self.start_game(cx);
                }
            }
            LaunchAlertAction::StartMsLogin => {
                self.start_ms_login(cx);
            }
            LaunchAlertAction::OpenTaskCenter => {
                self.active = Nav::Tasks;
                self.instance.detail = false;
            }
        }
        cx.notify();
    }

    pub(crate) fn launch_failure_alert(&self, version: &str, error: CoreError) -> LaunchAlert {
        let raw = error.to_string();
        let summary = format_error_text(&raw);
        let detail = error.detail().unwrap_or_default().to_string();
        let key = error.key().unwrap_or_default().to_string();
        let version = version.to_string();
        let mut actions: Vec<LaunchAlertActionSpec> = Vec::new();
        let title;

        if key.starts_with("errors.auth") || key.starts_with("errors.login") {
            title = t!("launch.alert.loginFailed").to_string();
            match self.accounts.auth_mode {
                AuthMode::Premium => actions.push(alert_action(
                    t!("launch.alert.relogin").to_string(),
                    true,
                    LaunchAlertAction::StartMsLogin,
                )),
                AuthMode::External => actions.push(alert_action(
                    t!("launch.alert.openLoginSettings").to_string(),
                    true,
                    LaunchAlertAction::OpenLoginSettings,
                )),
                AuthMode::Offline => {}
            }
        } else if key == "errors.launch.filesIncomplete" || key == "errors.launch.missing_files" {
            title = t!("launch.alert.filesIncomplete").to_string();
            if !version.is_empty() {
                actions.push(alert_action(
                    t!("launch.alert.repairFiles").to_string(),
                    true,
                    LaunchAlertAction::RepairVersion(version.clone()),
                ));
                actions.push(alert_action(
                    t!("launch.alert.openVersionFolder").to_string(),
                    false,
                    LaunchAlertAction::OpenVersionFolder(version.clone()),
                ));
            }
        } else if key == "errors.launch.mod_mixin" {
            title = t!("launch.alert.modIncompatible").to_string();
            if !version.is_empty() {
                actions.push(alert_action(
                    t!("launch.alert.openVersionFolder").to_string(),
                    true,
                    LaunchAlertAction::OpenVersionFolder(version.clone()),
                ));
            }
        } else if key.starts_with("errors.launch.jdk")
            || key.starts_with("errors.jdk")
            || key == "errors.launch.env"
        {
            title = t!("launch.alert.launchFailed").to_string();
            let exact = key == "errors.jdk.legacy_java";
            let required = error
                .params()
                .iter()
                .find(|(name, _)| name == "required" || name == "need")
                .and_then(|(_, value)| value.parse::<u32>().ok())
                .unwrap_or(if exact { 8 } else { 0 });
            let installed = self.find_installed_jdk(required, exact);
            if let Some(jdk) = installed {
                actions.push(alert_action(
                    t!("launch.alert.useJava", version = jdk.version.clone()).to_string(),
                    true,
                    LaunchAlertAction::UseJdk(jdk.path),
                ));
            } else if required > 0 {
                actions.push(alert_action(
                    t!("launch.alert.downloadJava", major = required.to_string()).to_string(),
                    true,
                    LaunchAlertAction::DownloadJava(required),
                ));
            }
            actions.push(alert_action(
                t!("launch.alert.openJavaSettings").to_string(),
                actions.is_empty(),
                LaunchAlertAction::OpenJavaSettings,
            ));
        } else {
            title = t!("launch.alert.launchFailed").to_string();
            if !version.is_empty() {
                actions.push(alert_action(
                    t!("launch.alert.openVersionFolder").to_string(),
                    true,
                    LaunchAlertAction::OpenVersionFolder(version.clone()),
                ));
            }
        }

        LaunchAlert {
            title,
            summary,
            detail,
            copy: raw,
            actions,
        }
    }

    pub(crate) fn crash_alert(
        &self,
        version: &str,
        code: Option<i32>,
        report: Option<String>,
        cause: Option<String>,
    ) -> LaunchAlert {
        let cause_text = cause.unwrap_or_default();
        let cause_error = CoreError::from_legacy(&cause_text);
        let cause_key = cause_error.key().unwrap_or_default().to_string();
        let cause_summary = if cause_text.is_empty() {
            t!("launch.error.causeUnknown").to_string()
        } else {
            format_error_text(&cause_text)
        };
        let code_text = code.map_or_else(|| "?".to_string(), |code| code.to_string());
        let summary = match failing_mixin_mod(&cause_text) {
            Some(module) => t!(
                "launch.error.crashedWithMod",
                code = code_text,
                module = module
            )
            .to_string(),
            None => t!(
                "launch.error.crashed",
                code = code_text,
                cause = cause_summary
            )
            .to_string(),
        };
        let mut detail = vec![
            summary.clone(),
            t!("launch.error.detailVersion", version = version.to_string()).to_string(),
        ];
        if let Some(extra) = cause_error.detail() {
            detail.push(extra.to_string());
        } else if !cause_text.is_empty() {
            detail.push(cause_text.clone());
        }
        detail.push(t!("launch.error.detailLog").to_string());
        if let Some(report) = &report {
            detail.push(t!("launch.error.detailReport", report = report.clone()).to_string());
        }
        let detail = detail.join("\n");
        let title = if cause_key == "errors.launch.mod_mixin" {
            t!("launch.alert.modIncompatible").to_string()
        } else if cause_key == "errors.launch.missing_files" {
            t!("launch.alert.filesIncomplete").to_string()
        } else {
            t!("launch.alert.launchFailed").to_string()
        };
        let mut actions = Vec::new();
        if let Some(report) = report {
            actions.push(alert_action(
                t!("launch.alert.openCrashReport").to_string(),
                true,
                LaunchAlertAction::OpenPath(PathBuf::from(report)),
            ));
            actions.push(alert_action(
                t!("launch.alert.openVersionFolder").to_string(),
                false,
                LaunchAlertAction::OpenVersionFolder(version.to_string()),
            ));
        } else {
            actions.push(alert_action(
                t!("launch.alert.openVersionFolder").to_string(),
                true,
                LaunchAlertAction::OpenVersionFolder(version.to_string()),
            ));
        }
        LaunchAlert {
            title,
            summary,
            detail: detail.clone(),
            copy: detail,
            actions,
        }
    }

    pub(crate) fn exited_no_window_alert(&self, version: &str, code: i32) -> LaunchAlert {
        let message = t!(
            "launch.error.exitedNoWindow",
            code = code.to_string(),
            version = version.to_string()
        )
        .to_string();
        let summary = first_line(&message);
        LaunchAlert {
            title: t!("launch.alert.launchFailed").to_string(),
            summary,
            detail: message.clone(),
            copy: message,
            actions: vec![alert_action(
                t!("launch.alert.openVersionFolder").to_string(),
                true,
                LaunchAlertAction::OpenVersionFolder(version.to_string()),
            )],
        }
    }

    pub(crate) fn timeout_alert(&self, version: &str) -> LaunchAlert {
        let message = t!("launch.error.windowTimeout", version = version.to_string()).to_string();
        let summary = first_line(&message);
        LaunchAlert {
            title: t!("launch.alert.launchFailed").to_string(),
            summary,
            detail: message.clone(),
            copy: message,
            actions: vec![alert_action(
                t!("launch.alert.openVersionFolder").to_string(),
                true,
                LaunchAlertAction::OpenVersionFolder(version.to_string()),
            )],
        }
    }
}

fn alert_action(label: String, primary: bool, action: LaunchAlertAction) -> LaunchAlertActionSpec {
    LaunchAlertActionSpec {
        label,
        primary,
        action,
    }
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().to_string()
}

fn failing_mixin_mod(cause: &str) -> Option<String> {
    let start = cause.find("Mixin apply for mod ")? + "Mixin apply for mod ".len();
    let raw: String = cause[start..]
        .split_whitespace()
        .next()?
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .collect();
    let mut chars = raw.chars();
    let first = chars.next()?.to_uppercase().collect::<String>();
    Some(format!("{first}{}", chars.as_str()))
}
