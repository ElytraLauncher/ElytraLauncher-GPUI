//! 分段选择/标签：一组选项，当前项用品牌色高亮；Boxed/Separate/Plain 共用一套渲染。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::ds::hover::{self, HoverRoot, HoverStyle};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::surface::{interactive_card, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::theme::{ElytraTheme, color, font, radius, size, spacing};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SegmentedStyle {
    /// 浅色容器 + 交替项，设置页默认。
    Plain,
    /// 浅灰容器 + 品牌选中项。
    Boxed,
    /// 每项独立描边。
    Separate,
}

pub(crate) struct SegmentedItem {
    pub label: String,
    pub active: bool,
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub(crate) struct Segmented {
    id: ElementId,
    items: Vec<SegmentedItem>,
    on_select: Option<SelectHandler>,
    variant: SegmentedStyle,
    fill: bool,
    style: StyleRefinement,
}

impl Segmented {
    pub(crate) fn new(id: impl Into<ElementId>, items: Vec<SegmentedItem>) -> Self {
        Self {
            id: id.into(),
            items,
            on_select: None,
            variant: SegmentedStyle::Plain,
            fill: false,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub(crate) fn style(mut self, style: SegmentedStyle) -> Self {
        self.variant = style;
        self
    }

    pub(crate) fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }
}

impl Styled for Segmented {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Segmented {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = ElytraTheme::global(cx).palette;
        let id = self.id.clone();
        let on_select = self.on_select;
        let variant = self.variant;
        let fill = self.fill;
        let items = self.items.into_iter().enumerate().map(|(index, item)| {
            let active = item.active;
            let handler = on_select.clone();
            let item_id = (id.clone(), SharedString::from(format!("seg-{index}")));
            let mut element = match variant {
                SegmentedStyle::Plain => {
                    let hover_style = HoverStyle::segmented(active, cx);
                    hover::root(item_id, hover_style, cx)
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(spacing::N12))
                        .py(px(spacing::N5))
                        .cursor_pointer()
                        .child(
                            div()
                                .text_size(px(font::SM))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(item.label),
                        )
                }
                SegmentedStyle::Boxed => {
                    let mut element = interactive_card(item_id, cx)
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
                        element = element.bg(rgba(color::TRANSPARENT));
                    }
                    element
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
            if fill {
                element = element.flex_1().text_center();
            }
            element
                .on_click(move |_, window, cx| {
                    if let Some(handler) = handler.as_ref() {
                        handler(index, window, cx);
                    }
                })
                .into_any_element()
        });
        let content = match variant {
            SegmentedStyle::Plain => div()
                .flex()
                .gap(px(spacing::N2))
                .p(px(spacing::N2))
                .rounded(px(radius::SM))
                .bg(rgba(palette.surface_page))
                .children(items),
            SegmentedStyle::Boxed => div()
                .flex()
                .gap(px(spacing::N2))
                .p(px(spacing::N2))
                .rounded(px(radius::MD))
                .bg(rgba(palette.surface_hover))
                .children(items),
            SegmentedStyle::Separate => div()
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .children(items),
        };
        content.refine_style(&self.style)
    }
}

pub(crate) struct SegmentedControl {
    pub id: SharedString,
    pub items: Vec<SegmentedItem>,
    pub style: SegmentedStyle,
    /// 平分宽度（如 host/join 切换）。
    pub fill: bool,
}

/// 旧调用入口的兼容构造：内部仍是 `Segmented`。
pub(crate) fn segmented(
    _shell: &Shell,
    spec: SegmentedControl,
    on_select: impl Fn(usize, &mut Shell, &mut Context<Shell>) + 'static,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let on_select = Rc::new(on_select);
    let shell = cx.entity();
    Segmented::new(spec.id, spec.items)
        .style(spec.style)
        .fill(spec.fill)
        .on_select(move |index, _, cx| {
            let on_select = on_select.clone();
            shell.update(cx, |this, cx| {
                on_select(index, this, cx);
                cx.notify();
            });
        })
        .into_any_element()
}

fn tab_base(id: impl Into<SharedString>, active: bool, cx: &Context<Shell>) -> HoverRoot {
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

/// 带图标的标签项。
pub(crate) fn tab_with_icon(
    _shell: &Shell,
    id: impl Into<SharedString>,
    icon: IconName,
    label: String,
    active: bool,
    cx: &Context<Shell>,
) -> HoverRoot {
    tab_base(id, active, cx)
        .gap(px(spacing::N5))
        .child(Icon::new(icon).size(px(size::ICON_MD)))
        .child(
            div()
                .text_size(px(font::SM))
                .font_weight(FontWeight::MEDIUM)
                .child(label),
        )
}
