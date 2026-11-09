use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;

impl Shell {
    pub(crate) fn system_probe(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(8.))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(self.palette.text_primary))
                            .child(t!("probe.system.title").to_string()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("probe.system.singleInstance").to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(self.sys_path_button(t!("probe.system.pickFile").to_string(), false, cx))
                    .child(self.sys_path_button(
                        t!("probe.system.pickFolder").to_string(),
                        true,
                        cx,
                    ))
                    .child(
                        Button::new("sys-url")
                            .label(t!("probe.system.openUrl").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.open_url("https://github.com/zed-industries/zed");
                                this.push_sys_log(t!("probe.system.openedUrl").to_string());
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("sys-notify")
                            .label(t!("probe.system.notify").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.show_system_notification(SystemNotification {
                                    tag: "elytra-probe".into(),
                                    title: t!("probe.system.notificationTitle").to_string().into(),
                                    body: t!("probe.system.notificationBody").to_string().into(),
                                    actions: Vec::new(),
                                });
                                this.push_sys_log(t!("probe.system.notified").to_string());
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("sys-copy")
                            .label(t!("probe.system.copy").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    "elytra-gpui clipboard ok".to_string(),
                                ));
                                this.push_sys_log(t!("probe.system.copied").to_string());
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("sys-paste")
                            .label(t!("probe.system.readClipboard").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = cx
                                    .read_from_clipboard()
                                    .and_then(|item| item.text())
                                    .unwrap_or_default();
                                this.push_sys_log(
                                    t!("probe.system.clipboard", text = text).to_string(),
                                );
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .text_size(px(11.))
                    .text_color(rgba(self.palette.text_tertiary))
                    .children(
                        self.sys_log
                            .iter()
                            .rev()
                            .take(6)
                            .map(|line| div().child(line.clone())),
                    ),
            )
    }

    pub(crate) fn sys_path_button(
        &self,
        label: String,
        directories: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        Button::new(if directories {
            "pick-folder"
        } else {
            "pick-file"
        })
        .label(label.clone())
        .on_click(cx.listener(move |_this, _, _, cx| {
            let label = label.clone();
            let rx = cx.prompt_for_paths(PathPromptOptions {
                files: !directories,
                directories,
                multiple: false,
                prompt: None,
            });
            cx.spawn(async move |this, cx| match rx.await {
                Ok(Ok(Some(paths))) => {
                    let text = paths
                        .iter()
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let _ = this.update(cx, |this, cx| {
                        this.push_sys_log(
                            t!("probe.system.picked", label = label, path = text).to_string(),
                        );
                        cx.notify();
                    });
                }
                Ok(Ok(None)) => {
                    let _ = this.update(cx, |this, cx| {
                        this.push_sys_log(t!("probe.system.cancelled", label = label).to_string());
                        cx.notify();
                    });
                }
                Ok(Err(error)) => {
                    let _ = this.update(cx, |this, cx| {
                        this.push_sys_log(
                            t!("probe.system.failed", label = label, error = error).to_string(),
                        );
                        cx.notify();
                    });
                }
                Err(_) => {}
            })
            .detach();
        }))
    }

    pub(crate) fn ime_probe(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(8.))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(self.palette.text_primary))
                    .child(t!("probe.ime.title").to_string()),
            )
            .child(Input::new(&self.ime_input))
            .child(Textarea::new(&self.ime_textarea).h(px(110.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .text_size(px(11.))
                    .text_color(rgba(self.palette.text_tertiary))
                    .children(
                        self.ime_log
                            .iter()
                            .rev()
                            .take(6)
                            .map(|line| div().child(line.clone())),
                    ),
            )
    }
}
