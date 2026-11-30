//! 表单行：标签宽度、控件伸缩和行密度由设计系统统一。

use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, font, size, spacing};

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
            row = row.min_h(px(32.));
        }
        row
    }
}
