use super::*;

impl Shell {
    pub(crate) fn settings_logs_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let version_id = version.id.clone();
        let open = setup_action(
            self,
            "logs-open-folder",
            IconName::FolderOpen,
            t!("settings.version.setup.logs.openDir").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_instance_log_dir(&version_id, cx);
        }));
        let refresh_id = version.id.clone();
        let refresh = setup_action(
            self,
            "logs-refresh",
            IconName::RefreshCw,
            t!("settings.version.setup.logs.refresh").to_string(),
            self.instance.log_loading,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.load_instance_log(&refresh_id, cx);
        }));
        let actions = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .child(open)
            .child(refresh)
            .into_any_element();
        let log_text = if self.instance.log_loading {
            t!("settings.version.setup.logs.loading").to_string()
        } else {
            self.instance
                .log
                .clone()
                .unwrap_or_else(|| t!("settings.version.setup.logs.empty").to_string())
        };
        let log = div()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .px(px(spacing::N16))
            .pb(px(spacing::N16))
            .child(
                Surface::page()
                    .flex_1()
                    .min_h(px(0.))
                    .min_w(px(0.))
                    .p(px(spacing::N12))
                    .rounded(px(radius::MD))
                    .child(
                        div()
                            .id("instance-log-view")
                            .flex_1()
                            .min_h(px(0.))
                            .min_w(px(0.))
                            .overflow_x_hidden()
                            .overflow_y_scrollbar()
                            .whitespace_normal()
                            .font_family("Consolas")
                            .text_size(px(font::SM))
                            .line_height(relative(font::LH_CODE))
                            .child(
                                Text::new(log_text)
                                    .tone(TextTone::Secondary)
                                    .size(TextSize::Sm),
                            ),
                    ),
            )
            .into_any_element();
        page_container()
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.logs.title").to_string(),
                    desc: Some(t!("settings.version.setup.logs.subtitle").to_string()),
                    actions: Some(actions),
                    flush: true,
                    fill: true,
                    body: log,
                },
            ))
            .into_any_element()
    }
}
