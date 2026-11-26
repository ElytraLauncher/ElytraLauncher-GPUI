//! 标签/分段项：统一选中态、hover 和尺寸。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

fn tab_base(
    shell: &Shell,
    id: impl Into<SharedString>,
    active: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    shell
        .hoverable(
            id,
            HoverConfig::new()
                .bg(
                    if active {
                        shell.palette.brand_bg
                    } else {
                        color::TRANSPARENT
                    },
                    shell.palette.surface_hover,
                )
                .border(
                    if active {
                        shell.palette.brand
                    } else {
                        shell.palette.border_default
                    },
                    shell.palette.brand,
                )
                .fg(
                    if active {
                        shell.palette.brand
                    } else {
                        shell.palette.text_secondary
                    },
                    shell.palette.brand,
                )
                .radius(radius::MD),
            cx,
        )
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .py(px(spacing::N8))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(if active {
            rgba(shell.palette.brand)
        } else {
            rgba(shell.palette.border_default)
        })
        .cursor_pointer()
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .focusable()
        .tab_stop(true)
        .focus_visible(|style| style.border_color(rgba(shell.palette.brand)))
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
    tab_base(shell, id, active, cx)
        .gap(px(spacing::N5))
        .child(Icon::new(icon).size(px(size::ICON_MD)))
        .child(label)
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
    shell: &Shell,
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
            let mut element = match spec.style {
                SegmentedStyle::Boxed => shell
                    .hoverable(
                        SharedString::from(format!("{}-{}", spec.id, index)),
                        HoverConfig::new()
                            .bg(
                                if active {
                                    shell.palette.surface_card
                                } else {
                                    color::TRANSPARENT
                                },
                                shell.palette.surface_hover,
                            )
                            .radius(radius::SM),
                        cx,
                    )
                    .px(px(spacing::N12))
                    .py(px(spacing::N5))
                    .rounded(px(radius::SM))
                    .bg(rgba(if active {
                        shell.palette.surface_card
                    } else {
                        color::TRANSPARENT
                    }))
                    .cursor_pointer()
                    .text_size(px(font::SM))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(if active {
                        shell.palette.brand
                    } else {
                        shell.palette.text_secondary
                    })),
                SegmentedStyle::Separate => shell
                    .hoverable(
                        SharedString::from(format!("{}-{}", spec.id, index)),
                        HoverConfig::new()
                            .border(
                                if active {
                                    shell.palette.border_strong
                                } else {
                                    shell.palette.border_default
                                },
                                shell.palette.brand,
                            )
                            .radius(radius::SM),
                        cx,
                    )
                    .px(px(spacing::N10))
                    .py(px(spacing::N3))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(if active {
                        shell.palette.border_strong
                    } else {
                        shell.palette.border_default
                    }))
                    .bg(rgba(if active {
                        shell.palette.surface_card
                    } else {
                        shell.palette.surface_hover
                    }))
                    .cursor_pointer()
                    .text_size(px(font::XS))
                    .text_color(rgba(if active {
                        shell.palette.text_primary
                    } else {
                        shell.palette.text_tertiary
                    })),
            };
            if spec.fill {
                element = element.flex_1().text_center();
            }
            element
                .on_click(cx.listener(move |this, _, _, cx| {
                    select(index, this, cx);
                    cx.notify();
                }))
                .child(item.label)
                .into_any_element()
        })
        .collect();
    match spec.style {
        SegmentedStyle::Boxed => div()
            .flex()
            .gap(px(spacing::N2))
            .p(px(spacing::N2))
            .rounded(px(radius::MD))
            .bg(rgba(shell.palette.surface_hover))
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
