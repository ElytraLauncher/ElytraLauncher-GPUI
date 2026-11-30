//! 标签/分段项：统一选中态、hover 和尺寸。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::surface::{Surface, interactive_card, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

fn tab_base(
    _shell: &Shell,
    id: impl Into<SharedString>,
    active: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let mut tab = selectable_card(id, active, cx)
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .py(px(spacing::N8))
        .rounded(px(radius::MD))
        .cursor_pointer()
        .focusable()
        .tab_stop(true)
        .focus_visible(|style| style.border_color(rgba(Tone::Brand.color(cx))));
    if !active {
        tab = tab.bg(rgba(color::TRANSPARENT));
    }
    tab
}

/// 返回已套好样式的标签容器；调用方继续 `.on_click(...)`。
/// 带图标的标签项。
pub(crate) fn tab_with_icon(
    shell: &Shell,
    id: impl Into<SharedString>,
    icon: IconName,
    label: String,
    active: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let label_tone = if active {
        TextTone::Brand
    } else {
        TextTone::Secondary
    };
    tab_base(shell, id, active, cx)
        .gap(px(spacing::N5))
        .child(Icon::new(icon).size(px(size::ICON_MD)).tone(label_tone))
        .child(
            Text::new(label)
                .size(TextSize::Sm)
                .weight(FontWeight::MEDIUM)
                .tone(label_tone),
        )
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SegmentedStyle {
    /// 浅灰容器 + 白色选中项。
    Boxed,
    /// 每项独立描边。
    Separate,
}

pub(crate) struct SegmentedItem {
    pub label: String,
    pub active: bool,
}

pub(crate) struct SegmentedControl {
    pub id: SharedString,
    pub items: Vec<SegmentedItem>,
    pub style: SegmentedStyle,
    /// 平分宽度（如 host/join 切换）。
    pub fill: bool,
}

pub(crate) fn segmented(
    _shell: &Shell,
    spec: SegmentedControl,
    on_select: impl Fn(usize, &mut Shell, &mut Context<Shell>) + 'static,
    cx: &mut Context<Shell>,
) -> AnyElement {
    use std::rc::Rc;
    let on_select = Rc::new(on_select);
    let items: Vec<AnyElement> = spec
        .items
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            let select = on_select.clone();
            let active = item.active;
            let item_id = SharedString::from(format!("{}-{}", spec.id, index));
            let mut element = match spec.style {
                SegmentedStyle::Boxed => {
                    let mut item = interactive_card(item_id, cx)
                        .border_0()
                        .px(px(spacing::N12))
                        .py(px(spacing::N5))
                        .rounded(px(radius::SM))
                        .cursor_pointer()
                        .child(
                            Text::new(item.label)
                                .size(TextSize::Sm)
                                .weight(FontWeight::MEDIUM)
                                .tone(if active {
                                    TextTone::Brand
                                } else {
                                    TextTone::Secondary
                                }),
                        );
                    if !active {
                        item = item.bg(rgba(color::TRANSPARENT));
                    }
                    item
                }
                SegmentedStyle::Separate => {
                    if active {
                        interactive_card(item_id, cx)
                            .px(px(spacing::N10))
                            .py(px(spacing::N3))
                            .rounded(px(radius::SM))
                            .cursor_pointer()
                            .child(
                                Text::new(item.label)
                                    .size(TextSize::Xs)
                                    .tone(TextTone::Primary),
                            )
                    } else {
                        selectable_card(item_id, false, cx)
                            .px(px(spacing::N10))
                            .py(px(spacing::N3))
                            .rounded(px(radius::SM))
                            .cursor_pointer()
                            .child(
                                Text::new(item.label)
                                    .size(TextSize::Xs)
                                    .tone(TextTone::Tertiary),
                            )
                    }
                }
            };
            if spec.fill {
                element = element.flex_1().text_center();
            }
            element
                .on_click(cx.listener(move |this, _, _, cx| {
                    select(index, this, cx);
                    cx.notify();
                }))
                .into_any_element()
        })
        .collect();
    match spec.style {
        SegmentedStyle::Boxed => Surface::muted()
            .flex()
            .gap(px(spacing::N2))
            .p(px(spacing::N2))
            .rounded(px(radius::MD))
            .children(items)
            .into_any_element(),
        SegmentedStyle::Separate => div()
            .flex()
            .items_center()
            .gap(px(spacing::N4))
            .children(items)
            .into_any_element(),
    }
}
