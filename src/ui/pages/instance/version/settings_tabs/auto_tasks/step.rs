use super::*;

impl Shell {
    pub(crate) fn auto_task_step_row(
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
            if let Some(step) = auto_phase_mut(&mut this.instance.auto_draft, phase).get_mut(index)
            {
                step.enabled = !step.enabled;
                this.instance.auto_saved = false;
            }
            cx.notify();
        }));
        let mut card = Surface::card()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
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
                            BadgeTone::Neutral,
                        )
                        .style(BadgeStyle::Outline),
                    ))
                    .child(
                        Text::new(label)
                            .tone(TextTone::Primary)
                            .size(TextSize::Sm)
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .text_ellipsis(),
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
            && let Some(command) = self.instance.auto_cmd_inputs.get(&(phase, index))
        {
            let mut row = div().flex().items_center().gap(px(spacing::N8)).child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(Input::new(command).h(px(size::INPUT_H_MD))),
            );
            if let Some(timeout) = self.instance.auto_timeout_inputs.get(&(phase, index)) {
                row = row.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N4))
                        .child(
                            Text::new(t!("settings.autoTasks.timeout"))
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Sm),
                        )
                        .child(
                            div()
                                .w(px(size::COMPACT_INPUT_W))
                                .child(Input::new(timeout).h(px(size::INPUT_H_SM))),
                        )
                        .child(
                            Text::new(t!("settings.autoTasks.seconds"))
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Sm),
                        ),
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
            let worlds = self.instance.auto_worlds.clone();
            let pick = action_button(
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
                        Text::new(t!("settings.autoTasks.noWorlds"))
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Sm),
                    );
                }
                editor = editor.child(world_rows);
            }
            if let Some(input) = self.instance.auto_keep_inputs.get(&(phase, index)) {
                editor = editor.child(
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
                            div()
                                .w(px(size::COMPACT_INPUT_W))
                                .child(controls::text_field_sized(self, input, size::INPUT_H_SM)),
                        )
                        .child(
                            Text::new(t!("settings.autoTasks.copies"))
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Sm),
                        ),
                );
            }
            card = card.child(editor);
        }
        card.into_any_element()
    }
}
