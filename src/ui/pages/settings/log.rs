//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::components::card::{SectionCard, section_card};
use crate::ui::components::controls;
use crate::ui::components::empty::{EmptyState, empty_state};
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn settings_log_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let small_btn = |id: &'static str,
                         icon: IconName,
                         label: String,
                         action: controls::ActionHandler|
         -> AnyElement {
            action_button(
                self,
                SharedString::from(format!("slog-{id}")),
                Some(icon),
                label,
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .activate(cx, move |this, _, cx| {
                action(this, cx);
                cx.notify();
            })
            .into_any_element()
        };
        let log_dir = elytra_domain::util::config_dir();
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
        let empty_message = t!("settings.log.empty").to_string();
        let text = self.log_text.clone().unwrap_or_else(|| {
            if self.sys_log.is_empty() {
                empty_message.clone()
            } else {
                self.sys_log.join("\n")
            }
        });
        let actions = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .flex_none()
            .child(open_dir)
            .child(refresh)
            .into_any_element();
        let log_view = if text.trim().is_empty() || text == empty_message {
            empty_state(self, EmptyState::panel(empty_message, size::LOG_VIEW_MIN_H))
        } else {
            div()
                .id("slog-pre")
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
                .child(text)
                .into_any_element()
        };
        section_card(
            self,
            SectionCard::new(div().flex().flex_col().child(log_view).into_any_element())
                .title(t!("settings.log.title").to_string())
                .subtitle(t!("settings.log.subtitle").to_string())
                .actions(actions)
                .compact(),
        )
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
