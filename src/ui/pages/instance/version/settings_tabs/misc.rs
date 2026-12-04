use super::*;

impl Shell {
    pub(crate) fn settings_misc_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let version_dir = self.game_dir.join("versions").join(&version.id);
        let icon = version_icon(&version_dir);
        let source = self.version_icon_source(&version.id);
        let source_label = match source {
            "custom" => t!("settings.version.setup.misc.sourceCustom").to_string(),
            "pack" => t!("settings.version.setup.misc.sourcePack").to_string(),
            _ => t!("settings.version.setup.misc.sourceDefault").to_string(),
        };
        let preview: AnyElement = match icon {
            Some(path) => Surface::outline()
                .flex_none()
                .rounded(px(radius::SM))
                .child(
                    img(path)
                        .size(px(size::ICON_2XL))
                        .rounded(px(radius::SM))
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element(),
            None => Surface::page()
                .size(px(size::ICON_2XL))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .child(
                    Text::new(t!("settings.version.setup.misc.none"))
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs),
                )
                .into_any_element(),
        };
        let pick = setup_action(
            self,
            "misc-pick-icon",
            IconName::ImagePlus,
            t!("settings.version.setup.misc.pickImage").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(|this, _, window, cx| {
            if let Some(id) = this.current_version_id() {
                this.pick_version_icon(id, window, cx);
            }
        }));
        let reset = setup_action(
            self,
            "misc-reset-icon",
            IconName::RefreshCw,
            t!("settings.version.setup.misc.resetButton").to_string(),
            source != "custom",
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(id) = this.current_version_id() {
                this.reset_version_icon(&id, cx);
            }
        }));
        let button_row = |button: HoverRoot| {
            div()
                .flex()
                .justify_end()
                .px(px(spacing::N16))
                .pb(px(spacing::N14))
                .child(button)
        };
        page_container()
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.misc.title").to_string(),
                    desc: None,
                    actions: None,
                    flush: true,
                    fill: false,
                    body: div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N14))
                        .px(px(spacing::N16))
                        .py(px(spacing::N10))
                        .child(preview)
                        .child(
                            Text::new(source_label)
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Sm),
                        )
                        .into_any_element(),
                },
            ))
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.misc.customTitle").to_string(),
                    desc: Some(t!("settings.version.setup.misc.customDesc").to_string()),
                    actions: None,
                    flush: true,
                    fill: false,
                    body: button_row(pick).into_any_element(),
                },
            ))
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.misc.resetTitle").to_string(),
                    desc: Some(t!("settings.version.setup.misc.resetDesc").to_string()),
                    actions: None,
                    flush: true,
                    fill: false,
                    body: button_row(reset).into_any_element(),
                },
            ))
            .id("instance-misc-scroll")
            .overflow_y_scrollbar()
            .into_any_element()
    }
}
