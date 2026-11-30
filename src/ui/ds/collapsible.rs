//! 折叠区域：Base 负责开合，展开进度用 Base spring 驱动。

use std::time::Duration;

use gpui_kit::base::StyledExt as _;
use gpui_kit::base::{Collapsible as BaseCollapsible, Spring, spring};
use gpui_kit::*;

#[derive(IntoElement)]
pub(crate) struct Collapsible {
    base: BaseCollapsible,
    open: bool,
    motion_id: Option<ElementId>,
    style: StyleRefinement,
}

impl Collapsible {
    pub(crate) fn new() -> Self {
        Self {
            base: BaseCollapsible::new(),
            open: false,
            motion_id: None,
            style: StyleRefinement::default(),
        }
    }

    pub(crate) fn open(mut self, open: bool) -> Self {
        self.open = open;
        self.base = self.base.open(open);
        self
    }

    pub(crate) fn motion_id(mut self, id: impl Into<ElementId>) -> Self {
        self.motion_id = Some(id.into());
        self
    }

    pub(crate) fn content(mut self, content: impl IntoElement) -> Self {
        self.base = self.base.content(content);
        self
    }
}

impl Default for Collapsible {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Collapsible {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.base.extend(elements);
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let base = match self.motion_id {
            Some(id) => {
                let progress = spring(
                    (id.clone(), "reveal"),
                    if self.open { 1.0 } else { 0.0 },
                    Spring::new(Duration::from_millis(160)),
                    window,
                    cx,
                );
                self.base.reveal(id, progress)
            }
            None => self.base,
        };

        base.v_flex().refine_style(&self.style)
    }
}
