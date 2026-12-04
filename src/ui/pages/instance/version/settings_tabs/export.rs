use super::*;

impl Shell {
    pub(crate) fn settings_export_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let script_id = version.id.clone();
        let script = setup_action(
            self,
            "export-launch-script",
            IconName::FileText,
            t!("settings.version.setup.export.scriptButton").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.export_launch_script(&script_id, cx);
        }));
        let mrpack_id = version.id.clone();
        let mrpack = setup_action(
            self,
            "export-mrpack",
            IconName::Upload,
            t!("settings.version.setup.export.modpackButton").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.export_modpack(
                &mrpack_id,
                elytra_domain::task::ModpackExportFormat::Mrpack,
                cx,
            );
        }));
        let curseforge_id = version.id.clone();
        let curseforge = setup_action(
            self,
            "export-curseforge",
            IconName::Upload,
            t!("settings.version.setup.export.modpackCurseforgeButton").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.export_modpack(
                &curseforge_id,
                elytra_domain::task::ModpackExportFormat::Curseforge,
                cx,
            );
        }));
        let ext = if cfg!(windows) { "BAT" } else { "SH" };
        page_container()
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.export.scriptTitle").to_string(),
                    desc: Some(
                        t!("settings.version.setup.export.scriptDesc", ext = ext).to_string(),
                    ),
                    actions: None,
                    flush: true,
                    fill: false,
                    body: div()
                        .flex()
                        .justify_end()
                        .px(px(spacing::N16))
                        .pb(px(spacing::N14))
                        .child(script)
                        .into_any_element(),
                },
            ))
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.export.modpackTitle").to_string(),
                    desc: Some(t!("settings.version.setup.export.modpackDesc").to_string()),
                    actions: None,
                    flush: true,
                    fill: false,
                    body: div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N4))
                        .px(px(spacing::N16))
                        .child(
                            Text::new(t!("settings.version.setup.export.curseforgeHint"))
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Sm)
                                .line_height(font::LH_RELAXED),
                        )
                        .child(
                            Text::new(t!("settings.version.setup.export.modpackTaskHint"))
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Sm)
                                .line_height(font::LH_RELAXED),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap(px(spacing::N8))
                                .pt(px(spacing::N10))
                                .pb(px(spacing::N14))
                                .child(mrpack)
                                .child(curseforge),
                        )
                        .into_any_element(),
                },
            ))
            .id("instance-export-scroll")
            .overflow_y_scrollbar()
            .into_any_element()
    }
}
