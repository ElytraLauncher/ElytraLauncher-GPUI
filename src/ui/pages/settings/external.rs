//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::core::config::settings::PresetServer;
use crate::ui::theme::*;

use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::components::controls;
use crate::ui::motion::HoverConfig;

impl Shell {
    pub(crate) fn settings_external_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let presets = self.settings.external.presets.clone();
        let current = self.settings.external.server.clone();
        let server_label = presets
            .iter()
            .find(|preset| preset.value == current)
            .map(|preset| preset.label.clone())
            .unwrap_or_else(|| t!("settings.external.selectServer").to_string());
        let server_options: Vec<(String, String)> = presets
            .iter()
            .map(|preset| (preset.label.clone(), preset.value.clone()))
            .collect();
        let server_select = controls::select_field_desc(
            self,
            "ext-server",
            server_label,
            server_options,
            std::rc::Rc::new(|index, this, cx| {
                if let Some(preset) = this.settings.external.presets.get(index) {
                    this.settings.external.server = preset.value.clone();
                    this.settings.save();
                }
                cx.notify();
            }),
            cx,
        );
        let btn = |id: &'static str,
                   label: String,
                   primary: bool,
                   action: controls::WindowActionHandler,
                   cx: &mut Context<Shell>|
         -> AnyElement {
            ui_button(
                self,
                SharedString::from(format!("ext-{id}")),
                if primary {
                    ButtonTone::Primary
                } else {
                    ButtonTone::Secondary
                },
                false,
                cx,
            )
            .gap(px(spacing::N4))
            .h(px(size::INPUT_H))
            .px(px(spacing::N12))
            .flex_none()
            .activate(cx, move |this, window, cx| {
                action(this, window, cx);
                cx.notify();
            })
            .child(label)
            .into_any_element()
        };
        let open_site = ui_button(self, "ext-open-site", ButtonTone::Secondary, false, cx)
            .gap(px(0.))
            .h(px(size::INPUT_H))
            .px(px(spacing::N8))
            .flex_none()
            .activate(cx, |this, _, cx| {
                let url = this.settings.external.server.clone();
                if !url.is_empty() {
                    cx.open_url(&url);
                }
                cx.notify();
            })
            .child(Icon::new(IconName::ExternalLink).size(px(size::ICON_SM)));
        let login_label = if self.accounts.external_busy {
            t!("settings.external.loggingIn").to_string()
        } else {
            t!("settings.external.login").to_string()
        };
        let login_btn = btn(
            "login",
            login_label,
            true,
            std::rc::Rc::new(
                move |this: &mut Shell, window: &mut Window, cx: &mut Context<Shell>| {
                    this.login_external(window, cx);
                },
            ),
            cx,
        );
        let accounts = self.settings.external.accounts.clone();
        let active = self.settings.external.active;
        let mut account_rows: Vec<AnyElement> = Vec::new();
        for (index, account) in accounts.iter().enumerate() {
            let is_active = active == Some(index);
            let delete = self
                .hoverable(
                    SharedString::from(format!("ext-del-{index}")),
                    HoverConfig::new()
                        .bg(color::TRANSPARENT, palette.surface_hover)
                        .fg(palette.text_tertiary, palette.danger)
                        .radius(radius::SM),
                    cx,
                )
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .size(px(size::ICON_BOX_LG))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if index < this.settings.external.accounts.len() {
                        this.settings.external.accounts.remove(index);
                        this.settings.external.active =
                            this.settings.external.active.and_then(|current| {
                                if current == index {
                                    None
                                } else if current > index {
                                    Some(current - 1)
                                } else {
                                    Some(current)
                                }
                            });
                        this.settings.save();
                    }
                    cx.notify();
                }))
                .child(Icon::new(IconName::Delete).size(px(size::ICON_XS)))
                .into_any_element();
            let mut row = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(spacing::N8))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(font::BASE))
                        .text_color(rgba(palette.text_primary))
                        .child(account.username.clone()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(font::SM))
                        .text_color(rgba(palette.text_tertiary))
                        .child(account.server_name.clone()),
                );
            if is_active {
                row = row.child(
                    div()
                        .flex_none()
                        .rounded(px(radius::SM))
                        .bg(rgba(palette.brand_bg))
                        .px(px(spacing::N6))
                        .py(px(spacing::N2))
                        .text_size(px(font::XS))
                        .text_color(rgba(palette.brand))
                        .child(t!("settings.external.current").to_string()),
                );
            }
            account_rows.push(row.child(delete).into_any_element());
        }
        let mut login_body_children: Vec<AnyElement> = Vec::new();
        if !account_rows.is_empty() {
            login_body_children.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .children(account_rows)
                    .into_any_element(),
            );
        }
        if let Some(error) = self.accounts.external_error.clone() {
            login_body_children.push(
                div()
                    .text_size(px(font::SM))
                    .line_height(relative(font::LH_NORMAL))
                    .text_color(rgba(palette.danger))
                    .child(error)
                    .into_any_element(),
            );
        }
        let login_body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .children(login_body_children)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(font::BASE))
                            .text_color(rgba(palette.text_secondary))
                            .child(t!("settings.external.server").to_string()),
                    )
                    .child(div().w(px(size::SERVER_SELECT_W)).child(server_select))
                    .child(open_site),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(controls::text_field_sized(
                                self,
                                &self.accounts.ext_user_input,
                                size::INPUT_H,
                            )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(controls::text_field_masked(
                                self,
                                &self.accounts.ext_pass_input,
                            )),
                    )
                    .child(login_btn),
            )
            .into_any_element();
        let login_card = self.settings_card(
            t!("settings.external.title").to_string(),
            t!("settings.external.subtitle").to_string(),
            login_body,
        );

        let compat = div()
            .flex()
            .flex_col()
            .mb(px(spacing::N10))
            .text_size(px(font::SM))
            .line_height(relative(font::LH_RELAXED))
            .text_color(rgba(palette.text_tertiary))
            .child(t!("settings.external.compatYggdrasil").to_string())
            .child(t!("settings.external.compatElyby").to_string())
            .child(t!("settings.external.compatCustom").to_string());
        let preset_rows: Vec<AnyElement> = presets
            .iter()
            .enumerate()
            .map(|(index, preset)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .flex_none()
                            .max_w(px(size::PRESET_LABEL_MAX_W))
                            .overflow_hidden()
                            .text_size(px(font::BASE))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(palette.text_primary))
                            .child(preset.label.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.text_tertiary))
                            .child(preset.value.clone()),
                    )
                    .child(
                        self.hoverable(
                            SharedString::from(format!("preset-open-{index}")),
                            HoverConfig::new()
                                .fg(palette.text_tertiary, palette.brand)
                                .radius(radius::XS),
                            cx,
                        )
                        .size(px(size::ICON_ACTION))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::XS))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(preset) = this.settings.external.presets.get(index) {
                                let url = preset.value.clone();
                                cx.open_url(&url);
                            }
                            cx.notify();
                        }))
                        .child(Icon::new(IconName::ExternalLink).size(px(size::ICON_SM)))
                        .into_any_element(),
                    )
                    .child(
                        self.hoverable(
                            SharedString::from(format!("preset-del-{index}")),
                            HoverConfig::new()
                                .bg(color::TRANSPARENT, palette.danger_bg)
                                .fg(palette.text_tertiary, palette.danger)
                                .radius(radius::XS),
                            cx,
                        )
                        .size(px(size::ICON_ACTION))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::XS))
                        .cursor_pointer()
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
                            cx.notify();
                        }))
                        .child(Icon::new(IconName::Trash).size(px(size::ICON_SM)))
                        .into_any_element(),
                    )
                    .into_any_element()
            })
            .collect();
        let empty = if presets.is_empty() {
            div()
                .py(px(spacing::N10))
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_tertiary))
                .text_center()
                .child(t!("settings.external.emptyPresets").to_string())
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let add_button = ui_button(self, "preset-add", ButtonTone::Secondary, false, cx)
            .gap(px(spacing::N4))
            .h(px(size::INPUT_H))
            .px(px(spacing::N12))
            .flex_none()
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
                this.accounts
                    .preset_label_input
                    .update(cx, |state, cx| state.set_value("", window, cx));
                this.accounts
                    .preset_value_input
                    .update(cx, |state, cx| state.set_value("", window, cx));
                cx.notify();
            })
            .child(Icon::new(IconName::Plus).size(px(size::ICON_SM)))
            .child(t!("settings.external.add").to_string());
        let add_row = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .px(px(spacing::N10))
            .py(px(spacing::N6))
            .rounded(px(radius::SM))
            .border_1()
            .border_dashed()
            .border_color(rgba(palette.border_strong))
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
        let preset_card = self.settings_card(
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
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N16))
            .child(login_card)
            .child(preset_card)
            .into_any_element()
    }
}
