//! 资源/列表行：leading + 双行文本 + 尾部文本或 hover 操作。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

pub(crate) type RowClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub(crate) struct ResourceRow {
    pub id: SharedString,
    pub leading: AnyElement,
    pub title: String,
    pub subtitle: Option<String>,
    pub trailing: Option<AnyElement>,
    pub actions: Option<AnyElement>,
    pub tail_width: f32,
    pub bordered: bool,
}

impl ResourceRow {
    pub(crate) fn new(
        id: impl Into<SharedString>,
        leading: AnyElement,
        title: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            leading,
            title: title.into(),
            subtitle: None,
            trailing: None,
            actions: None,
            tail_width: 72.0,
            bordered: false,
        }
    }

    pub(crate) fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub(crate) fn trailing(mut self, trailing: AnyElement) -> Self {
        self.trailing = Some(trailing);
        self
    }

    pub(crate) fn actions(mut self, actions: AnyElement) -> Self {
        self.actions = Some(actions);
        self
    }

    pub(crate) fn tail_width(mut self, width: f32) -> Self {
        self.tail_width = width;
        self
    }

    pub(crate) fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }
}

pub(crate) fn resource_row(
    shell: &Shell,
    spec: ResourceRow,
    on_click: Option<RowClick>,
    cx: &Context<Shell>,
) -> AnyElement {
    let hovered = shell
        .hover_states
        .get(&spec.id)
        .map(|state| state.hovered)
        .unwrap_or(false);
    let mut row = shell
        .hoverable(
            spec.id,
            HoverConfig::new()
                .bg(color::TRANSPARENT, shell.palette.surface_hover)
                .border(shell.palette.border_default, shell.palette.border_strong)
                .radius(radius::MD),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(spacing::N12))
        .p(px(spacing::N12))
        .rounded(px(radius::MD))
        .child(spec.leading)
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(shell.palette.text_primary))
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(spec.title),
                )
                .children(spec.subtitle.map(|subtitle| {
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(shell.palette.text_tertiary))
                        .child(subtitle)
                })),
        );
    let tail = if hovered {
        spec.actions.or(spec.trailing)
    } else {
        spec.trailing.or(spec.actions)
    };
    if let Some(tail) = tail {
        row = row.child(
            div()
                .w(px(spec.tail_width))
                .flex_none()
                .flex()
                .items_center()
                .justify_end()
                .child(tail),
        );
    }
    if spec.bordered {
        row = row
            .border_1()
            .border_color(rgba(shell.palette.border_default));
    }
    if let Some(on_click) = on_click {
        row = row.on_click(on_click);
    }
    row.into_any_element()
}
