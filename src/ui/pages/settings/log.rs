//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::components::controls;
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn settings_log_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let small_btn = |id: &'static str,
                         icon: IconName,
                         label: String,
                         action: controls::ActionHandler|
         -> AnyElement {
            ui_button(
                self,
                SharedString::from(format!("slog-{id}")),
                ButtonTone::Secondary,
                false,
                cx,
            )
            .gap(px(spacing::N4))
            .h(px(size::BUTTON_H_SM))
            .px(px(spacing::N10))
            .activate(cx, move |this, _, cx| {
                action(this, cx);
                cx.notify();
            })
            .child(Icon::new(icon).size(px(size::ICON_SM)))
            .child(label)
            .into_any_element()
        };
        let log_dir = self.game_dir.join("logs");
        let open_dir = small_btn(
            "open-dir",
            IconName::FolderOpen,
            t!("settings.log.openDir").to_string(),
            std::rc::Rc::new(move |this: &mut Shell, _cx: &mut Context<Shell>| {
                let _ = std::process::Command::new("explorer").arg(&log_dir).spawn();
                this.push_sys_log(
                    t!("logs.openDir", path = log_dir.display().to_string()).to_string(),
                );
            }),
        );
        let refresh = small_btn(
            "refresh",
            IconName::RefreshCw,
            t!("settings.log.refresh").to_string(),
            std::rc::Rc::new(|this: &mut Shell, cx: &mut Context<Shell>| {
                this.load_launcher_log();
                cx.notify();
            }),
        );
        let text = self.log_text.clone().unwrap_or_else(|| {
            if self.sys_log.is_empty() {
                t!("settings.log.empty").to_string()
            } else {
                self.sys_log.join("\n")
            }
        });
        div()
            .flex()
            .flex_col()
            .p(px(spacing::N20))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(radius::LG))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap(px(spacing::N12))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N2))
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(font::LG))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(self.palette.text_primary))
                                    .child(t!("settings.log.title").to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(self.palette.text_tertiary))
                                    .child(t!("settings.log.subtitle").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .flex_none()
                            .child(open_dir)
                            .child(refresh),
                    ),
            )
            .child(
                div()
                    .id("slog-pre")
                    .mt(px(spacing::N12))
                    .p(px(spacing::N12))
                    .max_h(px(size::LOG_VIEW_MAX_H))
                    .min_h(px(size::LOG_VIEW_MIN_H))
                    .overflow_y_scroll()
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .bg(rgba(self.palette.surface_card))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .rounded(px(radius::MD))
                    .font_family("Consolas")
                    .text_size(px(font::SM))
                    .line_height(relative(font::LH_CODE))
                    .text_color(rgba(self.palette.text_secondary))
                    .child(text),
            )
            .into_any_element()
    }
}

impl Shell {
    pub(crate) fn load_launcher_log(&mut self) {
        let path = self.game_dir.join("logs").join("elytra-launch.log");
        let text = std::fs::read_to_string(&path).ok().or_else(|| {
            let path = elytra_domain::util::config_dir().join("launcher.log");
            std::fs::read_to_string(path).ok()
        });
        self.log_text = Some(text.unwrap_or_else(|| {
            if self.sys_log.is_empty() {
                t!("settings.log.empty").to_string()
            } else {
                self.sys_log.join("\n")
            }
        }));
    }
}
