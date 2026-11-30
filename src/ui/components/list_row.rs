//! 资源/列表行：leading + 双行文本 + 尾部文本或 hover 操作。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::ds::surface::{self, Surface};
use crate::ui::ds::text::{Text, TextSize, TextTone};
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
    pub selected: bool,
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
            selected: false,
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

    pub(crate) fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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
    let event_id = spec.id.clone();
    let mut row = surface::hover_row(spec.id, cx)
        .on_hover(cx.listener(move |this, is_hovered: &bool, _, cx| {
            let entry = this.hover_states.entry(event_id.clone()).or_default();
            if entry.hovered != *is_hovered {
                entry.hovered = *is_hovered;
                entry.key += 1;
                cx.notify();
            }
        }))
        .relative()
        .flex()
        .items_center()
        .gap(px(spacing::N12))
        .w_full()
        .min_w(px(0.))
        .overflow_hidden()
        .p(px(spacing::N12))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(rgba(color::TRANSPARENT));
    if spec.selected {
        row = row.child(
            Surface::brand()
                .absolute()
                .inset_0()
                .rounded(px(radius::MD)),
        );
    }
    row = row.child(spec.leading).child(
        div()
            .flex_1()
            .flex_basis(px(0.))
            .w_full()
            .max_w(relative(1.0))
            .min_w(px(0.))
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                Text::new(spec.title)
                    .size(TextSize::Base)
                    .tone(TextTone::Primary)
                    .weight(FontWeight::SEMIBOLD)
                    .w_full()
                    .max_w(relative(1.0))
                    .min_w(px(0.))
                    .overflow_hidden()
                    .truncate(),
            )
            .children(spec.subtitle.map(|subtitle| {
                Text::new(subtitle)
                    .size(TextSize::Sm)
                    .tone(TextTone::Tertiary)
                    .w_full()
                    .max_w(relative(1.0))
                    .min_w(px(0.))
                    .overflow_hidden()
                    .truncate()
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
    if on_click.is_some() {
        row = row.cursor_pointer();
    }
    if let Some(on_click) = on_click {
        row = row.on_click(on_click);
    }
    row.into_any_element()
}
