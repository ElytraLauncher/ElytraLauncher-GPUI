use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::controls;
use crate::ui::components::dialog;
use crate::ui::theme::*;

impl Shell {
    /// 标题栏关闭：按旧版策略——托盘可用时询问/隐藏/退出；无托盘时直接退出。
    pub(crate) fn request_close(&mut self, cx: &mut Context<Self>) {
        if self.allow_quit || !self.tray_available {
            self.allow_quit = true;
            cx.quit();
            return;
        }
        match self.settings.launch.close_action.as_str() {
            "tray" => crate::platform::tray::hide_main_window(),
            "exit" => {
                self.allow_quit = true;
                cx.quit();
            }
            _ => {
                self.close_remember = false;
                self.close_confirm_open = true;
                cx.notify();
            }
        }
    }

    /// 系统关闭请求：返回 false 阻止窗口关闭。
    pub(crate) fn should_window_close(&mut self, cx: &mut Context<Self>) -> bool {
        if self.allow_quit || crate::platform::tray::take_quit_requested() {
            self.allow_quit = true;
            return true;
        }
        if !self.tray_available {
            self.allow_quit = true;
            return true;
        }
        match self.settings.launch.close_action.as_str() {
            "tray" => {
                crate::platform::tray::hide_main_window();
                false
            }
            "exit" => {
                self.allow_quit = true;
                true
            }
            _ => {
                self.close_remember = false;
                self.close_confirm_open = true;
                cx.notify();
                false
            }
        }
    }

    pub(crate) fn quit_confirm_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut footer = vec![dialog::cancel_button(
            t!("common.closePrompt.cancel").to_string(),
            &self.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("quit", cx);
            }),
        )];
        if self.tray_available {
            footer.push(dialog::cancel_button(
                t!("common.closePrompt.tray").to_string(),
                &self.palette,
                cx.listener(|this, _, _, cx| {
                    if this.close_remember {
                        this.settings.launch.close_action = "tray".into();
                        this.settings.save();
                    }
                    this.close_confirm_open = false;
                    crate::platform::tray::hide_main_window();
                    cx.notify();
                }),
            ));
        }
        footer.push(dialog::confirm_button(
            t!("common.closePrompt.exit").to_string(),
            &self.palette,
            cx.listener(|this, _, _, cx| {
                if this.close_remember {
                    this.settings.launch.close_action = "exit".into();
                    this.settings.save();
                }
                this.allow_quit = true;
                cx.quit();
            }),
        ));
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(
                div()
                    .text_size(px(font::SM))
                    .line_height(relative(font::LH_NORMAL))
                    .text_color(rgba(self.palette.text_secondary))
                    .child(t!("common.closePrompt.message").to_string()),
            )
            .child(
                controls::check_toggle(
                    self,
                    SharedString::from("close-remember"),
                    self.close_remember,
                    t!("common.closePrompt.dontAsk").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.close_remember = !this.close_remember;
                    cx.notify();
                })),
            )
            .into_any_element();
        dialog::overlay(
            "quit",
            self.dialog_closing == Some("quit"),
            dialog::DialogSpec {
                title: t!("common.closePrompt.title").into(),
                body,
                footer,
            },
            window,
            &self.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("quit", cx);
            }),
        )
    }
}
