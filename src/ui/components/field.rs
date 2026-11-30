//! 表单行兼容层：保留旧调用入口，内部使用 `ui::ds::Field`。

use crate::ui::ds::field::{Field as DsField, FieldStyle};
use crate::ui::ds::input::{Input, InputState};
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

pub(crate) fn field_row(_shell: &Shell, spec: FieldRow) -> AnyElement {
    let style = match spec.style {
        FieldRowStyle::Setting => FieldStyle::Setting,
        FieldRowStyle::Download => FieldStyle::Download,
        FieldRowStyle::DownloadDetail => FieldStyle::DownloadDetail,
        FieldRowStyle::Tool => FieldStyle::Tool,
    };
    let mut field = DsField::new(spec.label, spec.control).style(style);
    if let Some(width) = spec.label_width {
        field = field.label_width(width);
    }
    if spec.label_auto {
        field = field.auto_label();
    }
    field.into_any_element()
}

/// 定宽数字输入：工具页大量重复的 `div().w(...).child(Input...)`。
pub(crate) fn number_input(_shell: &Shell, input: &Entity<InputState>, width: f32) -> AnyElement {
    div()
        .w(px(width))
        .child(Input::new(input).h(px(size::INPUT_H)))
        .into_any_element()
}
