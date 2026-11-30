//! 工具输出块与复制按钮：统一等宽文本、空态和复制反馈。

use crate::ui::ds::icon::Icon;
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
    shell: &Shell,
    id: &'static str,
    label: String,
    value: String,
    log: Option<String>,
    cx: &mut Context<Shell>,
) -> AnyElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(spacing::N4))
        .h(px(size::SMALL_BUTTON))
        .px(px(spacing::N8))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .cursor_pointer()
        .text_size(px(font::SM))
        .text_color(rgba(shell.palette.text_secondary))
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
        .child(Icon::new(IconName::Copy).size(px(size::ICON_SM)))
        .child(label)
        .into_any_element()
}

pub(crate) fn output_block(
    shell: &Shell,
    spec: OutputBlock,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let mut content = div()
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
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(shell.palette.text_primary))
                        .child(spec.title),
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
    if spec.separator {
        content = content
            .border_t_1()
            .border_color(rgba(shell.palette.border_default));
    }
    let body = if spec.value.is_empty() {
        div()
            .p(px(spacing::N8))
            .text_size(px(font::SM))
            .text_color(rgba(shell.palette.text_tertiary))
            .child(spec.empty_text)
            .into_any_element()
    } else {
        div()
            .p(px(spacing::N8))
            .rounded(px(radius::SM))
            .bg(rgba(match spec.tone {
                OutputTone::Surface => shell.palette.surface_page,
                OutputTone::Overlay => color::OVERLAY_35,
            }))
            .font_family("Consolas")
            .text_size(px(font::SM))
            .text_color(rgba(shell.palette.text_secondary))
            .child(spec.value)
            .into_any_element()
    };
    content.child(body).into_any_element()
}
