//! 实例自动任务：跟随全局或单独配置（保存后写入 `.elytra-instance.toml`）。

use crate::ui::ds::hover::HoverRoot;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::input::Input;
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::surface::{Surface, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::model::versions::VersionEntry;
use crate::ui::components::controls;
use crate::ui::components::setup_card::{SetupCardSpec, setup_card};
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::ds::tag::{Badge, BadgeStyle, BadgeTone, badge};
use crate::ui::theme::*;

use elytra_domain::launcher::auto_tasks::model::{
    AutoTaskAction, AutoTaskFailure, AutoTaskStep, AutoTasks, BackupScope,
};

mod helpers;
mod step;

use helpers::*;

impl Shell {
    pub(crate) fn settings_auto_tasks_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let version_id = version.id.clone();
        let save_id = version.id.clone();
        let save = action_button(
            "instance-auto-save",
            None,
            t!("settings.autoTasks.save").to_string(),
            ButtonTone::Primary,
            ButtonSize::Sm,
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.save_instance_auto_tasks(&save_id, cx);
        }));
        let mode_card = setup_card(
            self,
            SetupCardSpec {
                title: t!("settings.autoTasks.title").to_string(),
                desc: Some(t!("settings.autoTasks.subtitle").to_string()),
                actions: Some(save.into_any_element()),
                flush: false,
                fill: false,
                body: div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        mode_button(
                            "instance-auto-global",
                            t!("settings.autoTasks.useGlobal").to_string(),
                            !self.instance.auto_custom,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.switch_instance_auto_mode(false, window, cx);
                        })),
                    )
                    .child(
                        mode_button(
                            "instance-auto-custom",
                            t!("settings.autoTasks.useCustom").to_string(),
                            self.instance.auto_custom,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.switch_instance_auto_mode(true, window, cx);
                        })),
                    )
                    .child(div().flex_1())
                    .child(
                        Text::new({
                            if self.instance.auto_running.is_some() {
                                t!("settings.autoTasks.running").to_string()
                            } else if self.instance.auto_saved {
                                t!("settings.autoTasks.savedInstance").to_string()
                            } else if self.instance.auto_custom {
                                t!("settings.autoTasks.hintCustom").to_string()
                            } else {
                                t!("settings.autoTasks.hintGlobal").to_string()
                            }
                        })
                        .tone(if self.instance.auto_saved {
                            TextTone::Success
                        } else {
                            TextTone::Tertiary
                        })
                        .size(TextSize::Xs),
                    )
                    .into_any_element(),
            },
        );
        let mut page = super::page_container();
        page = page.child(mode_card);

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
        if !self.instance.auto_custom {
            for (phase, (label, desc)) in phase_meta.into_iter().enumerate() {
                let steps = auto_phase_slice(&self.instance.auto_global, phase).to_vec();
                let mut rows: Vec<AnyElement> = Vec::new();
                if self.instance.auto_running == Some(phase)
                    && let Some((index, total, action, message)) = &self.instance.auto_progress
                {
                    rows.push(auto_progress_line(*index, *total, action, message));
                }
                if steps.is_empty() {
                    rows.push(
                        Text::new(t!("settings.autoTasks.globalEmpty"))
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Sm)
                            .into_any_element(),
                    );
                }
                for step in &steps {
                    rows.push(auto_task_readonly_row(self, step));
                }
                let run_id = version_id.clone();
                let run = action_button(
                    SharedString::from(format!("auto-run-global-{phase}")),
                    Some(IconName::Play),
                    t!("settings.autoTasks.runNow").to_string(),
                    ButtonTone::Secondary,
                    ButtonSize::Sm,
                    self.instance.auto_running.is_some(),
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.run_instance_auto_phase(&run_id, phase, cx);
                }));
                page = page.child(setup_card(
                    self,
                    SetupCardSpec {
                        title: t!(label).to_string(),
                        desc: Some(t!(desc).to_string()),
                        actions: Some(run.into_any_element()),
                        flush: false,
                        fill: false,
                        body: div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N8))
                            .children(rows)
                            .into_any_element(),
                    },
                ));
            }
            return page
                .child(
                    Surface::outline()
                        .p(px(spacing::N12))
                        .rounded(px(radius::SM))
                        .child(
                            Text::new(t!("settings.autoTasks.note"))
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Sm),
                        ),
                )
                .id("instance-auto-scroll")
                .overflow_y_scrollbar()
                .into_any_element();
        }

        for (phase, (label, desc)) in phase_meta.into_iter().enumerate() {
            let steps = auto_phase_slice(&self.instance.auto_draft, phase).to_vec();
            let mut rows: Vec<AnyElement> = Vec::new();
            if self.instance.auto_running == Some(phase)
                && let Some((index, total, action, message)) = &self.instance.auto_progress
            {
                rows.push(auto_progress_line(*index, *total, action, message));
            }
            if steps.is_empty() {
                rows.push(
                    Text::new(t!("settings.autoTasks.notConfigured"))
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Sm)
                        .into_any_element(),
                );
            }
            for (index, step) in steps.iter().enumerate() {
                rows.push(self.auto_task_step_row(phase, index, step, cx));
            }
            let mut add_buttons = div()
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .pt(px(spacing::N8));
            for (kind, key) in [
                (
                    "backup_saves",
                    "settings.autoTasks.builtin.backupSaves.label",
                ),
                ("record_mods", "settings.autoTasks.builtin.recordMods.label"),
                (
                    "pack_crash_logs",
                    "settings.autoTasks.builtin.packCrashLogs.label",
                ),
                ("command", "settings.autoTasks.customCommand"),
            ] {
                add_buttons = add_buttons.child(
                    action_button(
                        SharedString::from(format!("auto-add-{phase}-{kind}")),
                        Some(IconName::Plus),
                        t!(key).to_string(),
                        ButtonTone::Secondary,
                        ButtonSize::Sm,
                        false,
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.add_instance_auto_step(phase, kind, window, cx);
                    })),
                );
            }
            rows.push(add_buttons.into_any_element());
            let run_id = version_id.clone();
            let run = action_button(
                SharedString::from(format!("auto-run-{phase}")),
                Some(IconName::Play),
                t!("settings.autoTasks.runNow").to_string(),
                ButtonTone::Secondary,
                ButtonSize::Sm,
                self.instance.auto_running.is_some(),
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.run_instance_auto_phase(&run_id, phase, cx);
            }));
            page = page.child(setup_card(
                self,
                SetupCardSpec {
                    title: t!(label).to_string(),
                    desc: Some(t!(desc).to_string()),
                    actions: Some(run.into_any_element()),
                    flush: false,
                    fill: false,
                    body: div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N8))
                        .children(rows)
                        .into_any_element(),
                },
            ));
        }
        let abort = controls::check_toggle(
            self,
            SharedString::from("instance-auto-abort"),
            self.instance.auto_draft.pre_on_failure == AutoTaskFailure::Abort,
            t!("settings.autoTasks.abortLaunch").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.instance.auto_draft.pre_on_failure = AutoTaskFailure::Abort;
            this.instance.auto_saved = false;
            cx.notify();
        }));
        let proceed = controls::check_toggle(
            self,
            SharedString::from("instance-auto-continue"),
            self.instance.auto_draft.pre_on_failure == AutoTaskFailure::Continue,
            t!("settings.autoTasks.continueLaunch").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.instance.auto_draft.pre_on_failure = AutoTaskFailure::Continue;
            this.instance.auto_saved = false;
            cx.notify();
        }));
        page.child(setup_card(
            self,
            SetupCardSpec {
                title: t!("settings.autoTasks.failureLabel").to_string(),
                desc: None,
                actions: None,
                flush: false,
                fill: false,
                body: div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N16))
                    .child(abort)
                    .child(proceed)
                    .into_any_element(),
            },
        ))
        .id("instance-auto-scroll")
        .overflow_y_scrollbar()
        .into_any_element()
    }
}
