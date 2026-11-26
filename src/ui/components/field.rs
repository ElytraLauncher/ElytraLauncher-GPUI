//! 表单行：统一标签宽度、控件伸缩和不同页面密度。

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldRowStyle {
    /// 设置页：常规标签 + 自适应控件。
    Setting,
    /// 下载设置：强调标签。
    Download,
    /// 下载设置详情：弱标签、紧凑行。
    DownloadDetail,
    /// 工具页：紧凑、允许换行。
    Tool,
}

pub(crate) struct FieldRow {
    pub label: String,
    pub control: AnyElement,
    pub style: FieldRowStyle,
    pub label_width: Option<f32>,
    pub label_auto: bool,
}

impl FieldRow {
    pub(crate) fn new(label: impl Into<String>, control: AnyElement) -> Self {
        Self {
            label: label.into(),
            control,
            style: FieldRowStyle::Setting,
            label_width: None,
            label_auto: false,
        }
    }

    pub(crate) fn tool(label: impl Into<String>, control: AnyElement) -> Self {
        Self {
            label: label.into(),
            control,
            style: FieldRowStyle::Tool,
            label_width: None,
            label_auto: false,
        }
    }

    pub(crate) fn style(mut self, style: FieldRowStyle) -> Self {
        self.style = style;
        self
    }

    pub(crate) fn label_width(mut self, width: f32) -> Self {
        self.label_width = Some(width);
        self
    }

    /// 标签按文本自然宽度收窄，控件紧贴标签；用于搜索栏这类“标签 + 控件是一个整体”的布局。
    pub(crate) fn auto_label(mut self) -> Self {
        self.label_auto = true;
        self
    }
}

pub(crate) fn field_row(shell: &Shell, spec: FieldRow) -> AnyElement {
    let (width, label_size, label_weight, label_color, gap, row_padding) = match spec.style {
        FieldRowStyle::Setting => (
            spec.label_width.unwrap_or(size::FORM_LABEL_W),
            font::BASE,
            FontWeight::NORMAL,
            shell.palette.text_secondary,
            spacing::N12,
            (0., 0.),
        ),
        FieldRowStyle::Download => (
            spec.label_width.unwrap_or(size::LABEL_W),
            font::MD,
            FontWeight::SEMIBOLD,
            shell.palette.text_primary,
            spacing::N14,
            (0., spacing::N9),
        ),
        FieldRowStyle::DownloadDetail => (
            spec.label_width.unwrap_or(size::LABEL_W_SM),
            font::BASE,
            FontWeight::NORMAL,
            shell.palette.text_secondary,
            spacing::N14,
            (0., spacing::N6),
        ),
        FieldRowStyle::Tool => (
            spec.label_width.unwrap_or(80.),
            font::BASE,
            FontWeight::NORMAL,
            shell.palette.text_secondary,
            spacing::N8,
            (0., 0.),
        ),
    };
    let label = div()
        .flex_none()
        .text_size(px(label_size))
        .font_weight(label_weight)
        .text_color(rgba(label_color))
        .child(spec.label);
    let label = if spec.label_auto {
        label
    } else {
        label.w(px(width))
    };
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(gap))
        .py(px(row_padding.1))
        .child(label)
        .child(div().flex_1().min_w(px(0.)).child(spec.control));
    if spec.style == FieldRowStyle::Tool {
        row = row.mb(px(spacing::N8)).flex_wrap();
    } else {
        row = row.min_h(px(32.));
    }
    row.into_any_element()
}

/// 定宽数字输入：工具页大量重复的 `div().w(...).child(Input...)`。
pub(crate) fn number_input(_shell: &Shell, input: &Entity<InputState>, width: f32) -> AnyElement {
    div()
        .w(px(width))
        .child(Input::new(input).h(px(size::INPUT_H)))
        .into_any_element()
}
