//! 空状态：页面中心、面板占位与内联提示统一骨架。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EmptyVariant {
    /// 页面级居中空态，不画边框。
    Page,
    /// 面板内占位，可选边框与最小高度。
    Panel,
}

pub(crate) struct EmptyState {
    pub icon: Option<IconName>,
    pub title: Option<String>,
    pub hint: Option<String>,
    pub variant: EmptyVariant,
    pub min_height: Option<f32>,
    pub icon_size: Option<f32>,
    pub grow: bool,
}

impl EmptyState {
    pub(crate) fn page(title: impl Into<String>) -> Self {
        Self {
            icon: None,
            title: Some(title.into()),
            hint: None,
            variant: EmptyVariant::Page,
            min_height: None,
            icon_size: None,
            grow: false,
        }
    }

    pub(crate) fn panel(title: impl Into<String>, min_height: f32) -> Self {
        Self {
            icon: None,
            title: Some(title.into()),
            hint: None,
            variant: EmptyVariant::Panel,
            min_height: Some(min_height),
            icon_size: None,
            grow: false,
        }
    }

    pub(crate) fn text(hint: impl Into<String>) -> Self {
        Self {
            icon: None,
            title: None,
            hint: Some(hint.into()),
            variant: EmptyVariant::Page,
            min_height: None,
            icon_size: None,
            grow: false,
        }
    }

    pub(crate) fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub(crate) fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub(crate) fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = Some(size);
        self
    }

    pub(crate) fn grow(mut self) -> Self {
        self.grow = true;
        self
    }
}

pub(crate) fn empty_state(shell: &Shell, spec: EmptyState) -> AnyElement {
    let icon_size = spec.icon_size.unwrap_or(match spec.variant {
        EmptyVariant::Page => 40.0,
        EmptyVariant::Panel => 36.0,
    });
    let mut root = div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(spacing::N8));
    if spec.grow {
        root = root.flex_1().min_h(px(0.));
    }
    match spec.variant {
        EmptyVariant::Page => {
            root = root.py(px(spacing::N32));
        }
        EmptyVariant::Panel => {
            root = root
                .p(px(spacing::N24))
                .min_h(px(spec.min_height.unwrap_or(120.)))
                .rounded(px(radius::SM))
                .border_1()
                .border_color(rgba(shell.palette.border_default));
        }
    }
    if let Some(icon) = spec.icon {
        root = root.child(
            Icon::new(icon)
                .size(px(icon_size))
                .text_color(rgba(shell.palette.text_tertiary)),
        );
    }
    if let Some(title) = spec.title {
        root = root.child(
            div()
                .text_size(px(font::MD))
                .text_color(rgba(shell.palette.text_secondary))
                .text_align(TextAlign::Center)
                .child(title),
        );
    }
    if let Some(hint) = spec.hint {
        root = root.child(
            div()
                .text_size(px(font::SM))
                .line_height(relative(font::LH_NORMAL))
                .text_color(rgba(shell.palette.text_tertiary))
                .text_align(TextAlign::Center)
                .child(hint),
        );
    }
    root.into_any_element()
}

/// 页内弱提示，不占整页。
pub(crate) fn empty_hint(shell: &Shell, text: String) -> AnyElement {
    div()
        .text_size(px(font::SM))
        .text_color(rgba(shell.palette.text_tertiary))
        .child(text)
        .into_any_element()
}
