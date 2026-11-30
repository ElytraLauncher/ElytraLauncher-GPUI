//! 通用状态视图：加载 / 空 / 失败，图标在上、文本在下。

use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::ds::icon::IconName;

use crate::ui::ds::icon::Icon;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::{font, spacing};

#[derive(Clone, Copy)]
pub(crate) enum StateKind {
    Loading,
    Empty,
    Error,
}

#[derive(IntoElement)]
pub(crate) struct StateView {
    kind: StateKind,
    title: SharedString,
    detail: Option<SharedString>,
    style: StyleRefinement,
}

impl StateView {
    fn new(kind: StateKind, title: impl Into<SharedString>) -> Self {
        Self {
            kind,
            title: title.into(),
            detail: None,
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
}

impl Styled for StateView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for StateView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (icon, tone) = match self.kind {
            StateKind::Loading => (IconName::LoaderCircle, TextTone::Brand),
            StateKind::Empty => (IconName::Folder, TextTone::Tertiary),
            StateKind::Error => (IconName::CircleAlert, TextTone::Danger),
        };
        let mut view = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(spacing::N6))
            .py(px(spacing::N20))
            .child(Icon::new(icon).size(px(22.0)).tone(tone))
            .child(
                Text::new(self.title)
                    .size(TextSize::Sm)
                    .weight(FontWeight::MEDIUM)
                    .tone(if matches!(self.kind, StateKind::Error) {
                        TextTone::Primary
                    } else {
                        TextTone::Secondary
                    }),
            );
        if let Some(detail) = self.detail {
            view = view.child(
                Text::new(detail)
                    .size(TextSize::Xs)
                    .line_height(font::LH_TIGHT)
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
