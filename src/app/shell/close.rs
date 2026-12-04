use std::time::Duration;

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::platform::tray;
use crate::platform::window_state;
use crate::ui::components::controls;
use crate::ui::components::dialog;
use crate::ui::theme::*;

impl Shell {
    /// 标题栏关闭：按旧版策略——托盘可用时询问/隐藏/退出；无托盘时直接退出。
    pub(crate) fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // 标题栏关闭不经过平台 close 回调；隐藏到托盘或退出前必须先落盘几何。
        window_state::save(window.window_bounds());
        if self.window.allow_quit || !self.window.tray_available {
            self.window.allow_quit = true;
            cx.quit();
            return;
        }
        match self.settings.launch.close_action.as_str() {
            "tray" => tray::hide_main_window(window),
            "exit" => {
                self.window.allow_quit = true;
                cx.quit();
            }
            _ => {
                self.window.close_remember = false;
                self.window.close_confirm_open = true;
                cx.notify();
            }
        }
    }

    /// 系统关闭请求：返回 false 阻止窗口关闭。
    pub(crate) fn should_window_close(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.window.allow_quit || tray::take_quit_requested() {
            self.window.allow_quit = true;
            return true;
        }
        if !self.window.tray_available {
            self.window.allow_quit = true;
            return true;
        }
        match self.settings.launch.close_action.as_str() {
            "tray" => {
                tray::hide_main_window(window);
                false
            }
            "exit" => {
                self.window.allow_quit = true;
                true
            }
            _ => {
                self.window.close_remember = false;
                self.window.close_confirm_open = true;
                cx.notify();
                false
            }
        }
    }

    /// 托盘菜单事件来自平台线程，统一轮询回主线程执行，避免跨线程持有 GPUI 窗口。
    pub(crate) fn watch_tray_requests(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                let Ok((show, quit)) = this.update(cx, |_, _| {
                    (tray::take_show_requested(), tray::take_quit_requested())
                }) else {
                    break;
                };
                if show {
                    let _ = this.update(cx, |_, cx| {
                        if let Some(window) = cx.active_window() {
                            let _ = window.update(cx, |_, window, _| window.activate_window());
                        }
                    });
                }
                if quit {
                    let _ = this.update(cx, |this, cx| {
                        if let Some(window) = cx.active_window() {
                            let _ = window.update(cx, |_, window, _| {
                                window_state::save(window.window_bounds());
                            });
                        }
                        this.window.allow_quit = true;
                        cx.quit();
                    });
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn quit_confirm_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut footer = vec![dialog::cancel_button(
            t!("common.closePrompt.cancel").to_string(),
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("quit", cx);
            }),
        )];
        if self.window.tray_available {
            footer.push(dialog::cancel_button(
                t!("common.closePrompt.tray").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, window, cx| {
                    if this.window.close_remember {
                        this.settings.launch.close_action = "tray".into();
                        this.settings.save();
                    }
                    this.window.close_confirm_open = false;
                    tray::hide_main_window(window);
                    cx.notify();
                }),
            ));
        }
        footer.push(dialog::confirm_button(
            t!("common.closePrompt.exit").to_string(),
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                if this.window.close_remember {
                    this.settings.launch.close_action = "exit".into();
                    this.settings.save();
                }
                this.window.allow_quit = true;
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
                    .text_color(rgba(self.theme.palette.text_secondary))
                    .child(t!("common.closePrompt.message").to_string()),
            )
            .child(
                controls::check_toggle(
                    self,
                    SharedString::from("close-remember"),
                    self.window.close_remember,
                    t!("common.closePrompt.dontAsk").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.window.close_remember = !this.window.close_remember;
                    cx.notify();
                })),
            )
            .into_any_element();
        dialog::overlay(
            "quit",
            self.window.dialog_closing == Some("quit"),
            dialog::DialogSpec {
                title: t!("common.closePrompt.title").into(),
                body,
                footer,
            },
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("quit", cx);
            }),
        )
    }
}
