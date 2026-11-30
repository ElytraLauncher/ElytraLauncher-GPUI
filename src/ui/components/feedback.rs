//! 状态反馈：错误/警告横幅、内联状态行和加载行。

use crate::ui::ds::divider::Divider;
use crate::ui::ds::spinner::Spinner;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AlertTone {
    Info,
    Warning,
    Danger,
}

fn text_tone(tone: AlertTone) -> TextTone {
    match tone {
        AlertTone::Info => TextTone::Secondary,
        AlertTone::Warning => TextTone::Warning,
        AlertTone::Danger => TextTone::Danger,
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

pub(crate) fn alert(_shell: &Shell, spec: Alert) -> AnyElement {
    let tone = text_tone(spec.tone);
    let mut element = match spec.tone {
        AlertTone::Info | AlertTone::Danger => Surface::muted(),
        AlertTone::Warning => Surface::warning(),
    }
    .flex()
    .items_center()
    .gap(px(spacing::N8))
    .w_full()
    .px(px(spacing::N16))
    .py(px(spacing::N8))
    .rounded(px(0.))
    .border_0()
    .child(
        div()
            .flex_1()
            .min_w(px(0.))
            .child(Text::new(spec.message).size(TextSize::Sm).tone(tone)),
    );
    if spec.bordered {
        element = element.relative().child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(1.))
                .child(Divider::horizontal()),
        );
    }
    element.into_any_element()
}

pub(crate) fn status_line(
    _shell: &Shell,
    tone: AlertTone,
    message: String,
    action: Option<AnyElement>,
) -> AnyElement {
    let mut element = div()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .child(Text::new(message).size(TextSize::Sm).tone(text_tone(tone)));
    if let Some(action) = action {
        element = element.child(action);
    }
    element.into_any_element()
}

pub(crate) fn loading_line(_shell: &Shell, message: String) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(spacing::N8))
        .py(px(spacing::N32))
        .child(Spinner::new())
        .child(
            Text::new(message)
                .size(TextSize::Sm)
                .tone(TextTone::Tertiary),
        )
        .into_any_element()
}
