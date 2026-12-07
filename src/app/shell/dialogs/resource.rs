use super::*;

impl Shell {
    pub(crate) fn delete_dialog(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let Some((_, name)) = self.instance.pending_delete.clone() else {
            return div().into_any_element();
        };
        let body = div()
            .text_size(px(font::SM))
            .text_color(rgba(self.theme.palette.text_secondary))
            .child(t!("settings.version.setup.deleteConfirm", name = name).to_string());
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("delete", cx);
                }),
            ),
            dialog::confirm_button(
                t!("settings.version.setup.delete").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    if let Some((kind, name)) = this.instance.pending_delete.clone() {
                        this.delete_resource(&kind, &name, cx);
                    }
                    this.close_dialog("delete", cx);
                }),
            ),
        ];
        dialog::overlay(
            "delete",
            self.window.dialog_closing == Some("delete"),
            dialog::DialogSpec {
                title: t!("settings.version.setup.deleteTitle").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("delete", cx);
            }),
        )
    }

    pub(crate) fn rename_dialog(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(controls::text_field(self, &self.instance.rename_state))
            .child(if let Some(err) = self.instance.rename_error.clone() {
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(0xE5484DFF))
                    .child(err)
                    .into_any_element()
            } else {
                div().into_any_element()
            });
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("rename", cx);
                }),
            ),
            dialog::confirm_button(
                t!("settings.version.setup.common.confirm").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    let name = this
                        .instance
                        .rename_state
                        .read(cx)
                        .value()
                        .trim()
                        .to_string();
                    let Some(path) = this.instance.rename_target.clone() else {
                        return;
                    };
                    // 默认目录预填的是译文；未改名时直接关闭，避免把展示值持久化成名字。
                    if let Some(dir) = this.settings.game_dirs.iter().find(|dir| dir.path == path)
                        && dir.name == DEFAULT_DIR_SENTINEL
                        && name == t!("settings.version.select.defaultDirName")
                    {
                        this.instance.rename_error = None;
                        this.close_dialog("rename", cx);
                        return;
                    }
                    match this.settings.rename_dir(&path, &name) {
                        Ok(()) => {
                            this.settings.save();
                            if this.game_dir.display().to_string() == path {
                                this.instance.game_dir_name = name;
                            }
                            this.instance.rename_error = None;
                            this.close_dialog("rename", cx);
                        }
                        Err(err) => {
                            this.instance.rename_error = Some(err);
                            cx.notify();
                        }
                    }
                }),
            ),
        ];
        dialog::overlay(
            "rename",
            self.window.dialog_closing == Some("rename"),
            dialog::DialogSpec {
                title: t!("settings.version.select.renameTitle").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("rename", cx);
            }),
        )
    }

    pub(crate) fn add_dir_dialog(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(
                div()
                    .text_size(px(font::SM))
                    .text_color(rgba(self.theme.palette.text_secondary))
                    .child(self.instance.add_path.clone()),
            )
            .child(controls::text_field(self, &self.instance.add_state))
            .child(if let Some(err) = self.instance.add_error.clone() {
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(self.theme.palette.danger))
                    .child(err)
                    .into_any_element()
            } else {
                div().into_any_element()
            });
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("add", cx);
                }),
            ),
            dialog::confirm_button(
                t!("settings.version.setup.common.confirm").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    let name = this.instance.add_state.read(cx).value().trim().to_string();
                    let path = this.instance.add_path.clone();
                    match this.settings.add_dir(&name, &path) {
                        Ok(()) => {
                            this.settings.save();
                            this.instance.add_error = None;
                            this.instance.dir_error = None;
                            this.close_dialog("add", cx);
                            this.set_game_dir(std::path::PathBuf::from(path));
                            this.active = Nav::InstanceManage;
                            this.instance.detail = false;
                            cx.notify();
                        }
                        Err(err) => {
                            this.instance.add_error = Some(err);
                            cx.notify();
                        }
                    }
                }),
            ),
        ];
        dialog::overlay(
            "add",
            self.window.dialog_closing == Some("add"),
            dialog::DialogSpec {
                title: t!("settings.version.select.addTitle").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("add", cx);
            }),
        )
    }
}
