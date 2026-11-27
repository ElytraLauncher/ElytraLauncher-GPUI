//! 实例自动任务：跟随全局或单独配置（保存后写入 `.elytra-instance.toml`）。

use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::model::versions::VersionEntry;
use crate::ui::components::badge::{Badge, BadgeStyle, BadgeTone, badge};
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, icon_action,
};
use crate::ui::components::controls;
use crate::ui::components::setup_card::{SetupCardSpec, setup_card};
use crate::ui::theme::*;

use elytra_domain::launcher::auto_tasks::model::{
    AutoTaskAction, AutoTaskFailure, AutoTaskStep, AutoTasks, BackupScope,
};

impl Shell {
    pub(crate) fn settings_auto_tasks_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let version_id = version.id.clone();
        let save_id = version.id.clone();
        let save = action_button(
            self,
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
                            self,
                            "instance-auto-global",
                            t!("settings.autoTasks.useGlobal").to_string(),
                            !self.instance_auto_custom,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.switch_instance_auto_mode(false, window, cx);
                        })),
                    )
                    .child(
                        mode_button(
                            self,
                            "instance-auto-custom",
                            t!("settings.autoTasks.useCustom").to_string(),
                            self.instance_auto_custom,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.switch_instance_auto_mode(true, window, cx);
                        })),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(if self.instance_auto_saved {
                                self.palette.success
                            } else {
                                self.palette.text_tertiary
                            }))
                            .child(if self.instance_auto_running.is_some() {
                                t!("settings.autoTasks.running").to_string()
                            } else if self.instance_auto_saved {
                                t!("settings.autoTasks.savedInstance").to_string()
                            } else if self.instance_auto_custom {
                                t!("settings.autoTasks.hintCustom").to_string()
                            } else {
                                t!("settings.autoTasks.hintGlobal").to_string()
                            }),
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
        if !self.instance_auto_custom {
            for (phase, (label, desc)) in phase_meta.into_iter().enumerate() {
                let steps = auto_phase_slice(&self.instance_auto_global, phase).to_vec();
                let mut rows: Vec<AnyElement> = Vec::new();
                if self.instance_auto_running == Some(phase)
                    && let Some((index, total, action, message)) = &self.instance_auto_progress
                {
                    rows.push(auto_progress_line(self, *index, *total, action, message));
                }
                if steps.is_empty() {
                    rows.push(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("settings.autoTasks.globalEmpty").to_string())
                            .into_any_element(),
                    );
                }
                for step in &steps {
                    rows.push(auto_task_readonly_row(self, step));
                }
                let run_id = version_id.clone();
                let run = action_button(
                    self,
                    SharedString::from(format!("auto-run-global-{phase}")),
                    Some(IconName::Play),
                    t!("settings.autoTasks.runNow").to_string(),
                    ButtonTone::Secondary,
                    ButtonSize::Sm,
                    self.instance_auto_running.is_some(),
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
                    div()
                        .p(px(spacing::N12))
                        .rounded(px(radius::SM))
                        .border_1()
                        .border_color(rgba(self.palette.border_default))
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("settings.autoTasks.note").to_string()),
                )
                .id("instance-auto-scroll")
                .overflow_y_scrollbar()
                .into_any_element();
        }

        for (phase, (label, desc)) in phase_meta.into_iter().enumerate() {
            let steps = auto_phase_slice(&self.instance_auto_draft, phase).to_vec();
            let mut rows: Vec<AnyElement> = Vec::new();
            if self.instance_auto_running == Some(phase)
                && let Some((index, total, action, message)) = &self.instance_auto_progress
            {
                rows.push(auto_progress_line(self, *index, *total, action, message));
            }
            if steps.is_empty() {
                rows.push(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("settings.autoTasks.notConfigured").to_string())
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
                        self,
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
                self,
                SharedString::from(format!("auto-run-{phase}")),
                Some(IconName::Play),
                t!("settings.autoTasks.runNow").to_string(),
                ButtonTone::Secondary,
                ButtonSize::Sm,
                self.instance_auto_running.is_some(),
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
            self.instance_auto_draft.pre_on_failure == AutoTaskFailure::Abort,
            t!("settings.autoTasks.abortLaunch").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.instance_auto_draft.pre_on_failure = AutoTaskFailure::Abort;
            this.instance_auto_saved = false;
            cx.notify();
        }));
        let proceed = controls::check_toggle(
            self,
            SharedString::from("instance-auto-continue"),
            self.instance_auto_draft.pre_on_failure == AutoTaskFailure::Continue,
            t!("settings.autoTasks.continueLaunch").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.instance_auto_draft.pre_on_failure = AutoTaskFailure::Continue;
            this.instance_auto_saved = false;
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

    fn auto_task_step_row(
        &self,
        phase: usize,
        index: usize,
        step: &AutoTaskStep,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let kind = match &step.action {
            AutoTaskAction::Command { .. } => "command",
            _ => "builtin",
        };
        let label = auto_task_label(step);
        let enabled = step.enabled;
        let toggle = controls::check_toggle(
            self,
            SharedString::from(format!("auto-step-enable-{phase}-{index}")),
            enabled,
            String::new(),
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(step) = auto_phase_mut(&mut this.instance_auto_draft, phase).get_mut(index)
            {
                step.enabled = !step.enabled;
                this.instance_auto_saved = false;
            }
            cx.notify();
        }));
        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .bg(rgba(self.palette.surface_card))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(toggle)
                    .child(badge(
                        self,
                        Badge::new(
                            if kind == "command" {
                                t!("settings.autoTasks.kindCommand").to_string()
                            } else {
                                t!("settings.autoTasks.kindBuiltin").to_string()
                            },
                            if kind == "command" {
                                BadgeTone::Color(self.palette.text_secondary)
                            } else {
                                BadgeTone::Neutral
                            },
                        )
                        .style(BadgeStyle::Outline),
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .text_ellipsis()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_primary))
                            .child(label),
                    )
                    .child(
                        icon_action(
                            self,
                            SharedString::from(format!("auto-step-del-{phase}-{index}")),
                            IconName::Trash,
                            IconActionTone::Danger,
                            size::ICON_BOX_LG,
                            cx,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.remove_instance_auto_step(phase, index, window, cx);
                            },
                        )),
                    ),
            );
        if let AutoTaskAction::Command { .. } = &step.action
            && let Some(command) = self.instance_auto_cmd_inputs.get(&(phase, index))
        {
            let mut row = div().flex().items_center().gap(px(spacing::N8)).child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(Input::new(command).h(px(28.))),
            );
            if let Some(timeout) = self.instance_auto_timeout_inputs.get(&(phase, index)) {
                row = row.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N4))
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("settings.autoTasks.timeout").to_string())
                        .child(div().w(px(56.)).child(Input::new(timeout).h(px(24.))))
                        .child(t!("settings.autoTasks.seconds").to_string()),
                );
            }
            card = card.child(row);
        } else if let AutoTaskAction::BackupSaves { scope, .. } = &step.action {
            let selected = matches!(scope, BackupScope::Selected { .. });
            let selected_worlds: Vec<String> = match scope {
                BackupScope::All => Vec::new(),
                BackupScope::Selected { worlds } => worlds.clone(),
            };
            let all = action_button(
                self,
                SharedString::from(format!("auto-backup-all-{phase}-{index}")),
                None,
                t!("settings.autoTasks.scopeAll").to_string(),
                if selected {
                    ButtonTone::Secondary
                } else {
                    ButtonTone::Primary
                },
                ButtonSize::Sm,
                false,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.set_instance_auto_backup_scope(phase, index, false, cx);
            }));
            let worlds = self.instance_auto_worlds.clone();
            let pick = action_button(
                self,
                SharedString::from(format!("auto-backup-selected-{phase}-{index}")),
                None,
                t!("settings.autoTasks.scopeSelected").to_string(),
                if selected {
                    ButtonTone::Primary
                } else {
                    ButtonTone::Secondary
                },
                ButtonSize::Sm,
                worlds.is_empty(),
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.set_instance_auto_backup_scope(phase, index, true, cx);
            }));
            let mut editor = div().flex().flex_col().gap(px(spacing::N8)).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(all)
                    .child(pick),
            );
            if selected {
                let mut world_rows = div().flex().flex_wrap().gap(px(spacing::N8));
                for (world_index, world) in worlds.iter().enumerate() {
                    let checked = selected_worlds.iter().any(|name| name == world);
                    let world_name = world.clone();
                    let toggle = controls::check_toggle(
                        self,
                        SharedString::from(format!("auto-world-{phase}-{index}-{world_index}")),
                        checked,
                        world.clone(),
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_instance_auto_backup_world(phase, index, &world_name, cx);
                    }));
                    world_rows = world_rows.child(toggle);
                }
                if worlds.is_empty() {
                    world_rows = world_rows.child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("settings.autoTasks.noWorlds").to_string()),
                    );
                }
                editor = editor.child(world_rows);
            }
            if let Some(input) = self.instance_auto_keep_inputs.get(&(phase, index)) {
                editor = editor.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N4))
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("settings.autoTasks.keep").to_string())
                        .child(
                            div()
                                .w(px(56.))
                                .child(controls::text_field_sized(self, input, 24.)),
                        )
                        .child(t!("settings.autoTasks.copies").to_string()),
                );
            }
            card = card.child(editor);
        }
        card.into_any_element()
    }
}

fn auto_progress_line(
    shell: &Shell,
    index: u32,
    total: u32,
    action: &str,
    message: &str,
) -> AnyElement {
    div()
        .p(px(spacing::N8))
        .rounded(px(radius::SM))
        .bg(rgba(shell.palette.brand_bg))
        .text_size(px(font::SM))
        .text_color(rgba(shell.palette.brand))
        .child(format!(
            "{action} · {message} ({}/{total})",
            index.saturating_add(1)
        ))
        .into_any_element()
}

fn auto_task_label(step: &AutoTaskStep) -> String {
    match &step.action {
        AutoTaskAction::BackupSaves { scope, keep } => t!(
            "settings.autoTasks.backupSummary",
            scope = match scope {
                BackupScope::All => t!("settings.autoTasks.scopeAll").to_string(),
                BackupScope::Selected { worlds } => {
                    t!(
                        "settings.autoTasks.scopeSelectedCount",
                        count = worlds.len()
                    )
                    .to_string()
                }
            },
            keep = *keep
        )
        .to_string(),
        AutoTaskAction::RecordMods => t!("settings.autoTasks.builtin.recordMods.label").to_string(),
        AutoTaskAction::PackCrashLogs => {
            t!("settings.autoTasks.builtin.packCrashLogs.label").to_string()
        }
        AutoTaskAction::Command { command, .. } => {
            if command.trim().is_empty() {
                t!("settings.autoTasks.emptyCommand").to_string()
            } else {
                command.clone()
            }
        }
    }
}

fn auto_task_readonly_row(shell: &Shell, step: &AutoTaskStep) -> AnyElement {
    let kind = matches!(step.action, AutoTaskAction::Command { .. });
    div()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .p(px(spacing::N8))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .child(badge(
            shell,
            Badge::new(
                if kind {
                    t!("settings.autoTasks.kindCommand").to_string()
                } else {
                    t!("settings.autoTasks.kindBuiltin").to_string()
                },
                if kind {
                    BadgeTone::Color(shell.palette.text_secondary)
                } else {
                    BadgeTone::Neutral
                },
            )
            .style(BadgeStyle::Outline),
        ))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .text_size(px(font::SM))
                .text_color(rgba(shell.palette.text_primary))
                .child(auto_task_label(step)),
        )
        .children((!step.enabled).then(|| {
            div()
                .text_size(px(font::XS))
                .text_color(rgba(shell.palette.text_tertiary))
                .child(t!("settings.autoTasks.disabled").to_string())
        }))
        .into_any_element()
}

fn mode_button(
    shell: &Shell,
    id: &'static str,
    label: String,
    active: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(spacing::N12))
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(if active {
            shell.palette.brand
        } else {
            shell.palette.border_default
        }))
        .bg(rgba(if active {
            shell.palette.brand_bg
        } else {
            color::TRANSPARENT
        }))
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgba(if active {
            shell.palette.brand
        } else {
            shell.palette.text_secondary
        }))
        .cursor_pointer()
        .on_click(cx.listener(|_, _, _, _| {}))
        .child(label)
}

fn auto_phase_slice(tasks: &AutoTasks, phase: usize) -> &[AutoTaskStep] {
    match phase {
        0 => &tasks.pre_launch,
        1 => &tasks.on_crash,
        _ => &tasks.post_exit,
    }
}

fn auto_phase_mut(tasks: &mut AutoTasks, phase: usize) -> &mut Vec<AutoTaskStep> {
    match phase {
        0 => &mut tasks.pre_launch,
        1 => &mut tasks.on_crash,
        _ => &mut tasks.post_exit,
    }
}
