use super::*;

pub(crate) fn progress_box(
    _shell: &Shell,
    task: &ToolDlSnapshot,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let status = task.status;
    let (icon, tone) = status_visual(status);
    let percent = if task.total > 0 {
        (task.downloaded as f64 / task.total as f64 * 100.0).clamp(0.0, 100.0) as f32
    } else {
        0.0
    };
    let bar_tone = match status {
        ToolDlStatus::Done => ProgressTone::Success,
        ToolDlStatus::Error | ToolDlStatus::Cancelled => ProgressTone::Danger,
        _ => ProgressTone::Brand,
    };
    let mut box_el = Surface::page()
        .flex()
        .flex_col()
        .gap(px(spacing::N8))
        .p(px(spacing::N12))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .child(Icon::new(icon).size(px(size::ICON_SM)).tone(tone))
                .child(
                    Text::new(status_label(status))
                        .tone(tone)
                        .size(TextSize::Sm)
                        .weight(FontWeight::MEDIUM),
                )
                .child(div().flex_1())
                .children((task.total > 0).then(|| {
                    Text::new(format!("{}%", percent.floor() as u32))
                        .tone(TextTone::Secondary)
                        .size(TextSize::Xs)
                })),
        )
        .children(
            (task.total > 0).then(|| ProgressBar::new("upd-progress", percent, 6.0).tone(bar_tone)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N10))
                .child(
                    Text::new(if task.total > 0 {
                        format!("{} / {}", fmt_size(task.downloaded), fmt_size(task.total))
                    } else {
                        fmt_size(task.downloaded)
                    })
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs),
                )
                .children((task.speed > 0).then(|| {
                    Text::new(format!("{}/s", fmt_size(task.speed)))
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs)
                }))
                .children(eta_text(task).map(|eta| {
                    Text::new(t!("settings.about.updateDialog.eta", eta = eta).to_string())
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs)
                })),
        );

    if status == ToolDlStatus::Error
        && let Some(error) = task.error.as_ref()
    {
        box_el = box_el.child(
            Surface::muted()
                .flex()
                .items_start()
                .gap(px(spacing::N6))
                .p(px(spacing::N8))
                .border_color(rgba(Tone::Danger.color(cx)))
                .child(
                    Icon::new(IconName::CircleAlert)
                        .size(px(size::ICON_SM))
                        .tone(TextTone::Danger),
                )
                .child(
                    Text::new(format_error_full(error))
                        .tone(TextTone::Danger)
                        .size(TextSize::Xs)
                        .line_height(font::LH_NORMAL),
                ),
        );
    }

    let mut actions = div().flex().items_center().gap(px(spacing::N6));
    if status == ToolDlStatus::Downloading {
        actions = actions.child(task_button(
            "upd-pause",
            IconName::Pause,
            t!("settings.about.updateDialog.pause").to_string(),
            ButtonTone::Secondary,
            cx,
            |this, cx| this.pause_update_download(cx),
        ));
    }
    if status == ToolDlStatus::Paused {
        actions = actions.child(task_button(
            "upd-resume",
            IconName::Play,
            t!("settings.about.updateDialog.resume").to_string(),
            ButtonTone::Primary,
            cx,
            |this, cx| this.resume_update_download(cx),
        ));
    }
    if status == ToolDlStatus::Error {
        actions = actions.child(task_button(
            "upd-retry",
            IconName::RotateCcw,
            t!("common.action.retry").to_string(),
            ButtonTone::Primary,
            cx,
            |this, cx| this.resume_update_download(cx),
        ));
    }
    if matches!(
        status,
        ToolDlStatus::Queued
            | ToolDlStatus::Downloading
            | ToolDlStatus::Paused
            | ToolDlStatus::Error
    ) {
        actions = actions.child(task_button(
            "upd-cancel",
            IconName::X,
            t!("settings.about.updateDialog.cancel").to_string(),
            ButtonTone::Secondary,
            cx,
            |this, cx| this.cancel_update_download(cx),
        ));
    }
    if status == ToolDlStatus::Done {
        actions = actions.child(task_button(
            "upd-open-folder",
            IconName::FolderOpen,
            t!("settings.about.updateDialog.openFolder").to_string(),
            ButtonTone::Secondary,
            cx,
            |this, cx| this.open_update_download_folder(cx),
        ));
    }
    box_el = box_el.child(actions);
    box_el.into_any_element()
}

pub(crate) fn task_button(
    id: &'static str,
    icon: IconName,
    label: String,
    tone: ButtonTone,
    cx: &mut Context<Shell>,
    handler: impl Fn(&mut Shell, &mut Context<Shell>) + 'static,
) -> AnyElement {
    action_button(id, Some(icon), label, tone, ButtonSize::Sm, false, cx)
        .activate(cx, move |this, _, cx| handler(this, cx))
        .into_any_element()
}

pub(crate) fn status_visual(status: ToolDlStatus) -> (IconName, TextTone) {
    match status {
        ToolDlStatus::Queued => (IconName::Clock, TextTone::Secondary),
        ToolDlStatus::Downloading => (IconName::Download, TextTone::Brand),
        ToolDlStatus::Paused => (IconName::Pause, TextTone::Warning),
        ToolDlStatus::Done => (IconName::CircleCheck, TextTone::Success),
        ToolDlStatus::Error => (IconName::CircleAlert, TextTone::Danger),
        ToolDlStatus::Cancelled => (IconName::X, TextTone::Tertiary),
    }
}

pub(crate) fn status_label(status: ToolDlStatus) -> String {
    let key = match status {
        ToolDlStatus::Queued => "settings.about.updateDialog.queued",
        ToolDlStatus::Downloading => "settings.about.updateDialog.downloading",
        ToolDlStatus::Paused => "settings.about.updateDialog.paused",
        ToolDlStatus::Done => "settings.about.updateDialog.done",
        ToolDlStatus::Error => "settings.about.updateDialog.failed",
        ToolDlStatus::Cancelled => "common.action.cancel",
    };
    t!(key).to_string()
}

pub(crate) fn platform_label(value: &str) -> String {
    let key = match value {
        "windows" => "settings.about.updateDialog.platform.windows",
        "macos" => "settings.about.updateDialog.platform.macos",
        "linux" => "settings.about.updateDialog.platform.linux",
        _ => "settings.about.updateDialog.platform.other",
    };
    t!(key).to_string()
}

pub(crate) fn arch_label(value: &str) -> String {
    let key = match value {
        "x64" => "settings.about.updateDialog.arch.x64",
        "arm64" => "settings.about.updateDialog.arch.arm64",
        "universal" => "settings.about.updateDialog.arch.universal",
        "x86" => "settings.about.updateDialog.arch.x86",
        _ => "settings.about.updateDialog.arch.other",
    };
    t!(key).to_string()
}

pub(crate) fn kind_label(value: &str) -> String {
    let key = match value {
        "setup" => "settings.about.updateDialog.kind.setup",
        "msi" => "settings.about.updateDialog.kind.msi",
        "portable" => "settings.about.updateDialog.kind.portable",
        "dmg" => "settings.about.updateDialog.kind.dmg",
        "appimage" => "settings.about.updateDialog.kind.appimage",
        "deb" => "settings.about.updateDialog.kind.deb",
        "rpm" => "settings.about.updateDialog.kind.rpm",
        "archive" => "settings.about.updateDialog.kind.archive",
        "zip" => "settings.about.updateDialog.kind.zip",
        _ => "settings.about.updateDialog.kind.other",
    };
    t!(key).to_string()
}

pub(crate) fn eta_text(task: &ToolDlSnapshot) -> Option<String> {
    if task.status != ToolDlStatus::Downloading || task.total == 0 || task.speed < 1024 {
        return None;
    }
    let remain = task.total.saturating_sub(task.downloaded);
    if remain == 0 {
        return None;
    }
    let seconds = remain.div_ceil(task.speed);
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;
    Some(if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    })
}
