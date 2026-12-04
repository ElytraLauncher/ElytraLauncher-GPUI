//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::input::Input;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::settings::{AutoTaskAction, BackupScope};
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::card::{SectionCard, SectionLevel, section_card, section_heading};
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::ds::choice::{MarkerStyle, marker};
use crate::ui::ds::divider::Divider;
use crate::ui::ds::icon_button::IconButton;
use crate::ui::ds::menu::{Menu, MenuItem};
use crate::ui::ds::state::empty_hint;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::tag::{Tag, TagTone};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

mod phase;

impl Shell {
    pub(crate) fn settings_auto_tasks_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let phase_meta = [
            (
                "settings.autoTasks.phases.preLaunch.label",
                "settings.autoTasks.phases.preLaunch.desc",
            ),
            (
                "settings.autoTasks.phases.onCrash.label",
                "settings.autoTasks.phases.onCrash.desc",
            ),
            (
                "settings.autoTasks.phases.postExit.label",
                "settings.autoTasks.phases.postExit.desc",
            ),
        ];
        let radio = |id: String,
                     checked: bool,
                     label: String,
                     checked_out: bool,
                     cx: &mut Context<Self>|
         -> AnyElement {
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings.auto_tasks.pre_on_failure =
                        if checked_out { "abort" } else { "continue" }.into();
                    this.settings.save();
                    cx.notify();
                }))
                .child(marker(checked, size::ICON_XS, MarkerStyle::Radio, cx))
                .child(
                    Text::new(label)
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm),
                )
                .into_any_element()
        };
        let phase_sections = self.auto_tasks_phase_sections(&phase_meta, cx);
        let pre_failure = self.settings.auto_tasks.pre_on_failure.clone();
        let abort_checked = pre_failure != "continue";
        let save_button = action_button(
            "auto-save",
            None,
            t!("settings.autoTasks.save").to_string(),
            ButtonTone::Primary,
            ButtonSize::Md,
            false,
            cx,
        )
        .activate(cx, |this, _, cx| {
            this.save_auto_tasks(cx);
        })
        .into_any_element();
        let body = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N16))
                    .children(phase_sections),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .pt(px(spacing::N12))
                    .child(Divider::horizontal())
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(spacing::N12))
                            .child(
                                Text::new(t!("settings.autoTasks.failureLabel"))
                                    .tone(TextTone::Secondary)
                                    .size(TextSize::Sm),
                            )
                            .child(radio(
                                "auto-abort".into(),
                                abort_checked,
                                t!("settings.autoTasks.abortLaunch").to_string(),
                                true,
                                cx,
                            ))
                            .child(radio(
                                "auto-continue".into(),
                                !abort_checked,
                                t!("settings.autoTasks.continueLaunch").to_string(),
                                false,
                                cx,
                            )),
                    ),
            )
            .into_any_element();
        section_card(
            self,
            SectionCard::new(body)
                .title(t!("settings.autoTasks.title").to_string())
                .subtitle(t!("settings.autoTasks.subtitle").to_string())
                .actions(save_button),
        )
    }
}
