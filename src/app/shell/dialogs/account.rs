use super::*;

impl Shell {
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
}
