use super::*;

impl Shell {
    pub(crate) fn settings_server_page(
        &self,
        _version: &VersionEntry,
        _cx: &mut Context<Self>,
    ) -> AnyElement {
        let row = |label: String, input: AnyElement, trailing: Option<AnyElement>| {
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N12))
                .child(
                    Text::new(label)
                        .tone(TextTone::Secondary)
                        .size(TextSize::Base)
                        .flex_none()
                        .min_w(px(size::LABEL_W_XS))
                        .flex_none(),
                )
                .child(div().flex_1().min_w(px(0.)).child(input))
                .children(trailing)
        };
        let saved = self.instance.server_saved.then(|| {
            Text::new(t!("settings.version.setup.server.saved"))
                .tone(TextTone::Brand)
                .size(TextSize::Sm)
                .flex_none()
                .into_any_element()
        });
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N14))
            .child(row(
                t!("settings.version.setup.server.address").to_string(),
                controls::text_field(self, &self.instance.server_input),
                None,
            ))
            .child(row(
                t!("settings.version.setup.server.port").to_string(),
                controls::text_field(self, &self.instance.port_input),
                saved,
            ))
            .child(
                Text::new(t!("settings.version.setup.server.note"))
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Sm)
                    .line_height(font::LH_RELAXED),
            )
            .into_any_element();
        page_container()
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.server.title").to_string(),
                    desc: Some(t!("settings.version.setup.server.subtitle").to_string()),
                    actions: None,
                    flush: false,
                    fill: false,
                    body,
                },
            ))
            .id("instance-server-scroll")
            .overflow_y_scrollbar()
            .into_any_element()
    }
}
