//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::Input;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn settings_auto_tasks_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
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
                .gap(px(4.))
                .cursor_pointer()
                .text_size(px(11.5))
                .text_color(rgba(palette.text_secondary))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings.auto_tasks.pre_on_failure =
                        if checked_out { "abort" } else { "continue" }.into();
                    this.settings.save();
                    cx.notify();
                }))
                .child(
                    div()
                        .size(px(12.))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(if checked {
                            rgba(palette.brand)
                        } else {
                            rgba(palette.border_default)
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(if checked {
                            div()
                                .size(px(6.))
                                .rounded(px(3.))
                                .bg(rgba(palette.brand))
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                )
                .child(label)
                .into_any_element()
        };
        let mut phase_sections: Vec<AnyElement> = Vec::new();
        for (phase, (label_key, desc_key)) in phase_meta.iter().enumerate() {
            let steps = self.settings.auto_tasks.phase(phase).to_vec();
            let mut step_cards: Vec<AnyElement> = Vec::new();
            for (index, step) in steps.iter().enumerate() {
                let kind = match &step.action {
                    crate::core::settings::AutoTaskAction::Command { .. } => "command",
                    _ => "builtin",
                };
                let label = match &step.action {
                    crate::core::settings::AutoTaskAction::BackupSaves { scope, keep } => {
                        let scope_text = match scope {
                            crate::core::settings::BackupScope::All => {
                                t!("settings.autoTasks.scopeAll").to_string()
                            }
                            crate::core::settings::BackupScope::Selected { worlds } => t!(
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
                    crate::core::settings::AutoTaskAction::RecordMods => {
                        t!("settings.autoTasks.builtin.recordMods.label").to_string()
                    }
                    crate::core::settings::AutoTaskAction::PackCrashLogs => {
                        t!("settings.autoTasks.builtin.packCrashLogs.label").to_string()
                    }
                    crate::core::settings::AutoTaskAction::Command { command, .. } => {
                        if command.trim().is_empty() {
                            t!("settings.autoTasks.emptyCommand").to_string()
                        } else {
                            command.clone()
                        }
                    }
                };
                let step_id = step.id;
                let enabled = step.enabled;
                let mut card = div()
                    .flex()
                    .flex_col()
                    .px(px(10.))
                    .py(px(8.))
                    .mb(px(6.))
                    .bg(rgba(palette.surface_card))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .rounded(px(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .id(SharedString::from(format!("auto-enable-{step_id}")))
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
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
                                    .child(if enabled {
                                        div()
                                            .size(px(16.))
                                            .flex_none()
                                            .rounded(px(4.))
                                            .bg(rgba(palette.brand))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                Icon::new(IconName::Check)
                                                    .size(px(12.))
                                                    .text_color(rgba(0xFFFFFFFF)),
                                            )
                                            .into_any_element()
                                    } else {
                                        div()
                                            .size(px(16.))
                                            .flex_none()
                                            .rounded(px(4.))
                                            .border_1()
                                            .border_color(rgba(palette.border_default))
                                            .into_any_element()
                                    })
                                    .child(
                                        div()
                                            .flex_none()
                                            .px(px(6.))
                                            .py(px(1.))
                                            .rounded(px(4.))
                                            .border_1()
                                            .border_color(rgba(palette.border_default))
                                            .text_size(px(10.5))
                                            .text_color(if kind == "command" {
                                                rgba(palette.text_secondary)
                                            } else {
                                                rgba(palette.text_tertiary)
                                            })
                                            .child(if kind == "command" {
                                                t!("settings.autoTasks.kindCommand").to_string()
                                            } else {
                                                t!("settings.autoTasks.kindBuiltin").to_string()
                                            }),
                                    )
                                    .child(
                                        div()
                                            .min_w(px(0.))
                                            .overflow_hidden()
                                            .text_size(px(12.))
                                            .text_color(rgba(palette.text_primary))
                                            .child(label),
                                    ),
                            )
                            .child(div().flex_1())
                            .child(
                                div()
                                    .id(SharedString::from(format!("auto-del-{step_id}")))
                                    .flex_none()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(24.))
                                    .rounded(px(6.))
                                    .cursor_pointer()
                                    .text_color(rgba(palette.text_tertiary))
                                    .hover(|style| style.text_color(rgba(palette.danger)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.remove_auto_step(phase, index, cx);
                                    }))
                                    .child(Icon::new(IconName::Trash).size(px(12.))),
                            ),
                    );
                match &step.action {
                    crate::core::settings::AutoTaskAction::Command { .. } => {
                        if let Some(input) = self.auto_cmd_inputs.get(&step_id) {
                            let mut row =
                                div().flex().items_center().gap(px(10.)).mt(px(8.)).child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.))
                                        .child(Input::new(input).h(px(28.))),
                                );
                            if let Some(timeout) = self.auto_timeout_inputs.get(&step_id) {
                                row = row.child(
                                    div()
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .gap(px(4.))
                                        .text_size(px(11.5))
                                        .text_color(rgba(palette.text_tertiary))
                                        .child(t!("settings.autoTasks.timeout").to_string())
                                        .child(
                                            div().w(px(56.)).child(Input::new(timeout).h(px(24.))),
                                        )
                                        .child(t!("settings.autoTasks.seconds").to_string()),
                                );
                            }
                            card = card.child(row);
                        }
                    }
                    crate::core::settings::AutoTaskAction::BackupSaves { scope, keep } => {
                        let scope_all = matches!(scope, crate::core::settings::BackupScope::All);
                        let selected: Vec<String> = match scope {
                            crate::core::settings::BackupScope::Selected { worlds } => {
                                worlds.clone()
                            }
                            _ => Vec::new(),
                        };
                        let worlds = self.auto_worlds.clone();
                        let mut edit = div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .mt(px(8.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(12.))
                                    .child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "auto-scope-all-{step_id}"
                                            )))
                                            .flex()
                                            .items_center()
                                            .gap(px(4.))
                                            .cursor_pointer()
                                            .text_size(px(11.5))
                                            .text_color(rgba(palette.text_secondary))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                for phase in 0..3 {
                                                    for step in
                                                        this.settings.auto_tasks.phase_mut(phase)
                                                    {
                                                        if step.id == step_id
                                                            && let crate::core::settings::AutoTaskAction::BackupSaves { scope, .. } =
                                                                &mut step.action
                                                            {
                                                                *scope = crate::core::settings::BackupScope::All;
                                                            }
                                                    }
                                                }
                                                this.settings.save();
                                                cx.notify();
                                            }))
                                            .child(
                                                div()
                                                    .size(px(12.))
                                                    .rounded(px(6.))
                                                    .border_1()
                                                    .border_color(if scope_all {
                                                        rgba(palette.brand)
                                                    } else {
                                                        rgba(palette.border_default)
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(if scope_all {
                                                        div()
                                                            .size(px(6.))
                                                            .rounded(px(3.))
                                                            .bg(rgba(palette.brand))
                                                            .into_any_element()
                                                    } else {
                                                        div().into_any_element()
                                                    }),
                                            )
                                            .child(
                                                t!("settings.autoTasks.scopeAll").to_string(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "auto-scope-sel-{step_id}"
                                            )))
                                            .flex()
                                            .items_center()
                                            .gap(px(4.))
                                            .cursor_pointer()
                                            .text_size(px(11.5))
                                            .text_color(rgba(palette.text_secondary))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                for phase in 0..3 {
                                                    for step in
                                                        this.settings.auto_tasks.phase_mut(phase)
                                                    {
                                                        if step.id == step_id
                                                            && let crate::core::settings::AutoTaskAction::BackupSaves { scope, .. } =
                                                                &mut step.action
                                                                && matches!(
                                                                    scope,
                                                                    crate::core::settings::BackupScope::All
                                                                ) {
                                                                    *scope = crate::core::settings::BackupScope::Selected {
                                                                        worlds: Vec::new(),
                                                                    };
                                                                }
                                                    }
                                                }
                                                this.settings.save();
                                                cx.notify();
                                            }))
                                            .child(
                                                div()
                                                    .size(px(12.))
                                                    .rounded(px(6.))
                                                    .border_1()
                                                    .border_color(if !scope_all {
                                                        rgba(palette.brand)
                                                    } else {
                                                        rgba(palette.border_default)
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(if !scope_all {
                                                        div()
                                                            .size(px(6.))
                                                            .rounded(px(3.))
                                                            .bg(rgba(palette.brand))
                                                            .into_any_element()
                                                    } else {
                                                        div().into_any_element()
                                                    }),
                                            )
                                            .child(
                                                t!("settings.autoTasks.scopeSelected")
                                                    .to_string(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(4.))
                                            .text_size(px(11.5))
                                            .text_color(rgba(palette.text_tertiary))
                                            .child(
                                                t!("settings.autoTasks.keep").to_string(),
                                            )
                                            .child(
                                                div()
                                                    .id(SharedString::from(format!(
                                                        "auto-keep-dec-{step_id}"
                                                    )))
                                                    .size(px(20.))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(4.))
                                                    .border_1()
                                                    .border_color(rgba(palette.border_default))
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            for phase in 0..3 {
                                                                for step in this
                                                                    .settings
                                                                    .auto_tasks
                                                                    .phase_mut(phase)
                                                                {
                                                                    if step.id == step_id
                                                                        && let crate::core::settings::AutoTaskAction::BackupSaves { keep, .. } =
                                                                            &mut step.action
                                                                        {
                                                                            *keep = (*keep).saturating_sub(1).max(1);
                                                                        }
                                                                }
                                                            }
                                                            this.settings.save();
                                                            cx.notify();
                                                        },
                                                    ))
                                                    .child("-"),
                                            )
                                            .child(
                                                div()
                                                    .min_w(px(20.))
                                                    .text_center()
                                                    .text_size(px(11.5))
                                                    .text_color(rgba(palette.text_primary))
                                                    .child(keep.to_string()),
                                            )
                                            .child(
                                                div()
                                                    .id(SharedString::from(format!(
                                                        "auto-keep-inc-{step_id}"
                                                    )))
                                                    .size(px(20.))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(4.))
                                                    .border_1()
                                                    .border_color(rgba(palette.border_default))
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            for phase in 0..3 {
                                                                for step in this
                                                                    .settings
                                                                    .auto_tasks
                                                                    .phase_mut(phase)
                                                                {
                                                                    if step.id == step_id
                                                                        && let crate::core::settings::AutoTaskAction::BackupSaves { keep, .. } =
                                                                            &mut step.action
                                                                        {
                                                                            *keep = (*keep + 1).min(50);
                                                                        }
                                                                }
                                                            }
                                                            this.settings.save();
                                                            cx.notify();
                                                        },
                                                    ))
                                                    .child("+"),
                                            )
                                            .child(
                                                t!("settings.autoTasks.copies").to_string(),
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
                                        .gap(px(4.))
                                        .cursor_pointer()
                                        .text_size(px(11.5))
                                        .text_color(rgba(palette.text_secondary))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            for phase in 0..3 {
                                                for step in
                                                    this.settings.auto_tasks.phase_mut(phase)
                                                {
                                                    if step.id == step_id
                                                        && let crate::core::settings::AutoTaskAction::BackupSaves {
                                                            scope: crate::core::settings::BackupScope::Selected { worlds },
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
                                        .child(
                                            div()
                                                .size(px(12.))
                                                .rounded(px(3.))
                                                .border_1()
                                                .border_color(if checked {
                                                    rgba(palette.brand)
                                                } else {
                                                    rgba(palette.border_default)
                                                })
                                                .bg(if checked {
                                                    rgba(palette.brand)
                                                } else {
                                                    rgba(0x00000000)
                                                }),
                                        )
                                        .child(world.clone())
                                        .into_any_element(),
                                );
                            }
                            let body = if worlds.is_empty() {
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgba(palette.text_tertiary))
                                    .child(t!("settings.autoTasks.noWorlds").to_string())
                                    .into_any_element()
                            } else {
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(8.))
                                    .children(world_rows)
                                    .into_any_element()
                            };
                            edit = edit.child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(8.))
                                    .p(px(6.))
                                    .px(px(8.))
                                    .rounded(px(6.))
                                    .bg(rgba(palette.surface_card))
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
                div()
                    .py(px(4.))
                    .text_size(px(11.5))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("settings.autoTasks.notConfigured").to_string())
                    .into_any_element()
            } else {
                div().into_any_element()
            };
            let menu_open = self.auto_add_menu == Some(phase);
            let menu_closing = self.auto_menu_closing == Some(phase);
            let add_btn = div()
                .id(SharedString::from(format!("auto-add-{phase}")))
                .flex()
                .items_center()
                .gap(px(4.))
                .h(px(24.))
                .px(px(10.))
                .rounded(px(6.))
                .border_1()
                .border_dashed()
                .border_color(rgba(palette.border_default))
                .cursor_pointer()
                .text_size(px(11.5))
                .text_color(rgba(palette.text_secondary))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.auto_add_menu = if this.auto_add_menu == Some(phase) {
                            None
                        } else {
                            Some(phase)
                        };
                        cx.notify();
                    }),
                )
                .child(Icon::new(IconName::Plus).size(px(12.)))
                .child(t!("settings.autoTasks.addAction").to_string());
            let menu = if menu_open || menu_closing {
                let items: Vec<AnyElement> = [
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
                    div()
                        .id(SharedString::from(format!("auto-add-{phase}-{kind}")))
                        .px(px(8.))
                        .py(px(6.))
                        .rounded(px(4.))
                        .cursor_pointer()
                        .text_size(px(12.))
                        .text_color(rgba(palette.text_primary))
                        .hover(|style| style.bg(rgba(palette.surface_hover)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.add_auto_step(phase, kind, window, cx);
                            }),
                        )
                        .child(label)
                        .into_any_element()
                })
                .collect();
                deferred(
                    div()
                        .absolute()
                        .top(px(28.))
                        .left(px(0.))
                        .min_w(px(160.))
                        .p(px(4.))
                        .bg(rgba(palette.surface_card))
                        .border_1()
                        .border_color(rgba(palette.border_default))
                        .rounded(px(6.))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .children(items)
                        .with_animation(
                            SharedString::from(if menu_open {
                                format!("auto-add-pop-{phase}")
                            } else {
                                format!("auto-add-pop-out-{phase}")
                            }),
                            Animation::new(motion::FAST).with_easing(motion::ease),
                            move |el, delta| {
                                if menu_open {
                                    el.opacity(delta).mt(px(4. * (1.0 - delta)))
                                } else {
                                    el.opacity(1.0 - delta).mt(px(4. * delta))
                                }
                            },
                        ),
                )
                .into_any_element()
            } else {
                div().into_any_element()
            };
            phase_sections.push(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(8.))
                            .mb(px(6.))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(palette.text_primary))
                                    .child(t!(*label_key).to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgba(palette.text_tertiary))
                                    .child(t!(*desc_key).to_string()),
                            ),
                    )
                    .child(empty)
                    .children(step_cards)
                    .child(div().relative().child(add_btn).child(menu))
                    .into_any_element(),
            );
        }
        let pre_failure = self.settings.auto_tasks.pre_on_failure.clone();
        let abort_checked = pre_failure != "continue";
        div()
            .flex()
            .flex_col()
            .px(px(24.))
            .py(px(20.))
            .bg(rgba(palette.surface_card))
            .border_1()
            .border_color(rgba(palette.border_default))
            .rounded(px(12.))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap(px(12.))
                    .mb(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(palette.text_primary))
                                    .child(t!("settings.autoTasks.title").to_string()),
                            )
                            .child(
                                div()
                                    .mt(px(2.))
                                    .text_size(px(12.))
                                    .text_color(rgba(palette.text_tertiary))
                                    .child(t!("settings.autoTasks.subtitle").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .id("auto-save")
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(32.))
                            .px(px(16.))
                            .rounded(px(radius::MD))
                            .bg(rgba(palette.brand))
                            .cursor_pointer()
                            .text_size(px(font::BASE))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgba(0xFFFFFFFF))
                            .hover(|style| style.bg(rgba(palette.brand_dark)))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.save_auto_tasks(cx);
                            }))
                            .child(t!("settings.autoTasks.save").to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .children(phase_sections),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .pt(px(12.))
                    .border_t_1()
                    .border_color(rgba(palette.border_default))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgba(palette.text_secondary))
                            .child(t!("settings.autoTasks.failureLabel").to_string()),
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
            .into_any_element()
    }
}
