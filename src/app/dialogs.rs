//! 模态对话框：重命名、删除资源与中继确认。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::dialog;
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
            .gap(px(spacing::MD))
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
                        cx.listener(|this, _, _, cx| {
                            this.close_dialog("relay", cx);
                        }),
                    ),
                    div()
                        .id("relay-confirm-ok")
                        .px(px(spacing::LG))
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
            .gap(px(spacing::MD))
            .child(crate::ui::controls::text_field(self, &self.rename_state))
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
}
