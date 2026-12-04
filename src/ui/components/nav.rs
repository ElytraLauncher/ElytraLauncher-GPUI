//! 侧栏导航项：图标 + 标题，可选描述、徽标和尾部操作。

use crate::ui::ds::hover::{self, HoverRoot};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::surface::{Surface, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::{StatusDot, Tone};
use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

const ALERT_DOT_TOP: f32 = -4.0;
const ALERT_DOT_RIGHT: f32 = -7.0;

/// 导航项右上角更新红点；绝对定位，不参与内容排版。
pub(crate) fn nav_alert_dot(_shell: &Shell) -> AnyElement {
    div()
        .absolute()
        .top(px(ALERT_DOT_TOP))
        .right(px(ALERT_DOT_RIGHT))
        .size(px(size::STATUS_DOT))
        .child(StatusDot::new(Tone::Danger, size::STATUS_DOT))
        .into_any_element()
}

pub(crate) struct NavItemSpec {
    pub id: SharedString,
    pub icon: IconName,
    pub label: String,
    pub desc: Option<String>,
    pub trailing: Option<AnyElement>,
    pub dot: bool,
    pub active: bool,
}

impl NavItemSpec {
    pub(crate) fn new(
        id: impl Into<SharedString>,
        icon: IconName,
        label: String,
        active: bool,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label,
            desc: None,
            trailing: None,
            dot: false,
            active,
        }
    }

    pub(crate) fn desc(mut self, desc: impl Into<String>) -> Self {
        self.desc = Some(desc.into());
        self
    }

    pub(crate) fn trailing(mut self, trailing: AnyElement) -> Self {
        self.trailing = Some(trailing);
        self
    }

    pub(crate) fn dot(mut self) -> Self {
        self.dot = true;
        self
    }
}

pub(crate) fn nav_item_spec(shell: &Shell, spec: NavItemSpec, cx: &Context<Shell>) -> HoverRoot {
    let has_desc = spec.desc.is_some();
    let hover_id = spec.id.clone();
    let (hovered, _) = hover::status(hover_id.clone(), cx);
    let brand = spec.active || hovered;
    let mut item = selectable_card(hover_id.clone(), spec.active, cx)
        .border_0()
        .flex()
        .items_center()
        .gap(px(if has_desc { spacing::N10 } else { spacing::N8 }))
        .px(px(if has_desc { spacing::N10 } else { spacing::N12 }))
        .py(px(spacing::N8))
        .cursor_pointer()
        .focusable()
        .tab_stop(true)
        .focus_visible(|style| style.border_color(rgba(Tone::Brand.color(cx))))
        .child(Icon::new(spec.icon).size(px(size::ICON_MD)).tone(if brand {
            TextTone::Brand
        } else {
            TextTone::Tertiary
        }));
    if !spec.active {
        item = item.bg(rgba(color::TRANSPARENT));
    }
    if let Some(desc) = spec.desc {
        item = item.child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .gap(px(spacing::N2))
                .child({
                    let mut label = div().relative().child(
                        Text::new(spec.label)
                            .size(TextSize::Base)
                            .weight(FontWeight::MEDIUM)
                            .tone(if brand {
                                TextTone::Brand
                            } else {
                                TextTone::Primary
                            }),
                    );
                    if spec.dot {
                        label = label.child(nav_alert_dot(shell));
                    }
                    label
                })
                .child(
                    Text::new(desc)
                        .size(TextSize::Xs)
                        .line_height(font::LH_TIGHT)
                        .tone(TextTone::Tertiary)
                        .overflow_hidden()
                        .text_ellipsis(),
                ),
        );
    } else {
        let mut label = div().relative().child(
            Text::new(spec.label)
                .size(TextSize::Sm)
                .weight(FontWeight::MEDIUM)
                .tone(if brand {
                    TextTone::Brand
                } else {
                    TextTone::Secondary
                }),
        );
        if spec.dot {
            label = label.child(nav_alert_dot(shell));
        }
        item = item.child(label);
    }
    if let Some(trailing) = spec.trailing {
        item = item.child(trailing);
    }
    item
}

pub(crate) struct NavColumn {
    pub width: f32,
    pub min_width: Option<f32>,
    pub padding_x: f32,
    pub padding_y: f32,
    pub scroll: bool,
    pub children: Vec<AnyElement>,
}

pub(crate) fn nav_column(shell: &Shell, spec: NavColumn) -> AnyElement {
    let backdrop = Surface::card()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .rounded_bl(shell.theme.window_corners.bottom_left)
        .border_r_1();
    let surface = Surface::card()
        .flex()
        .flex_col()
        .gap(px(spacing::N2))
        .w_full()
        .min_h_full()
        .flex_none()
        .rounded(px(0.))
        .border_0()
        .bg(rgba(color::TRANSPARENT))
        .px(px(spec.padding_x))
        .py(px(spec.padding_y))
        .children(spec.children);
    let min_width = spec.min_width.unwrap_or(size::DETAIL_NAV_MIN_W);
    let width = (shell.viewport_width * size::DETAIL_NAV_RATIO).clamp(min_width, spec.width);
    let column = div()
        .relative()
        .w(px(width))
        .flex_none()
        .h_full()
        .flex_none()
        .flex()
        .flex_col()
        .min_h(px(0.));
    if spec.scroll {
        column
            .child(backdrop)
            .child(
                div()
                    .h_full()
                    .w_full()
                    .overflow_y_scrollbar()
                    .child(surface),
            )
            .into_any_element()
    } else {
        column.child(backdrop).child(surface).into_any_element()
    }
}
