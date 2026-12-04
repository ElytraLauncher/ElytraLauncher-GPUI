use super::*;

impl Shell {
    pub(crate) fn tool_status_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let edition = self.tools.tool_status_edition.clone();
        let edition_label = if edition == "bedrock" {
            t!("tools.status.editionBedrock").to_string()
        } else {
            t!("tools.status.editionJava").to_string()
        };
        let edition_select = controls::select_field(
            self,
            "status-edition",
            edition_label,
            vec![
                ("java".into(), t!("tools.status.editionJava").to_string()),
                (
                    "bedrock".into(),
                    t!("tools.status.editionBedrock").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                this.tools.tool_status_edition = if index == 1 { "bedrock" } else { "java" }.into();
                cx.notify();
            }),
            cx,
        );
        let check = self.tool_button(
            "status-check",
            IconName::RefreshCw,
            t!("tools.status.check").to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tools.tool_status_input)),
                    )
                    .child(div().w(px(120.)).child(edition_select))
                    .child(check),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(Icon::new(IconName::Radio).size(px(size::ICON_SM)))
                    .child(empty_hint(self, t!("tools.status.hint").to_string())),
            )
            .into_any_element()
    }
}
