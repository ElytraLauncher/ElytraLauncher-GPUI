use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::settings::PresetServer;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::controls;
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::ds::icon::IconName;
use crate::ui::ds::state::empty_hint;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

use super::helpers::site_root;

impl Shell {
    pub(crate) fn external_presets_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let presets = self.settings.external.presets.clone();
        let compat = Text::new(t!("settings.external.compatYggdrasil"))
            .tone(TextTone::Tertiary)
            .size(TextSize::Sm)
            .line_height(font::LH_RELAXED)
            .mb(px(spacing::N10))
            .child(t!("settings.external.compatElyby"))
            .child(t!("settings.external.compatCustom"));
        let preset_rows: Vec<AnyElement> = presets
            .iter()
            .enumerate()
            .map(|(index, preset)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(preset.label.clone())
                            .tone(TextTone::Primary)
                            .size(TextSize::Base)
                            .weight(FontWeight::SEMIBOLD)
                            .max_w(px(size::PRESET_LABEL_MAX_W))
                            .overflow_hidden()
                            .flex_none(),
                    )
                    .child(
                        Text::new(preset.value.clone())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Sm)
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden(),
                    )
                    .child(
                        icon_action(
                            self,
                            SharedString::from(format!("preset-open-{index}")),
                            IconName::ExternalLink,
                            IconActionTone::Brand,
                            size::ICON_ACTION,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(preset) = this.settings.external.presets.get(index) {
                                let url = site_root(&preset.value);
                                if !url.is_empty() {
                                    cx.open_url(&url);
                                }
                            }
                            cx.notify();
                        })),
                    )
                    .child(
                        icon_action(
                            self,
                            SharedString::from(format!("preset-del-{index}")),
                            IconName::Trash,
                            IconActionTone::Danger,
                            size::ICON_ACTION,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.settings.external.presets.remove(index);
                            let current = this.settings.external.server.clone();
                            if !this
                                .settings
                                .external
                                .presets
                                .iter()
                                .any(|preset| preset.value == current)
                            {
                                this.settings.external.server = this
                                    .settings
                                    .external
                                    .presets
                                    .first()
                                    .map(|preset| preset.value.clone())
                                    .unwrap_or_default();
                            }
                            this.settings.save();
                            this.persist_external_presets();
                            cx.notify();
                        })),
                    )
                    .into_any_element()
            })
            .collect();
        let empty = if presets.is_empty() {
            div()
                .py(px(spacing::N10))
                .text_center()
                .child(empty_hint(
                    self,
                    t!("settings.external.emptyPresets").to_string(),
                ))
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let add_button = action_button(
            "preset-add",
            Some(IconName::Plus),
            t!("settings.external.add").to_string(),
            ButtonTone::Secondary,
            ButtonSize::Md,
            false,
            cx,
        )
        .activate(cx, |this, window, cx| {
            let label = this
                .accounts
                .preset_label_input
                .read(cx)
                .value()
                .trim()
                .to_string();
            let value = this
                .accounts
                .preset_value_input
                .read(cx)
                .value()
                .trim()
                .to_string();
            if label.is_empty() || value.is_empty() {
                this.push_sys_log(t!("settings.external.nameAndUrlRequired").to_string());
                this.show_toast(t!("settings.external.nameAndUrlRequired").to_string(), cx);
                cx.notify();
                return;
            }
            if this
                .settings
                .external
                .presets
                .iter()
                .any(|preset| preset.value == value)
            {
                this.push_sys_log(t!("settings.external.urlExists").to_string());
                this.show_toast(t!("settings.external.urlExists").to_string(), cx);
                cx.notify();
                return;
            }
            this.settings.external.presets.push(PresetServer {
                label: label.clone(),
                value: value.clone(),
            });
            if this.settings.external.server.is_empty() {
                this.settings.external.server = value;
            }
            this.settings.save();
            this.persist_external_presets();
            this.accounts
                .preset_label_input
                .update(cx, |state, cx| state.set_value("", window, cx));
            this.accounts
                .preset_value_input
                .update(cx, |state, cx| state.set_value("", window, cx));
            cx.notify();
        });
        let add_row = Surface::outline()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .px(px(spacing::N10))
            .py(px(spacing::N6))
            .rounded(px(radius::SM))
            .border_dashed()
            .child(
                div()
                    .flex_none()
                    .max_w(px(size::PRESET_LABEL_W))
                    .w(px(size::PRESET_LABEL_W))
                    .child(controls::text_field_sized(
                        self,
                        &self.accounts.preset_label_input,
                        size::INPUT_H,
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(controls::text_field_sized(
                        self,
                        &self.accounts.preset_value_input,
                        size::INPUT_H,
                    )),
            )
            .child(add_button);
        self.settings_card(
            t!("settings.external.presetTitle").to_string(),
            t!("settings.external.presetSubtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .child(compat)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N6))
                        .children(preset_rows)
                        .child(empty)
                        .child(add_row),
                )
                .into_any_element(),
        )
    }
}

impl Shell {
    fn persist_external_presets(&self) {
        let servers = self
            .settings
            .external
            .presets
            .iter()
            .map(|preset| elytra_domain::auth::external::ExternalServer {
                label: preset.label.clone(),
                value: preset.value.clone(),
            })
            .collect();
        let config = elytra_domain::auth::external::ExternalConfig { servers };
        let _ = elytra_domain::persist::save(elytra_domain::constants::SECT_EXTERNAL, &config);
    }
}
