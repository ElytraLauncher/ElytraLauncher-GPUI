use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::controls;
use crate::ui::components::link::text_link;
use crate::ui::ds::button::Button as DsButton;
use crate::ui::ds::field::{FieldRow, FieldRowStyle, field_row};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::format::format_error_text;
use crate::ui::theme::*;
use elytra_domain::game::community::CurseForgeKeySource;

impl Shell {
    pub(crate) fn download_curseforge_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let key_ready = !self
            .download
            .cf_key_input
            .read(cx)
            .value()
            .trim()
            .is_empty();
        let key_source = elytra_domain::game::community::curseforge_key_source();
        let key_source_label = match key_source {
            CurseForgeKeySource::User => {
                t!("settings.download.curseforgeKey.sourceUser").to_string()
            }
            CurseForgeKeySource::BuiltIn => {
                t!("settings.download.curseforgeKey.sourceBuiltIn").to_string()
            }
            CurseForgeKeySource::None => {
                t!("settings.download.curseforgeKey.sourceNone").to_string()
            }
        };
        let save_key = DsButton::new("cf-save")
            .primary()
            .disabled(!key_ready)
            .h(px(size::INPUT_H))
            .px(px(spacing::N12))
            .flex_none()
            .on_click(cx.listener(|this, _, window, cx| {
                let key = this
                    .download
                    .cf_key_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                if key.is_empty() {
                    return;
                }
                match elytra_domain::game::community::set_curseforge_key(&key) {
                    Ok(()) => {
                        this.settings.download.curseforge_key.clear();
                        this.settings.save();
                        this.download.error = None;
                        this.download
                            .cf_key_input
                            .update(cx, |state, cx| state.set_value("", window, cx));
                        this.push_sys_log(t!("settings.download.curseforgeKey.saved").to_string());
                        this.show_toast(
                            t!("settings.download.curseforgeKey.saved").to_string(),
                            cx,
                        );
                    }
                    Err(error) => {
                        let message = format_error_text(&error.to_string());
                        this.download.error = Some(error.to_string());
                        this.show_toast(message, cx);
                    }
                }
                cx.notify();
            }))
            .label(t!("settings.download.curseforgeKey.save").to_string());
        let clear_key = if key_source == CurseForgeKeySource::User {
            Some(
                DsButton::new("cf-clear")
                    .secondary()
                    .h(px(size::INPUT_H))
                    .px(px(spacing::N12))
                    .flex_none()
                    .on_click(cx.listener(|this, _, _, cx| {
                        match elytra_domain::game::community::clear_curseforge_key() {
                            Ok(()) => {
                                this.download.error = None;
                                this.push_sys_log(
                                    t!("settings.download.curseforgeKey.cleared").to_string(),
                                );
                                this.show_toast(
                                    t!("settings.download.curseforgeKey.cleared").to_string(),
                                    cx,
                                );
                            }
                            Err(error) => {
                                let message = format_error_text(&error.to_string());
                                this.download.error = Some(error.to_string());
                                this.show_toast(message, cx);
                            }
                        }
                        cx.notify();
                    }))
                    .label(t!("settings.download.curseforgeKey.clear").to_string())
                    .into_any_element(),
            )
        } else {
            None
        };
        let key_field = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(controls::text_field_masked(
                        self,
                        &self.download.cf_key_input,
                    )),
            )
            .child(save_key);
        let key_field = if let Some(clear_key) = clear_key {
            key_field.child(clear_key)
        } else {
            key_field
        }
        .into_any_element();
        let key_hint = Text::new(t!("settings.download.curseforgeKey.hint"))
            .tone(TextTone::Secondary)
            .size(TextSize::Xxs)
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .ml(px(size::LABEL_W + spacing::N14))
            .pb(px(spacing::N4))
            .child(
                Text::new(key_source_label)
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xxs),
            )
            .child(text_link(
                self,
                "cf-get-key",
                t!("settings.download.curseforgeKey.getKey").to_string(),
                "https://console.curseforge.com/",
                false,
                cx,
            ));
        vec![
            field_row(
                self,
                FieldRow::new(
                    t!("settings.download.curseforgeKey.label").to_string(),
                    key_field,
                )
                .style(FieldRowStyle::Download),
            ),
            key_hint.into_any_element(),
        ]
    }
}
