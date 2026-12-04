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
        let mut phase_sections: Vec<AnyElement> = Vec::new();
        for (phase, (label_key, desc_key)) in phase_meta.iter().enumerate() {
            let steps = self.settings.auto_tasks.phase(phase).to_vec();
            let mut step_cards: Vec<AnyElement> = Vec::new();
            for (index, step) in steps.iter().enumerate() {
                let kind = match &step.action {
                    AutoTaskAction::Command { .. } => "command",
                    _ => "builtin",
                };
                let label = match &step.action {
                    AutoTaskAction::BackupSaves { scope, keep } => {
                        let scope_text = match scope {
                            BackupScope::All => t!("settings.autoTasks.scopeAll").to_string(),
                            BackupScope::Selected { worlds } => t!(
                                "settings.autoTasks.scopeSelectedCount",
                                count = worlds.len()
                            )
                            .to_string(),
                        };
                        t!(
                            "settings.autoTasks.backupSummary",
                            scope = scope_text,
                            keep = keep
                        )
                        .to_string()
                    }
                    AutoTaskAction::RecordMods => {
                        t!("settings.autoTasks.builtin.recordMods.label").to_string()
                    }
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
                };
                let step_id = step.id;
                let enabled = step.enabled;
                let mut card = Surface::card()
                    .flex()
                    .flex_col()
                    .px(px(spacing::N10))
                    .py(px(spacing::N8))
                    .mb(px(spacing::N6))
                    .rounded(px(radius::SM))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(
                                div()
                                    .id(SharedString::from(format!("auto-enable-{step_id}")))
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N8))
                                    .min_w(px(0.))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        for phase in 0..3 {
                                            for step in this.settings.auto_tasks.phase_mut(phase) {
                                                if step.id == step_id {
                                                    step.enabled = !step.enabled;
                                                }
                                            }
                                        }
                                        this.settings.save();
                                        cx.notify();
                                    }))
                                    .child(marker(enabled, size::ICON_MD, MarkerStyle::Check, cx))
                                    .child(Tag::tone(
                                        if kind == "command" {
                                            t!("settings.autoTasks.kindCommand")
                                        } else {
                                            t!("settings.autoTasks.kindBuiltin")
                                        },
                                        if kind == "command" {
                                            TagTone::Brand
                                        } else {
                                            TagTone::Neutral
                                        },
                                    ))
                                    .child(
                                        Text::new(label)
                                            .tone(TextTone::Primary)
                                            .size(TextSize::Sm)
                                            .min_w(px(0.))
                                            .overflow_hidden(),
                                    ),
                            )
                            .child(div().flex_1())
                            .child(
                                icon_action(
                                    self,
                                    SharedString::from(format!("auto-del-{step_id}")),
                                    IconName::Trash,
                                    IconActionTone::Danger,
                                    size::ICON_BOX_LG,
                                    cx,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.remove_auto_step(phase, index, cx);
                                    },
                                )),
                            ),
                    );
                match &step.action {
                    AutoTaskAction::Command { .. } => {
                        if let Some(input) = self.settings_ui.auto_cmd_inputs.get(&step_id) {
                            let mut row = div()
                                .flex()
                                .items_center()
                                .gap(px(spacing::N10))
                                .mt(px(spacing::N8))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .child(Input::new(input).h(px(28.))),
                                );
                            if let Some(timeout) =
                                self.settings_ui.auto_timeout_inputs.get(&step_id)
                            {
                                row = row.child(
                                    div()
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .gap(px(spacing::N4))
                                        .child(
                                            Text::new(t!("settings.autoTasks.timeout"))
                                                .tone(TextTone::Tertiary)
                                                .size(TextSize::Sm),
                                        )
                                        .child(
                                            div().w(px(56.)).child(Input::new(timeout).h(px(24.))),
                                        )
                                        .child(
                                            Text::new(t!("settings.autoTasks.seconds"))
                                                .tone(TextTone::Tertiary)
                                                .size(TextSize::Sm),
                                        ),
                                );
                            }
                            card = card.child(row);
                        }
                    }
                    AutoTaskAction::BackupSaves { scope, keep } => {
                        let scope_all = matches!(scope, BackupScope::All);
                        let selected: Vec<String> = match scope {
                            BackupScope::Selected { worlds } => worlds.clone(),
                            _ => Vec::new(),
                        };
                        let worlds = self.settings_ui.auto_worlds.clone();
                        let mut edit = div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N6))
                            .mt(px(spacing::N8))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N12))
                                    .child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "auto-scope-all-{step_id}"
                                            )))
                                            .flex()
                                            .items_center()
                                            .gap(px(spacing::N4))
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                for phase in 0..3 {
                                                    for step in
                                                        this.settings.auto_tasks.phase_mut(phase)
                                                    {
                                                        if step.id == step_id
                                                            && let AutoTaskAction::BackupSaves {
                                                                scope,
                                                                ..
                                                            } = &mut step.action
                                                        {
                                                            *scope = BackupScope::All;
                                                        }
                                                    }
                                                }
                                                this.settings.save();
                                                cx.notify();
                                            }))
                                            .child(marker(
                                                scope_all,
                                                size::ICON_XS,
                                                MarkerStyle::Radio,
                                                cx,
                                            ))
                                            .child(
                                                Text::new(t!("settings.autoTasks.scopeAll"))
                                                    .tone(TextTone::Secondary)
                                                    .size(TextSize::Sm),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "auto-scope-sel-{step_id}"
                                            )))
                                            .flex()
                                            .items_center()
                                            .gap(px(spacing::N4))
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                for phase in 0..3 {
                                                    for step in
                                                        this.settings.auto_tasks.phase_mut(phase)
                                                    {
                                                        if step.id == step_id
                                                            && let AutoTaskAction::BackupSaves {
                                                                scope,
                                                                ..
                                                            } = &mut step.action
                                                            && matches!(scope, BackupScope::All)
                                                        {
                                                            *scope = BackupScope::Selected {
                                                                worlds: Vec::new(),
                                                            };
                                                        }
                                                    }
                                                }
                                                this.settings.save();
                                                cx.notify();
                                            }))
                                            .child(marker(
                                                !scope_all,
                                                size::ICON_XS,
                                                MarkerStyle::Radio,
                                                cx,
                                            ))
                                            .child(
                                                Text::new(t!("settings.autoTasks.scopeSelected"))
                                                    .tone(TextTone::Secondary)
                                                    .size(TextSize::Sm),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(spacing::N4))
                                            .child(
                                                Text::new(t!("settings.autoTasks.keep"))
                                                    .tone(TextTone::Tertiary)
                                                    .size(TextSize::Sm),
                                            )
                                            .child(
                                                IconButton::new(
                                                    SharedString::from(format!(
                                                        "auto-keep-dec-{step_id}"
                                                    )),
                                                    IconName::Minus,
                                                )
                                                .size(size::ICON_BOX)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    for phase in 0..3 {
                                                        for step in this
                                                            .settings
                                                            .auto_tasks
                                                            .phase_mut(phase)
                                                        {
                                                            if step.id == step_id
                                                                && let AutoTaskAction::BackupSaves {
                                                                    keep,
                                                                    ..
                                                                } = &mut step.action
                                                            {
                                                                *keep = (*keep)
                                                                    .saturating_sub(1)
                                                                    .max(1);
                                                            }
                                                        }
                                                    }
                                                    this.settings.save();
                                                    cx.notify();
                                                })),
                                            )
                                            .child(
                                                Text::new(keep.to_string())
                                                    .tone(TextTone::Primary)
                                                    .size(TextSize::Sm)
                                                    .min_w(px(20.))
                                                    .text_center(),
                                            )
                                            .child(
                                                IconButton::new(
                                                    SharedString::from(format!(
                                                        "auto-keep-inc-{step_id}"
                                                    )),
                                                    IconName::Plus,
                                                )
                                                .size(size::ICON_BOX)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    for phase in 0..3 {
                                                        for step in this
                                                            .settings
                                                            .auto_tasks
                                                            .phase_mut(phase)
                                                        {
                                                            if step.id == step_id
                                                                && let AutoTaskAction::BackupSaves {
                                                                    keep,
                                                                    ..
                                                                } = &mut step.action
                                                            {
                                                                *keep = (*keep + 1).min(50);
                                                            }
                                                        }
                                                    }
                                                    this.settings.save();
                                                    cx.notify();
                                                })),
                                            )
                                            .child(
                                                Text::new(t!("settings.autoTasks.copies"))
                                                    .tone(TextTone::Tertiary)
                                                    .size(TextSize::Sm),
                                            ),
                                    ),
                            );
                        if !scope_all {
                            let mut world_rows: Vec<AnyElement> = Vec::new();
                            for world in &worlds {
                                let name = world.clone();
                                let checked = selected.contains(world);
                                world_rows.push(
                                    div()
                                        .id(SharedString::from(format!(
                                            "auto-world-{step_id}-{name}"
                                        )))
                                        .flex()
                                        .items_center()
                                        .gap(px(spacing::N4))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            for phase in 0..3 {
                                                for step in
                                                    this.settings.auto_tasks.phase_mut(phase)
                                                {
                                                    if step.id == step_id
                                                        && let AutoTaskAction::BackupSaves {
                                                            scope: BackupScope::Selected { worlds },
                                                            ..
                                                        } = &mut step.action
                                                    {
                                                        if let Some(pos) =
                                                            worlds.iter().position(|w| w == &name)
                                                        {
                                                            worlds.remove(pos);
                                                        } else {
                                                            worlds.push(name.clone());
                                                        }
                                                    }
                                                }
                                            }
                                            this.settings.save();
                                            cx.notify();
                                        }))
                                        .child(marker(
                                            checked,
                                            size::ICON_XS,
                                            MarkerStyle::Filled,
                                            cx,
                                        ))
                                        .child(
                                            Text::new(world.clone())
                                                .tone(TextTone::Secondary)
                                                .size(TextSize::Sm),
                                        )
                                        .into_any_element(),
                                );
                            }
                            let body = if worlds.is_empty() {
                                empty_hint(self, t!("settings.autoTasks.noWorlds").to_string())
                            } else {
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(spacing::N8))
                                    .children(world_rows)
                                    .into_any_element()
                            };
                            edit = edit.child(
                                Surface::card()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(spacing::N8))
                                    .p(px(spacing::N6))
                                    .px(px(spacing::N8))
                                    .rounded(px(radius::SM))
                                    .child(body),
                            );
                        }
                        card = card.child(edit);
                    }
                    _ => {}
                }
                step_cards.push(card.into_any_element());
            }
            let empty = if steps.is_empty() {
                empty_hint(self, t!("settings.autoTasks.notConfigured").to_string())
            } else {
                div().into_any_element()
            };
            let shell = cx.entity();
            let add_btn = Surface::outline()
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .h(px(24.))
                .px(px(spacing::N10))
                .rounded(px(radius::SM))
                .border_dashed()
                .cursor_pointer()
                .child(Icon::new(IconName::Plus).size(px(size::ICON_XS)))
                .child(
                    Text::new(t!("settings.autoTasks.addAction"))
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm),
                );
            let items: Vec<MenuItem> = [
                (
                    "backup_saves",
                    t!("settings.autoTasks.builtin.backupSaves.label").to_string(),
                ),
                (
                    "record_mods",
                    t!("settings.autoTasks.builtin.recordMods.label").to_string(),
                ),
                (
                    "pack_crash_logs",
                    t!("settings.autoTasks.builtin.packCrashLogs.label").to_string(),
                ),
                (
                    "command",
                    t!("settings.autoTasks.customCommand").to_string(),
                ),
            ]
            .into_iter()
            .map(|(kind, label)| {
                let shell = shell.clone();
                MenuItem::new(label).on_click(move |window, cx| {
                    shell.update(cx, |this, cx| {
                        this.add_auto_step(phase, kind, window, cx);
                    });
                })
            })
            .collect();
            let add_menu = Menu::new(
                SharedString::from(format!("auto-add-{phase}")),
                add_btn,
                items,
            )
            .into_any_element();
            phase_sections.push(
                div()
                    .flex()
                    .flex_col()
                    .child(div().mb(px(spacing::N6)).child(section_heading(
                        self,
                        t!(*label_key).to_string(),
                        Some(t!(*desc_key).to_string()),
                        SectionLevel::Subsection,
                        None,
                    )))
                    .child(empty)
                    .children(step_cards)
                    .child(add_menu)
                    .into_any_element(),
            );
        }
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
                    .items_center()
                    .gap(px(spacing::N12))
                    .pt(px(spacing::N12))
                    .child(Divider::horizontal())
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
