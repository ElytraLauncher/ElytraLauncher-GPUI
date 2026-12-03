//! 通用状态视图：加载 / 空 / 失败，图标在上、文本在下。
//! 空态与旧占位 helper 共用同一骨架，默认在可用区域内水平、垂直居中。

use gpui_kit::base::StyledExt as _;

use crate::app::Shell;
use gpui_kit::*;

use crate::ui::ds::icon::{Icon, IconName};
use crate::ui::ds::spinner::Spinner;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::{ElytraTheme, font, radius, spacing};

#[derive(Clone, Copy)]
pub(crate) enum StateKind {
    Loading,
    Empty,
    Error,
}

#[derive(IntoElement)]
pub(crate) struct StateView {
    kind: StateKind,
    title: Option<SharedString>,
    detail: Option<SharedString>,
    icon: Option<Option<IconName>>,
    icon_size: Option<f32>,
    min_height: Option<f32>,
    outlined: bool,
    fill: bool,
    style: StyleRefinement,
}

impl StateView {
    fn new(kind: StateKind, title: impl Into<SharedString>) -> Self {
        Self {
            kind,
            title: Some(title.into()),
            detail: None,
            icon: None,
            icon_size: None,
            min_height: None,
            outlined: false,
            fill: true,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn loading(title: impl Into<SharedString>) -> Self {
        Self::new(StateKind::Loading, title)
    }

    pub(crate) fn empty(title: impl Into<SharedString>) -> Self {
        Self::new(StateKind::Empty, title)
    }

    pub(crate) fn error(title: impl Into<SharedString>) -> Self {
        Self::new(StateKind::Error, title)
    }

    pub(crate) fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub(crate) fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(Some(icon));
        self
    }

    pub(crate) fn no_icon(mut self) -> Self {
        self.icon = Some(None);
        self
    }

    pub(crate) fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = Some(size);
        self
    }

    pub(crate) fn min_height(mut self, height: f32) -> Self {
        self.min_height = Some(height);
        self
    }

    pub(crate) fn outline(mut self) -> Self {
        self.outlined = true;
        self
    }

    pub(crate) fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }
}

impl Styled for StateView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for StateView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (default_icon, tone) = match self.kind {
            StateKind::Loading => (IconName::Loader, TextTone::Brand),
            StateKind::Empty => (IconName::Folder, TextTone::Tertiary),
            StateKind::Error => (IconName::CircleAlert, TextTone::Danger),
        };
        let animated_loading = matches!(self.kind, StateKind::Loading) && self.icon.is_none();
        let icon = self.icon.unwrap_or(Some(default_icon));
        let mut view = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(spacing::N6))
            .w_full()
            .py(px(spacing::N20));
        if self.fill {
            view = view.flex_1().min_h(px(0.));
        }
        if let Some(height) = self.min_height {
            view = view.min_h(px(height));
        }
        if self.outlined {
            let palette = ElytraTheme::global(cx).palette;
            view = view
                .p(px(spacing::N24))
                .rounded(px(radius::SM))
                .border_1()
                .border_color(rgba(palette.border_default));
        }
        if let Some(icon) = icon {
            let size = px(self.icon_size.unwrap_or(22.0));
            if animated_loading {
                view = view.child(Spinner::new().size(size).tone(tone));
            } else {
                view = view.child(Icon::new(icon).size(size).tone(tone));
            }
        }
        if let Some(title) = self.title.filter(|title| !title.is_empty()) {
            view = view.child(
                Text::new(title)
                    .size(TextSize::Sm)
                    .weight(FontWeight::MEDIUM)
                    .w_full()
                    .min_w(px(0.))
                    .text_center()
                    .tone(if matches!(self.kind, StateKind::Error) {
                        TextTone::Primary
                    } else {
                        TextTone::Secondary
                    }),
            );
        }
        if let Some(detail) = self.detail {
            view = view.child(
                Text::new(detail)
                    .size(TextSize::Xs)
                    .line_height(font::LH_TIGHT)
                    .w_full()
                    .min_w(px(0.))
                    .text_center()
                    .tone(if matches!(self.kind, StateKind::Error) {
                        TextTone::Danger
                    } else {
                        TextTone::Tertiary
                    }),
            );
        }
        view.refine_style(&self.style)
    }
}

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

pub(crate) fn empty_state(_shell: &Shell, spec: EmptyState) -> AnyElement {
    let EmptyState {
        icon,
        title,
        hint,
        variant,
        min_height,
        icon_size,
        grow,
    } = spec;
    let mut view = match title {
        Some(title) => StateView::empty(title),
        None => StateView::empty("").no_icon(),
    };
    if let Some(hint) = hint {
        view = view.detail(hint);
    }
    if let Some(icon) = icon {
        view = view.icon(icon);
    }
    let default_icon_size = match variant {
        EmptyVariant::Page => 40.0,
        EmptyVariant::Panel => 36.0,
    };
    view = view.icon_size(icon_size.unwrap_or(default_icon_size));
    if variant == EmptyVariant::Panel {
        view = view.outline();
        if let Some(height) = min_height {
            view = view.min_height(height);
        }
    }
    // 旧调用方的 grow 只决定是否占满；状态视图默认居中占满，
    // 显式 grow 仅作为页面级空态的强化。
    view = view.fill(grow || variant == EmptyVariant::Page);
    view.into_any_element()
}

/// 页内弱提示，不占整页。
pub(crate) fn empty_hint(_shell: &Shell, text: String) -> AnyElement {
    Text::new(text)
        .size(TextSize::Sm)
        .tone(TextTone::Tertiary)
        .into_any_element()
}

/// 旧加载行入口：统一收敛到 StateView，保证与空态/错误态同样的居中口径。
pub(crate) fn loading_line(_shell: &Shell, message: String) -> AnyElement {
    StateView::loading(message).fill(false).into_any_element()
}

/// 页面级网络/加载失败：首行标题，次行技术细节，整体居中。
pub(crate) fn error_state(_shell: &Shell, message: impl Into<String>) -> AnyElement {
    let message = message.into();
    let (title, detail) = match message.split_once('\n') {
        Some((title, detail)) => (title.trim(), detail.trim()),
        None => (message.trim(), ""),
    };
    let mut view = StateView::error(title.to_string()).fill(true);
    if !detail.is_empty() {
        view = view.detail(detail.to_string());
    }
    view.into_any_element()
}
