//! 表单行：标签宽度、控件伸缩和行密度由设计系统统一。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::ds::input::{Input, InputState};
use crate::ui::theme::{ElytraTheme, font, size, spacing};

const FIELD_ROW_MIN_H: f32 = 32.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldStyle {
    Setting,
    Download,
    DownloadDetail,
    Tool,
}

#[derive(IntoElement)]
pub(crate) struct Field {
    label: SharedString,
    control: AnyElement,
    style: FieldStyle,
    label_width: Option<f32>,
    label_auto: bool,
}

impl Field {
    pub(crate) fn new(label: impl Into<SharedString>, control: impl IntoElement) -> Self {
        Self {
            label: label.into(),
            control: control.into_any_element(),
            style: FieldStyle::Setting,
            label_width: None,
            label_auto: false,
        }
    }

    pub(crate) fn style(mut self, style: FieldStyle) -> Self {
        self.style = style;
        self
    }

    pub(crate) fn label_width(mut self, width: f32) -> Self {
        self.label_width = Some(width);
        self
    }

    pub(crate) fn auto_label(mut self) -> Self {
        self.label_auto = true;
        self
    }
}

impl RenderOnce for Field {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let (width, label_size, label_weight, label_color, gap, row_padding) = match self.style {
            FieldStyle::Setting => (
                self.label_width.unwrap_or(size::FORM_LABEL_W),
                font::BASE,
                FontWeight::NORMAL,
                palette.text_secondary,
                spacing::N12,
                (0., 0.),
            ),
            FieldStyle::Download => (
                self.label_width.unwrap_or(size::LABEL_W),
                font::MD,
                FontWeight::SEMIBOLD,
                palette.text_primary,
                spacing::N14,
                (0., spacing::N9),
            ),
            FieldStyle::DownloadDetail => (
                self.label_width.unwrap_or(size::LABEL_W_SM),
                font::BASE,
                FontWeight::NORMAL,
                palette.text_secondary,
                spacing::N14,
                (0., spacing::N6),
            ),
            FieldStyle::Tool => (
                self.label_width.unwrap_or(80.),
                font::BASE,
                FontWeight::NORMAL,
                palette.text_secondary,
                spacing::N8,
                (0., 0.),
            ),
        };

        let label = div()
            .flex_none()
            .text_size(px(label_size))
            .font_weight(label_weight)
            .text_color(rgba(label_color))
            .child(self.label);
        let label = if self.label_auto {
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
            .child(div().flex_1().min_w(px(0.)).child(self.control));

        if self.style == FieldStyle::Tool {
            row = row.mb(px(spacing::N8)).flex_wrap();
        } else {
            row = row.min_h(px(FIELD_ROW_MIN_H));
        }
        row
    }
}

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

    /// 标签按文本自然宽度收窄，控件紧贴标签。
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
    let mut field = Field::new(spec.label, spec.control).style(style);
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
