use super::*;

const EDITION_MIN_W: f32 = 110.0;
const EDITION_MAX_W: f32 = 170.0;

impl Shell {
    pub(crate) fn tool_status_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let edition = self.tools.tool_status_edition.clone();
        let edition_label = match edition.as_str() {
            "bedrock" => t!("tools.status.editionBedrock").to_string(),
            "java" => t!("tools.status.editionJava").to_string(),
            _ => t!("tools.status.editionAuto").to_string(),
        };
        let edition_select = controls::select_field(
            self,
            "status-edition",
            edition_label,
            vec![
                ("auto".into(), t!("tools.status.editionAuto").to_string()),
                ("java".into(), t!("tools.status.editionJava").to_string()),
                (
                    "bedrock".into(),
                    t!("tools.status.editionBedrock").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                this.tools.tool_status_edition = ["auto", "java", "bedrock"][index.min(2)].into();
                // 版本切换后旧结果不再可信，同时让在途探测的响应失效。
                this.tools.tool_status_gen = this.tools.tool_status_gen.wrapping_add(1);
                this.tools.tool_status_loading = false;
                this.tools.tool_status_result = None;
                this.tools.tool_status_favicon = None;
                this.tools.tool_status_error = None;
                this.tools.tool_status_elapsed_ms = 0;
                cx.notify();
            }),
            cx,
        );
        let loading = self.tools.tool_status_loading;
        let check = self.tool_button_action(
            "status-check",
            IconName::RefreshCw,
            if loading {
                t!("tools.status.checking").to_string()
            } else {
                t!("tools.status.check").to_string()
            },
            loading,
            std::rc::Rc::new(|this, cx| this.check_server_status(cx)),
            cx,
        );
        let error = self.tools.tool_status_error.clone();
        let result = self.tools.tool_status_result.clone();
        let favicon = self.tools.tool_status_favicon.clone();
        let elapsed_ms = self.tools.tool_status_elapsed_ms;
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .w_full()
            .min_w(px(0.));
        if loading {
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(Spinner::new().size(px(size::ICON_SM)).tone(TextTone::Brand))
                    .child(
                        Text::new(t!("tools.status.checking").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm),
                    ),
            );
        } else if let Some(error) = error {
            body = body.child(
                Text::new(error)
                    .tone(TextTone::Danger)
                    .size(TextSize::Sm)
                    .w_full()
                    .min_w(px(0.))
                    .whitespace_normal(),
            );
        } else if let Some(status) = result {
            let online_label = match status.edition.as_str() {
                "bedrock" => t!("tools.status.onlineBedrock").to_string(),
                "java" => t!("tools.status.onlineJava").to_string(),
                _ => t!("tools.status.noResponse").to_string(),
            };
            let sample = status.player_sample.clone();
            let more = status.online_players.saturating_sub(sample.len() as u32);
            body = body.child(
                Surface::page()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N10))
                    .w_full()
                    .min_w(px(0.))
                    .p(px(spacing::N12))
                    .rounded(px(radius::SM))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N10))
                            .w_full()
                            .min_w(px(0.))
                            .children(favicon.map(|icon| {
                                img(ImageSource::Render(icon))
                                    .size(px(size::ICON_2XL))
                                    .flex_none()
                                    .rounded(px(radius::SM))
                                    .into_any_element()
                            }))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(spacing::N2))
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(spacing::N8))
                                            .flex_wrap()
                                            .child(StatusDot::new(Tone::Success, 6.0))
                                            .child(
                                                Text::new(online_label)
                                                    .tone(TextTone::Success)
                                                    .size(TextSize::Sm)
                                                    .weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(
                                                Text::new(format!("{elapsed_ms} ms"))
                                                    .tone(TextTone::Tertiary)
                                                    .size(TextSize::Xs),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(spacing::N8))
                                            .flex_wrap()
                                            .child(
                                                Text::new(status.version_name.clone())
                                                    .tone(TextTone::Secondary)
                                                    .size(TextSize::Sm),
                                            )
                                            .children(status.protocol.map(|protocol| {
                                                Text::new(t!(
                                                    "tools.status.protocol",
                                                    protocol = protocol.to_string()
                                                ))
                                                .tone(TextTone::Tertiary)
                                                .size(TextSize::Xs)
                                                .into_any_element()
                                            })),
                                    )
                                    .child(
                                        Text::new(t!(
                                            "tools.status.playersOnline",
                                            online = status.online_players.to_string(),
                                            max = status.max_players.to_string()
                                        ))
                                        .tone(TextTone::Secondary)
                                        .size(TextSize::Sm),
                                    ),
                            ),
                    )
                    .child(
                        Text::new("MOTD")
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs)
                            .weight(FontWeight::SEMIBOLD),
                    )
                    .child(self.motd_preview_text(&status.motd))
                    .children((!sample.is_empty()).then(|| {
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N4))
                            .w_full()
                            .min_w(px(0.))
                            .child(
                                Text::new(t!("tools.status.playerSample").to_string())
                                    .tone(TextTone::Tertiary)
                                    .size(TextSize::Xs),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N4))
                                    .flex_wrap()
                                    .children(sample.into_iter().map(|name| {
                                        Tag::tone(name, TagTone::Neutral).tiny().into_any_element()
                                    }))
                                    .children((more > 0).then(|| {
                                        Text::new(t!(
                                            "tools.status.andMore",
                                            count = more.to_string()
                                        ))
                                        .tone(TextTone::Tertiary)
                                        .size(TextSize::Xs)
                                        .into_any_element()
                                    })),
                            )
                    })),
            );
        } else {
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(Icon::new(IconName::Radio).size(px(size::ICON_SM)))
                    .child(empty_hint(self, t!("tools.status.hint").to_string())),
            );
        }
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
                    .child(
                        div()
                            .w(relative(0.16))
                            .min_w(px(EDITION_MIN_W))
                            .max_w(px(EDITION_MAX_W))
                            .child(edition_select),
                    )
                    .child(check),
            )
            .child(body)
            .into_any_element()
    }
}
