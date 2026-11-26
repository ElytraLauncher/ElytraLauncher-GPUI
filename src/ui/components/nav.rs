//! 侧栏导航项：图标 + 标题，可选描述、徽标和尾部操作。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

pub(crate) struct NavItemSpec {
    pub id: SharedString,
    pub icon: IconName,
    pub label: String,
    pub desc: Option<String>,
    pub trailing: Option<AnyElement>,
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
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgba(if spec.active {
                            shell.palette.brand
                        } else {
                            shell.palette.text_primary
                        }))
                        .child(spec.label),
                )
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
        item = item
            .text_size(px(font::SM))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgba(if spec.active {
                shell.palette.brand
            } else {
                shell.palette.text_secondary
            }))
            .child(spec.label);
    }
    if let Some(trailing) = spec.trailing {
        item = item.child(trailing);
    }
    item
}

pub(crate) fn nav_item(
    shell: &Shell,
    id: impl Into<SharedString>,
    icon: IconName,
    label: String,
    active: bool,
    cx: &Context<Shell>,
) -> Stateful<Div> {
    nav_item_spec(shell, NavItemSpec::new(id, icon, label, active), cx)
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
