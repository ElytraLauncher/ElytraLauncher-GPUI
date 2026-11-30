//! 工具输出块与复制按钮：统一等宽文本、空态和复制反馈。

use crate::ui::ds::divider::Divider;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum OutputTone {
    Surface,
    Overlay,
}

pub(crate) struct OutputBlock {
    pub title: String,
    pub value: String,
    pub empty_text: String,
    pub copy_id: Option<&'static str>,
    pub copy_log: Option<String>,
    pub tone: OutputTone,
    pub separator: bool,
}

impl OutputBlock {
    pub(crate) fn new(
        title: impl Into<String>,
        value: String,
        empty_text: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            value,
            empty_text: empty_text.into(),
            copy_id: None,
            copy_log: None,
            tone: OutputTone::Surface,
            separator: true,
        }
    }

    pub(crate) fn copy(mut self, id: &'static str, log: Option<String>) -> Self {
        self.copy_id = Some(id);
        self.copy_log = log;
        self
    }

    pub(crate) fn overlay(mut self) -> Self {
        self.tone = OutputTone::Overlay;
        self
    }

    pub(crate) fn no_separator(mut self) -> Self {
        self.separator = false;
        self
    }
}

pub(crate) fn copy_button(
    _shell: &Shell,
    id: &'static str,
    label: String,
    value: String,
    log: Option<String>,
    cx: &mut Context<Shell>,
) -> AnyElement {
    div()
        .id(id)
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            if value.is_empty() {
                return;
            }
            cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(value.clone()));
            if let Some(log) = &log {
                this.push_sys_log(log.clone());
            }
            this.show_toast(t!("common.action.copied").to_string(), cx);
            cx.notify();
        }))
        .child(
            Surface::outline()
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .h(px(size::SMALL_BUTTON))
                .px(px(spacing::N8))
                .rounded(px(radius::SM))
                .child(
                    Icon::new(IconName::Copy)
                        .size(px(size::ICON_SM))
                        .tone(TextTone::Secondary),
                )
                .child(
                    Text::new(label)
                        .size(TextSize::Sm)
                        .tone(TextTone::Secondary),
                ),
        )
        .into_any_element()
}

pub(crate) fn output_block(
    shell: &Shell,
    spec: OutputBlock,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let content = div()
        .flex()
        .flex_col()
        .gap(px(spacing::N8))
        .pt(px(if spec.separator { spacing::N10 } else { 0. }))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    Text::new(spec.title)
                        .size(TextSize::Base)
                        .tone(TextTone::Primary)
                        .weight(FontWeight::SEMIBOLD),
                )
                .children(spec.copy_id.map(|id| {
                    copy_button(
                        shell,
                        id,
                        rust_i18n::t!("common.action.copy").to_string(),
                        spec.value.clone(),
                        spec.copy_log.clone(),
                        cx,
                    )
                })),
        );
    let body = if spec.value.is_empty() {
        Text::new(spec.empty_text)
            .size(TextSize::Sm)
            .tone(TextTone::Tertiary)
            .p(px(spacing::N8))
            .into_any_element()
    } else {
        match spec.tone {
            OutputTone::Surface => Surface::page()
                .border_0()
                .rounded(px(radius::SM))
                .p(px(spacing::N8))
                .child(
                    Text::new(spec.value)
                        .size(TextSize::Sm)
                        .tone(TextTone::Secondary)
                        .font_family("Consolas"),
                )
                .into_any_element(),
            OutputTone::Overlay => div()
                .p(px(spacing::N8))
                .rounded(px(radius::SM))
                .bg(rgba(color::OVERLAY_35))
                .child(
                    Text::new(spec.value)
                        .size(TextSize::Sm)
                        .tone(TextTone::Secondary)
                        .font_family("Consolas"),
                )
                .into_any_element(),
        }
    };
    let content = content.child(body);
    let mut block = div().flex().flex_col();
    if spec.separator {
        block = block.child(Divider::horizontal());
    }
    block.child(content).into_any_element()
}
