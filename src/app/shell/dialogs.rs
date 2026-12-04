//! 模态对话框：重命名、删除资源与中继确认。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::model::versions::scan_versions;
use crate::app::settings::DEFAULT_DIR_SENTINEL;
use crate::app::{Nav, Shell};
use crate::ui::components::controls;
use crate::ui::components::dialog;
use crate::ui::format::format_error_text;
use crate::ui::theme::*;
use elytra_domain::game::version::{dir as version_dir, watch};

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
                        this.delete_resource(&kind, &name);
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

    pub(crate) fn relay_confirm_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(
                div()
                    .text_size(px(font::SM))
                    .line_height(relative(1.5))
                    .text_color(rgba(self.theme.palette.text_secondary))
                    .child(t!("settings.online.relayConfirmMsg").to_string()),
            )
            .into_any_element();
        dialog::overlay(
            "relay",
            self.window.dialog_closing == Some("relay"),
            dialog::DialogSpec {
                title: t!("settings.online.relayConfirmTitle").into(),
                body,
                footer: vec![
                    dialog::cancel_button(
                        t!("common.action.cancel").to_string(),
                        &self.theme.palette,
                        cx.listener(|this, _, _, cx| {
                            this.close_dialog("relay", cx);
                        }),
                    ),
                    dialog::confirm_button(
                        t!("settings.online.relayConfirmOk").to_string(),
                        &self.theme.palette,
                        cx.listener(|this, _, _, cx| {
                            this.settings.online.allow_relay = true;
                            this.settings.save();
                            this.persist_online_config();
                            this.close_dialog("relay", cx);
                        }),
                    ),
                ],
            },
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("relay", cx);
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

    pub(crate) fn install_loader_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let kinds = ["Fabric", "Quilt"];
        let kind_label = kinds[self.install.loader_kind.min(1)];
        let kind_select = controls::select_field(
            self,
            "loader-kind",
            kind_label.to_string(),
            vec![
                ("0".into(), "Fabric".to_string()),
                ("1".into(), "Quilt".to_string()),
            ],
            std::rc::Rc::new(|index, this, cx| {
                this.install.loader_kind = index;
                this.refresh_loader_versions(cx);
                cx.notify();
            }),
            cx,
        );
        let versions: Vec<(String, String)> = self
            .install
            .loader_versions
            .iter()
            .enumerate()
            .map(|(index, version)| (index.to_string(), version.clone()))
            .collect();
        let version_label = self
            .install
            .loader_version_index
            .and_then(|index| self.install.loader_versions.get(index).cloned())
            .unwrap_or_else(|| t!("settings.loader.fetching").to_string());
        let version_select = controls::select_field(
            self,
            "loader-version",
            version_label,
            versions,
            std::rc::Rc::new(|index, this, cx| {
                this.install.loader_version_index = Some(index);
                cx.notify();
            }),
            cx,
        );
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .w(px(90.))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.theme.palette.text_secondary))
                            .child(t!("settings.loader.mcVersion").to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.install.loader_mc_input)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .w(px(90.))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.theme.palette.text_secondary))
                            .child(t!("settings.loader.kind").to_string()),
                    )
                    .child(div().w(px(160.)).child(kind_select)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .w(px(90.))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.theme.palette.text_secondary))
                            .child(t!("settings.loader.version").to_string()),
                    )
                    .child(div().w(px(200.)).child(version_select)),
            );
        if let Some(error) = self.install.loader_error.clone() {
            body = body.child(
                div()
                    .text_size(px(font::XS))
                    .line_height(relative(1.5))
                    .text_color(rgba(self.theme.palette.danger))
                    .child(format_error_text(&error)),
            );
        }
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("loader", cx);
                }),
            ),
            dialog::confirm_button(
                if self.install.loader_busy {
                    t!("settings.loader.installingShort").to_string()
                } else {
                    t!("settings.loader.install").to_string()
                },
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.install_loader_version(cx);
                }),
            ),
        ];
        dialog::overlay(
            "loader",
            self.window.dialog_closing == Some("loader"),
            dialog::DialogSpec {
                title: t!("settings.loader.title").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("loader", cx);
            }),
        )
    }
}
