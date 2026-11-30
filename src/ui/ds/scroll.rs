//! 纵向滚动区域：Base 负责滚动条行为，这里负责把滚动容器与滚动条组合起来。

use std::panic::Location;

use gpui_kit::base::{InteractiveElementExt as _, StyledExt as _};
pub(crate) use gpui_kit::base::{Scrollbar, ScrollbarAxis};
use gpui_kit::*;

pub(crate) trait ScrollableElement:
    InteractiveElement + Styled + ParentElement + Element
{
    #[track_caller]
    fn overflow_y_scrollbar(self) -> VerticalScrollable<Self> {
        VerticalScrollable::new(self)
    }
}

impl ScrollableElement for Div {}

impl<E> ScrollableElement for Stateful<E>
where
    E: ParentElement + Styled + Element,
    Self: InteractiveElement,
{
}

#[derive(IntoElement)]
pub(crate) struct VerticalScrollable<E: InteractiveElement + Styled + ParentElement + Element> {
    id: ElementId,
    element: E,
}

impl<E> VerticalScrollable<E>
where
    E: InteractiveElement + Styled + ParentElement + Element,
{
    #[track_caller]
    fn new(element: E) -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            element,
        }
    }

    pub(crate) fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl<E> Styled for VerticalScrollable<E>
where
    E: InteractiveElement + Styled + ParentElement + Element,
{
    fn style(&mut self) -> &mut StyleRefinement {
        self.element.style()
    }
}

impl<E> ParentElement for VerticalScrollable<E>
where
    E: InteractiveElement + Styled + ParentElement + Element,
{
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.element.extend(elements);
    }
}

impl<E> InteractiveElement for VerticalScrollable<E>
where
    E: InteractiveElement + Styled + ParentElement + Element,
{
    fn interactivity(&mut self) -> &mut Interactivity {
        self.element.interactivity()
    }

    fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.element = self.element.track_focus(focus);
        self
    }
}

impl<E> RenderOnce for VerticalScrollable<E>
where
    E: InteractiveElement + Styled + ParentElement + Element + 'static,
{
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let scroll_handle = scroll_handle_for(&id, window, cx);
        let root_style = root_style_from(&mut self.element);

        let mut content = self
            .element
            .id((id.clone(), "content"))
            .flex_none()
            .h_auto()
            .min_h_full();
        content.style().max_size.height = None;

        let area = div()
            .id((id.clone(), "area"))
            .size_full()
            .flex()
            .flex_col()
            .track_scroll(&scroll_handle)
            .overflow_y_scroll()
            .lock_scroll_axis()
            .child(content);

        div()
            .id(id.clone())
            .size_full()
            .refine_style(&root_style)
            .relative()
            .flex()
            .flex_col()
            .child(area)
            .child(
                div().absolute().inset_0().child(
                    Scrollbar::new(&scroll_handle)
                        .id((id, "scrollbar"))
                        .axis(ScrollbarAxis::Vertical)
                        .viewport_from_layout(),
                ),
            )
    }
}

fn scroll_handle_for(id: &ElementId, window: &mut Window, cx: &mut App) -> ScrollHandle {
    window
        .use_keyed_state(id.clone(), cx, |_, _| ScrollHandle::default())
        .read(cx)
        .clone()
}

fn root_style_from<E: Styled>(element: &mut E) -> StyleRefinement {
    let style = element.style();
    StyleRefinement {
        size: style.size.clone(),
        min_size: style.min_size.clone(),
        max_size: style.max_size.clone(),
        flex_grow: style.flex_grow,
        flex_shrink: style.flex_shrink,
        flex_basis: style.flex_basis,
        align_self: style.align_self,
        overflow: PointRefinement {
            x: None,
            y: Some(Overflow::Hidden),
        },
        ..Default::default()
    }
}
