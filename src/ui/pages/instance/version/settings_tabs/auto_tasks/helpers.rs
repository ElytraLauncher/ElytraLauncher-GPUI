use super::*;

pub(crate) fn auto_progress_line(
    index: u32,
    total: u32,
    action: &str,
    message: &str,
) -> AnyElement {
    Surface::brand()
        .p(px(spacing::N8))
        .rounded(px(radius::SM))
        .child(
            Text::new(format!(
                "{action} · {message} ({}/{total})",
                index.saturating_add(1)
            ))
            .tone(TextTone::Brand)
            .size(TextSize::Sm),
        )
        .into_any_element()
}

pub(crate) fn auto_task_label(step: &AutoTaskStep) -> String {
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

pub(crate) fn auto_task_readonly_row(shell: &Shell, step: &AutoTaskStep) -> AnyElement {
    let kind = matches!(step.action, AutoTaskAction::Command { .. });
    Surface::outline()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .p(px(spacing::N8))
        .rounded(px(radius::SM))
        .child(badge(
            shell,
            Badge::new(
                if kind {
                    t!("settings.autoTasks.kindCommand").to_string()
                } else {
                    t!("settings.autoTasks.kindBuiltin").to_string()
                },
                BadgeTone::Neutral,
            )
            .style(BadgeStyle::Outline),
        ))
        .child(
            Text::new(auto_task_label(step))
                .tone(TextTone::Primary)
                .size(TextSize::Sm)
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis(),
        )
        .children((!step.enabled).then(|| {
            Text::new(t!("settings.autoTasks.disabled"))
                .tone(TextTone::Tertiary)
                .size(TextSize::Xs)
        }))
        .into_any_element()
}

pub(crate) fn mode_button(
    id: &'static str,
    label: String,
    active: bool,
    cx: &Context<Shell>,
) -> HoverRoot {
    selectable_card(id, active, cx)
        .px(px(spacing::N12))
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .cursor_pointer()
        .on_click(cx.listener(|_, _, _, _| {}))
        .child(
            Text::new(label)
                .tone(if active {
                    TextTone::Brand
                } else {
                    TextTone::Secondary
                })
                .size(TextSize::Sm)
                .weight(FontWeight::MEDIUM),
        )
}

pub(crate) fn auto_phase_slice(tasks: &AutoTasks, phase: usize) -> &[AutoTaskStep] {
    match phase {
        0 => &tasks.pre_launch,
        1 => &tasks.on_crash,
        _ => &tasks.post_exit,
    }
}

pub(crate) fn auto_phase_mut(tasks: &mut AutoTasks, phase: usize) -> &mut Vec<AutoTaskStep> {
    match phase {
        0 => &mut tasks.pre_launch,
        1 => &mut tasks.on_crash,
        _ => &mut tasks.post_exit,
    }
}
