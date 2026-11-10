//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::controls;
use crate::ui::theme::*;

use crate::ui::motion::HoverConfig;

impl Shell {
    pub(crate) fn settings_log_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let small_btn = |id: &'static str,
                         icon: IconName,
                         label: String,
                         action: controls::ActionHandler|
         -> AnyElement {
            self.hoverable(
                SharedString::from(format!("slog-{id}")),
                HoverConfig::new()
                    .bg(0x00000000, 0x00000000)
                    .border(self.palette.border_default, self.palette.brand)
                    .radius(radius::SM),
                cx,
            )
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(10.))
            .py(px(3.))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .cursor_pointer()
            .text_size(px(12.))
            .text_color(rgba(self.palette.text_secondary))
            .on_click(cx.listener(move |this, _, _, cx| {
                action(this, cx);
                cx.notify();
            }))
            .child(Icon::new(icon).size(px(13.)))
            .child(label)
            .into_any_element()
        };
        let log_dir = self.game_dir.clone();
        let open_dir = small_btn(
            "open-dir",
            IconName::FolderOpen,
            t!("settings.log.openDir").to_string(),
            std::rc::Rc::new(move |this: &mut Shell, _cx: &mut Context<Shell>| {
                let _ = std::process::Command::new("explorer").arg(&log_dir).spawn();
                this.push_sys_log(format!("打开目录 {}", log_dir.display()));
            }),
        );
        let refresh = small_btn(
            "refresh",
            IconName::RefreshCw,
            t!("settings.log.refresh").to_string(),
            std::rc::Rc::new(|_this: &mut Shell, _cx: &mut Context<Shell>| {}),
        );
        let text = if self.sys_log.is_empty() {
            t!("settings.log.empty").to_string()
        } else {
            self.sys_log.join("\n")
        };
        div()
            .flex()
            .flex_col()
            .p(px(20.))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(12.))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(self.palette.text_primary))
                                    .child(t!("settings.log.title").to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgba(self.palette.text_tertiary))
                                    .child(t!("settings.log.subtitle").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .flex_none()
                            .child(open_dir)
                            .child(refresh),
                    ),
            )
            .child(
                div()
                    .id("slog-pre")
                    .mt(px(12.))
                    .p(px(12.))
                    .max_h(px(340.))
                    .min_h(px(120.))
                    .overflow_y_scroll()
                    .bg(rgba(self.palette.surface_card))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .rounded(px(8.))
                    .font_family("Consolas")
                    .text_size(px(12.))
                    .line_height(relative(1.55))
                    .text_color(rgba(self.palette.text_secondary))
                    .child(text),
            )
            .into_any_element()
    }
}
