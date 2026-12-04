use super::*;

impl Shell {
    fn paint_tool(
        &self,
        id: &'static str,
        icon: IconName,
        tool: SkinTool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active = self.skin.tool == tool;
        let tip = match tool {
            SkinTool::Brush => "tools.skinpainter.brush",
            SkinTool::Eraser => "tools.skinpainter.eraser",
            SkinTool::Fill => "tools.skinpainter.fill",
            SkinTool::Picker => "tools.skinpainter.picker",
            SkinTool::Hand => "tools.skinpainter.hand",
        };
        ui_button(
            SharedString::from(format!("paint-tool-{id}")),
            if active {
                ButtonTone::Primary
            } else {
                ButtonTone::Ghost
            },
            false,
            cx,
        )
        .tip(t!(tip))
        .size(px(size::PAINT_TOOL))
        .px(px(0.))
        .rounded(px(radius::MD))
        .activate(cx, move |this, window, cx| {
            window.focus(&this.window.focus_handle, cx);
            this.skin.tool = tool;
            cx.notify();
        })
        .child(Icon::new(icon).size(px(size::ICON_ACTION)))
        .into_any_element()
    }

    pub(crate) fn paint_tools(&self, cx: &mut Context<Self>) -> AnyElement {
        // ── 左工具栏 ──
        let tools = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N4))
            .p(px(spacing::N4))
            .child(self.paint_tool("brush", IconName::Brush, SkinTool::Brush, cx))
            .child(self.paint_tool("eraser", IconName::Eraser, SkinTool::Eraser, cx))
            .child(self.paint_tool("fill", IconName::PaintBucket, SkinTool::Fill, cx))
            .child(self.paint_tool("picker", IconName::Pipette, SkinTool::Picker, cx))
            .child(self.paint_tool("hand", IconName::Hand, SkinTool::Hand, cx));
        self.paint_card(tools.into_any_element())
    }
}
