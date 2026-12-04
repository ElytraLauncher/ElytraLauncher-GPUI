use super::*;

impl Shell {
    pub(crate) fn tool_download_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let start = interactive_card("tdl-start", cx)
            .flex()
            .items_center()
            .gap(px(spacing::N6))
            .px(px(spacing::N16))
            .py(px(spacing::N8))
            .rounded(px(radius::MD))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.tools.tool_dl_max_files = this
                    .tools
                    .tool_dl_files_input
                    .read(cx)
                    .value()
                    .trim()
                    .parse()
                    .unwrap_or(3);
                this.tools.tool_dl_segments = this
                    .tools
                    .tool_dl_segments_input
                    .read(cx)
                    .value()
                    .trim()
                    .parse()
                    .unwrap_or(8);
                this.push_sys_log(format!(
                    "{}: {} / {}",
                    t!("tools.download.start"),
                    this.tools.tool_dl_max_files,
                    this.tools.tool_dl_segments
                ));
                cx.notify();
            }))
            .child(Icon::new(IconName::Download).size(px(size::ICON_SM)))
            .child(
                Text::new(t!("tools.download.start").to_string())
                    .tone(TextTone::Secondary)
                    .size(TextSize::Sm)
                    .weight(FontWeight::MEDIUM),
            );
        let clear = self.tool_button(
            "tdl-clear",
            IconName::Trash,
            t!("tools.download.clearFinished").to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(controls::text_area(
                self,
                &self.tools.tool_dl_urls_input,
                84.,
                self.download.urls_focused,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.download.saveDir").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .w(px(72.)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tools.tool_dl_dir_input)),
                    )
                    .child(self.tool_button(
                        "tdl-pick-dir",
                        IconName::FolderOpen,
                        t!("tools.download.chooseDir").to_string(),
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N16))
                    .child(
                        Text::new(t!("tools.download.concurrent").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm),
                    )
                    .child(number_input(self, &self.tools.tool_dl_files_input, 56.))
                    .child(
                        Text::new(t!("tools.download.segments").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm),
                    )
                    .child(number_input(self, &self.tools.tool_dl_segments_input, 56.)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(start)
                    .child(clear),
            )
            .child(empty_state(
                self,
                EmptyState::panel(t!("tools.download.empty").to_string(), 120.),
            ))
            .into_any_element()
    }
}
