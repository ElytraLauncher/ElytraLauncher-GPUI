use super::*;

const LABEL_W: f32 = 90.0;
const VERSION_MIN_W: f32 = 160.0;
const VERSION_MAX_W: f32 = 300.0;

impl Shell {
    pub(crate) fn install_loader_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let kinds = ["Fabric", "Quilt"];
        let kind_label = kinds[self.install.loader_kind.min(1)];
        let kind_select = controls::select_field(
            self,
            "loader-kind",
            kind_label.to_string(),
            vec![
                ("0".into(), "Fabric".to_string()),
                ("1".into(), "Quilt".to_string()),
            ],
            std::rc::Rc::new(|index, this, cx| {
                this.install.loader_kind = index;
                this.refresh_loader_versions(cx);
                cx.notify();
            }),
            cx,
        );
        let versions: Vec<(String, String)> = self
            .install
            .loader_versions
            .iter()
            .enumerate()
            .map(|(index, version)| (index.to_string(), version.clone()))
            .collect();
        let version_label = self
            .install
            .loader_version_index
            .and_then(|index| self.install.loader_versions.get(index).cloned())
            .unwrap_or_else(|| t!("settings.loader.fetching").to_string());
        let version_select = controls::select_field(
            self,
            "loader-version",
            version_label,
            versions,
            std::rc::Rc::new(|index, this, cx| {
                this.install.loader_version_index = Some(index);
                cx.notify();
            }),
            cx,
        );
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N10))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .w(px(LABEL_W))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.theme.palette.text_secondary))
                            .child(t!("settings.loader.mcVersion").to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.install.loader_mc_input)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .w(px(LABEL_W))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.theme.palette.text_secondary))
                            .child(t!("settings.loader.kind").to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(size::FIELD_MIN_W))
                            .max_w(px(size::FIELD_MAX_W_MD))
                            .child(kind_select),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .w(px(LABEL_W))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.theme.palette.text_secondary))
                            .child(t!("settings.loader.version").to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(VERSION_MIN_W))
                            .max_w(px(VERSION_MAX_W))
                            .child(version_select),
                    ),
            );
        if let Some(error) = self.install.loader_error.clone() {
            body = body.child(
                div()
                    .text_size(px(font::XS))
                    .line_height(relative(1.5))
                    .text_color(rgba(self.theme.palette.danger))
                    .child(format_error_text(&error)),
            );
        }
        let footer = vec![
            dialog::cancel_button(
                t!("settings.version.setup.common.cancel").to_string(),
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.close_dialog("loader", cx);
                }),
            ),
            dialog::confirm_button(
                if self.install.loader_busy {
                    t!("settings.loader.installingShort").to_string()
                } else {
                    t!("settings.loader.install").to_string()
                },
                &self.theme.palette,
                cx.listener(|this, _, _, cx| {
                    this.install_loader_version(cx);
                }),
            ),
        ];
        dialog::overlay(
            "loader",
            self.window.dialog_closing == Some("loader"),
            dialog::DialogSpec {
                title: t!("settings.loader.title").to_string().into(),
                body: body.into_any_element(),
                footer,
            },
            window,
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("loader", cx);
            }),
        )
    }
}
