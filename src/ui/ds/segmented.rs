//! 分段选择：一组文字选项，当前项用品牌色高亮。

use std::rc::Rc;

use gpui_kit::base::StyledExt as _;
use gpui_kit::*;

use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::{ElytraTheme, color, radius, spacing};

pub(crate) struct SegmentedItem {
    pub label: SharedString,
    pub active: bool,
}

type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub(crate) struct Segmented {
    id: ElementId,
    items: Vec<SegmentedItem>,
    on_select: Option<SelectHandler>,
    style: StyleRefinement,
}

impl Segmented {
    pub(crate) fn new(id: impl Into<ElementId>, items: Vec<SegmentedItem>) -> Self {
        Self {
            id: id.into(),
            items,
            on_select: None,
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
        let items = self.items.into_iter().enumerate().map(|(index, item)| {
            let active = item.active;
            let handler = on_select.clone();
            let item_id = (id.clone(), SharedString::from(format!("seg-{index}")));
            div()
                .id(item_id)
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .px(px(spacing::N12))
                .py(px(spacing::N5))
                .rounded(px(radius::XS))
                .bg(rgba(if active {
                    palette.brand_bg
                } else {
                    color::TRANSPARENT
                }))
                .cursor_pointer()
                .hover(move |style| style.bg(rgba(palette.surface_hover)))
                .on_click(move |_, window, cx| {
                    if let Some(handler) = handler.as_ref() {
                        handler(index, window, cx);
                    }
                })
                .child(
                    Text::new(item.label)
                        .tone(if active {
                            TextTone::Brand
                        } else {
                            TextTone::Secondary
                        })
                        .size(TextSize::Sm)
                        .weight(FontWeight::SEMIBOLD),
                )
        });
        div()
            .flex()
            .gap(px(spacing::N2))
            .p(px(spacing::N2))
            .rounded(px(radius::SM))
            .bg(rgba(palette.surface_page))
            .border_1()
            .border_color(rgba(palette.border_default))
            .children(items)
            .refine_style(&self.style)
    }
}
