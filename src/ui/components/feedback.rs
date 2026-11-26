//! 状态反馈：错误/警告横幅、内联状态行和加载行。

use gpui_kit::component::spinner::Spinner;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AlertTone {
    Info,
    Success,
    Warning,
    Danger,
}

fn tone_color(shell: &Shell, tone: AlertTone) -> u32 {
    match tone {
        AlertTone::Info => shell.palette.text_secondary,
        AlertTone::Success => shell.palette.success,
        AlertTone::Warning => shell.palette.warning,
        AlertTone::Danger => shell.palette.danger,
    }
}

fn tone_bg(shell: &Shell, tone: AlertTone) -> u32 {
    match tone {
        AlertTone::Info => shell.palette.surface_hover,
        AlertTone::Success => shell.palette.success & 0xFFFFFF1F,
        AlertTone::Warning => shell.palette.warning_bg,
        AlertTone::Danger => shell.palette.danger_bg,
    }
}

pub(crate) struct Alert {
    pub tone: AlertTone,
    pub message: String,
    pub bordered: bool,
}

impl Alert {
    pub(crate) fn banner(tone: AlertTone, message: impl Into<String>) -> Self {
        Self {
            tone,
            message: message.into(),
            bordered: false,
        }
    }

    pub(crate) fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }
}

pub(crate) fn alert(shell: &Shell, spec: Alert) -> AnyElement {
    let color = tone_color(shell, spec.tone);
    let mut element = div()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .w_full()
        .px(px(spacing::N16))
        .py(px(spacing::N8))
        .bg(rgba(tone_bg(shell, spec.tone)))
        .text_size(px(font::SM))
        .text_color(rgba(color))
        .child(div().flex_1().min_w(px(0.)).child(spec.message));
    if spec.bordered {
        element = element
            .border_b_1()
            .border_color(rgba(shell.palette.border_default));
    }
    element.into_any_element()
}

pub(crate) fn status_line(
    shell: &Shell,
    tone: AlertTone,
    message: String,
    action: Option<AnyElement>,
) -> AnyElement {
    let mut element = div()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .text_size(px(font::SM))
        .text_color(rgba(tone_color(shell, tone)))
        .child(message);
    if let Some(action) = action {
        element = element.child(action);
    }
    element.into_any_element()
}

pub(crate) fn loading_line(shell: &Shell, message: String) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(spacing::N8))
        .py(px(spacing::N32))
        .child(Spinner::new())
        .child(
            div()
                .text_size(px(font::SM))
                .text_color(rgba(shell.palette.text_tertiary))
                .child(message),
        )
        .into_any_element()
}
