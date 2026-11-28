//! 侧栏导航项：图标 + 标题，可选描述、徽标和尾部操作。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

/// 导航项右上角更新红点；绝对定位，不参与内容排版。
pub(crate) fn nav_alert_dot(shell: &Shell) -> AnyElement {
    div()
        .absolute()
        .top(px(-4.))
        .right(px(-7.))
        .size(px(8.))
        .rounded_full()
        .bg(rgba(shell.palette.danger))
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

pub(crate) fn nav_item_spec(
    shell: &Shell,
    spec: NavItemSpec,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    let has_desc = spec.desc.is_some();
    let mut item = shell
        .hoverable(
            spec.id,
            HoverConfig::new()
                .bg(
                    if spec.active {
                        shell.palette.brand_bg
                    } else {
                        color::TRANSPARENT
                    },
                    shell.palette.surface_hover,
                )
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(if has_desc { spacing::N10 } else { spacing::N8 }))
        .px(px(if has_desc { spacing::N10 } else { spacing::N12 }))
        .py(px(spacing::N8))
        .rounded(px(radius::SM))
        .cursor_pointer()
        .focusable()
        .tab_stop(true)
        .focus_visible(|style| style.border_color(rgba(shell.palette.brand)))
        .child(
            Icon::new(spec.icon)
                .size(px(size::ICON_MD))
                .text_color(rgba(if spec.active {
                    shell.palette.brand
                } else {
                    shell.palette.text_tertiary
                })),
        );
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
                        div()
                            .text_size(px(font::BASE))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgba(if spec.active {
                                shell.palette.brand
                            } else {
                                shell.palette.text_primary
                            }))
                            .child(spec.label),
                    );
                    if spec.dot {
                        label = label.child(nav_alert_dot(shell));
                    }
                    label
                })
                .child(
                    div()
                        .overflow_hidden()
                        .truncate()
                        .text_size(px(font::XS))
                        .line_height(relative(font::LH_TIGHT))
                        .text_color(rgba(shell.palette.text_tertiary))
                        .child(desc),
                ),
        );
    } else {
        let mut label = div().relative().child(spec.label);
        if spec.dot {
            label = label.child(nav_alert_dot(shell));
        }
        item = item
            .text_size(px(font::SM))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgba(if spec.active {
                shell.palette.brand
            } else {
                shell.palette.text_secondary
            }))
            .child(label);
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
    let mut column = div()
        .flex()
        .flex_col()
        .gap(px(spacing::N2))
        .w(px(spec.width))
        .h_full()
        .flex_none()
        .bg(rgba(shell.palette.surface_card))
        .rounded_bl(shell.window_corners.bottom_left)
        .border_r_1()
        .border_color(rgba(shell.palette.border_default))
        .px(px(spec.padding_x))
        .py(px(spec.padding_y));
    if let Some(min_width) = spec.min_width {
        column = column.min_w(px(min_width));
    }
    let column = column.children(spec.children);
    if spec.scroll {
        column
            .min_h(px(0.))
            .overflow_y_scrollbar()
            .into_any_element()
    } else {
        column.into_any_element()
    }
}
