//! 模态对话框：重命名、删除资源与中继确认。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::controls;
use crate::ui::components::dialog;
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn delete_dialog(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let Some((_, name)) = self.pending_delete.clone() else {
            return div().into_any_element();
        };
        let body = div()
            .text_size(px(font::SM))
            .text_color(rgba(self.palette.text_secondary))
            .child(t!("settings.version.setup.deleteConfirm", name = name).to_string());
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                &self.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("delete", cx);
                }),
            ),
            dialog::confirm_button(
                t!("settings.version.setup.delete").to_string(),
                &self.palette,
                cx.listener(|this, _, _, cx| {
                    if let Some((kind, name)) = this.pending_delete.clone() {
                        this.delete_resource(&kind, &name);
                    }
                    this.close_dialog("delete", cx);
                }),
            ),
        ];
        dialog::overlay(
            "delete",
            self.dialog_closing == Some("delete"),
            dialog::DialogSpec {
                title: t!("settings.version.setup.deleteTitle").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.palette,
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
                    .text_color(rgba(self.palette.text_secondary))
                    .child(t!("settings.online.relayConfirmMsg").to_string()),
            )
            .into_any_element();
        dialog::overlay(
            "relay",
            self.dialog_closing == Some("relay"),
            dialog::DialogSpec {
                title: t!("settings.online.relayConfirmTitle").into(),
                body,
                footer: vec![
                    dialog::cancel_button(
                        t!("common.action.cancel").to_string(),
                        &self.palette,
                        cx.listener(|this, _, _, cx| {
                            this.close_dialog("relay", cx);
                        }),
                    ),
                    div()
                        .id("relay-confirm-ok")
                        .px(px(spacing::N16))
                        .py(px(6.))
                        .rounded(px(radius::SM))
                        .bg(rgba(self.palette.brand))
                        .cursor_pointer()
                        .text_size(px(font::SM))
                        .text_color(rgba(0xFFFFFFFF))
                        .hover(|style| style.bg(rgba(self.palette.brand_dark)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.online.allow_relay = true;
                            this.settings.save();
                            this.persist_online_config();
                            this.close_dialog("relay", cx);
                        }))
                        .child(t!("settings.online.relayConfirmOk").to_string())
                        .into_any_element(),
                ],
            },
            window,
            &self.palette,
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
            .child(controls::text_field(self, &self.rename_state))
            .child(if let Some(err) = self.rename_error.clone() {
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
                &self.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("rename", cx);
                }),
            ),
            dialog::confirm_button(
                t!("settings.version.setup.common.confirm").to_string(),
                &self.palette,
                cx.listener(|this, _, _, cx| {
                    let name = this.rename_state.read(cx).value().trim().to_string();
                    let Some(path) = this.rename_target.clone() else {
                        return;
                    };
                    match this.settings.rename_dir(&path, &name) {
                        Ok(()) => {
                            this.settings.save();
                            this.game_dir_name = name;
                            this.rename_error = None;
                            this.close_dialog("rename", cx);
                        }
                        Err(err) => {
                            this.rename_error = Some(err);
                            cx.notify();
                        }
                    }
                }),
            ),
        ];
        dialog::overlay(
            "rename",
            self.dialog_closing == Some("rename"),
            dialog::DialogSpec {
                title: t!("settings.version.select.rename").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("rename", cx);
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
                            .text_color(rgba(self.palette.text_secondary))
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
                            .text_color(rgba(self.palette.text_secondary))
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
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("settings.loader.version").to_string()),
                    )
                    .child(div().w(px(200.)).child(version_select)),
            );
        if let Some(error) = self.install.loader_error.clone() {
            body = body.child(
                div()
                    .text_size(px(font::XS))
                    .line_height(relative(1.5))
                    .text_color(rgba(self.palette.danger))
                    .child(error),
            );
        }
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                &self.palette,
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
                &self.palette,
                cx.listener(|this, _, _, cx| {
                    this.install_loader_version(cx);
                }),
            ),
        ];
        dialog::overlay(
            "loader",
            self.dialog_closing == Some("loader"),
            dialog::DialogSpec {
                title: t!("settings.loader.title").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("loader", cx);
            }),
        )
    }
}
