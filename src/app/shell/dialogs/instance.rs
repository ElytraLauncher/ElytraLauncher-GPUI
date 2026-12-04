use super::*;

impl Shell {
    pub(crate) fn instance_delete_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some((kind, names)) = self.instance.batch_delete.clone() else {
            return div().into_any_element();
        };
        let (title, target) = match kind.as_str() {
            "mods" => (
                t!("settings.version.setup.mods.deleteTitle").to_string(),
                if names.len() == 1 {
                    t!(
                        "settings.version.setup.mods.targetOne",
                        name = names.first().cloned().unwrap_or_default()
                    )
                    .to_string()
                } else {
                    t!(
                        "settings.version.setup.mods.targetMany",
                        count = names.len()
                    )
                    .to_string()
                },
            ),
            "saves" => (
                t!("settings.version.setup.saves.deleteTitle").to_string(),
                if names.len() == 1 {
                    t!(
                        "settings.version.setup.saves.targetOne",
                        name = names.first().cloned().unwrap_or_default()
                    )
                    .to_string()
                } else {
                    t!(
                        "settings.version.setup.saves.targetMany",
                        count = names.len()
                    )
                    .to_string()
                },
            ),
            _ => (
                t!("settings.version.setup.resource.deleteTitle").to_string(),
                if names.len() == 1 {
                    t!(
                        "settings.version.setup.resource.targetOne",
                        name = names.first().cloned().unwrap_or_default()
                    )
                    .to_string()
                } else {
                    t!(
                        "settings.version.setup.resource.targetMany",
                        count = names.len()
                    )
                    .to_string()
                },
            ),
        };
        let message = match kind.as_str() {
            "mods" => t!("settings.version.setup.mods.deleteConfirm", target = target),
            "saves" => t!(
                "settings.version.setup.saves.deleteConfirm",
                target = target
            ),
            _ => t!(
                "settings.version.setup.resource.deleteConfirm",
                target = target
            ),
        }
        .to_string();
        let body = div()
            .text_size(px(font::SM))
            .line_height(relative(font::LH_NORMAL))
            .text_color(rgba(self.theme.palette.text_secondary))
            .child(message);
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("instance-delete", cx);
                }),
            ),
            dialog::confirm_button(
                t!("settings.version.setup.common.delete").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("instance-delete", cx);
                    this.confirm_instance_delete(cx);
                }),
            ),
        ];
        dialog::overlay(
            "instance-delete",
            self.window.dialog_closing == Some("instance-delete"),
            dialog::DialogSpec {
                title: title.into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("instance-delete", cx);
            }),
        )
    }

    pub(crate) fn version_rename_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(controls::text_field(
                self,
                &self.instance.version_rename_state,
            ))
            .child(
                if let Some(err) = self.instance.version_rename_error.clone() {
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.theme.palette.danger))
                        .child(err)
                        .into_any_element()
                } else {
                    div().into_any_element()
                },
            );
        let footer = vec![
            dialog::cancel_button(
                t!("launch.version.cancel").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("version-rename", cx);
                }),
            ),
            dialog::confirm_button(
                t!("launch.version.confirm").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    let new_name = this
                        .instance
                        .version_rename_state
                        .read(cx)
                        .value()
                        .trim()
                        .to_string();
                    let Some(old_name) = this.instance.version_rename_target.clone() else {
                        return;
                    };
                    if new_name.is_empty() {
                        this.instance.version_rename_error =
                            Some(t!("launch.version.nameRequired").to_string());
                        cx.notify();
                        return;
                    }
                    if new_name == old_name {
                        this.instance.version_rename_error =
                            Some(t!("launch.version.nameSame").to_string());
                        cx.notify();
                        return;
                    }
                    if !elytra_domain::util::is_simple_name(&new_name) {
                        this.instance.version_rename_error =
                            Some(t!("errors.version.badDirName").to_string());
                        cx.notify();
                        return;
                    }
                    let renamed = {
                        let _guard = watch::suspend_focus();
                        version_dir::rename_version_dir(&old_name, &new_name)
                    };
                    match renamed {
                        Ok(()) => {
                            if let (Ok(old_section), Ok(new_section)) = (
                                version_dir::version_server_section(&old_name),
                                version_dir::version_server_section(&new_name),
                            ) && let Ok(cfg) = elytra_domain::persist::read::<
                                version_dir::VersionServer,
                            >(&old_section)
                                && elytra_domain::persist::save(&new_section, &cfg).is_ok()
                            {
                                let _ = elytra_domain::persist::remove(&old_section);
                            }
                            this.versions = scan_versions(&this.game_dir);
                            this.selected = this
                                .versions
                                .iter()
                                .position(|version| version.id == new_name)
                                .or(if this.versions.is_empty() {
                                    None
                                } else {
                                    Some(0)
                                });
                            this.ensure_launch_tab_for_selection();
                            this.refresh_launch_items();
                            this.instance.version_rename_error = None;
                            this.close_dialog("version-rename", cx);
                            this.push_sys_log(
                                t!("logs.versionRenamed", name = new_name).to_string(),
                            );
                            this.show_toast(
                                t!("logs.versionRenamed", name = new_name).to_string(),
                                cx,
                            );
                            cx.notify();
                        }
                        Err(err) => {
                            this.instance.version_rename_error =
                                Some(format_error_text(&err.to_string()));
                            cx.notify();
                        }
                    }
                }),
            ),
        ];
        dialog::overlay(
            "version-rename",
            self.window.dialog_closing == Some("version-rename"),
            dialog::DialogSpec {
                title: t!("launch.version.renameTitle").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("version-rename", cx);
            }),
        )
    }

    pub(crate) fn version_delete_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(name) = self.instance.version_delete_target.clone() else {
            return div().into_any_element();
        };
        let body = div()
            .text_size(px(font::SM))
            .line_height(relative(font::LH_NORMAL))
            .text_color(rgba(self.theme.palette.text_secondary))
            .child(t!("settings.version.select.deleteConfirm", name = name).to_string());
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("version-delete", cx);
                }),
            ),
            dialog::confirm_button(
                t!("settings.version.setup.delete").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    if this.window.dialog_closing.is_some() {
                        return;
                    }
                    let Some(name) = this.instance.version_delete_target.clone() else {
                        return;
                    };
                    let previous = this
                        .selected
                        .and_then(|index| this.versions.get(index))
                        .map(|version| version.id.clone());
                    this.close_dialog("version-delete", cx);
                    let message = t!("settings.version.select.deleting", name = name).to_string();
                    this.push_sys_log(message.clone());
                    this.show_toast(message, cx);
                    let (tx, rx) = futures::channel::oneshot::channel();
                    std::thread::spawn(move || {
                        let result = {
                            let _guard = watch::suspend_focus();
                            elytra_domain::util::block_on(version_dir::delete_version_dir(&name))
                                .map_err(|error| error.to_string())
                        };
                        let _ = tx.send((name, result));
                    });
                    cx.spawn(async move |this, cx| {
                        let Ok((name, result)) = rx.await else {
                            return;
                        };
                        this.update(cx, |this, cx| {
                            match result {
                                Ok(()) => {
                                    let message =
                                        t!("settings.version.select.deleted", name = name)
                                            .to_string();
                                    this.push_sys_log(message.clone());
                                    this.show_toast(message, cx);
                                    this.versions = scan_versions(&this.game_dir);
                                    this.selected = previous
                                        .and_then(|id| {
                                            this.versions
                                                .iter()
                                                .position(|version| version.id == id)
                                        })
                                        .or((!this.versions.is_empty()).then_some(0));
                                    this.ensure_launch_tab_for_selection();
                                    this.refresh_launch_items();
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
                }),
            ),
        ];
        dialog::overlay(
            "version-delete",
            self.window.dialog_closing == Some("version-delete"),
            dialog::DialogSpec {
                title: t!("settings.version.select.deleteVersion")
                    .to_string()
                    .into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("version-delete", cx);
            }),
        )
    }
}
