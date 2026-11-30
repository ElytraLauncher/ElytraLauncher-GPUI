//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::settings::PresetServer;
use crate::ui::theme::*;

use crate::ui::components::activation::ActivateExt;
use crate::ui::components::controls;
use crate::ui::ds::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, button as ui_button, icon_action,
};
use crate::ui::ds::collapsible::Collapsible;
use crate::ui::ds::divider::Divider;
use crate::ui::ds::state::empty_hint;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::tag::Tag;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tooltip::TooltipExt;

fn site_root(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    let host = without_scheme.split('/').next().unwrap_or(without_scheme);
    if host.is_empty() {
        String::new()
    } else {
        format!("https://{host}")
    }
}

impl Shell {
    pub(crate) fn settings_external_panel(&self, cx: &mut Context<Self>) -> AnyElement {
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
            action_button(
                SharedString::from(format!("ext-{id}")),
                None,
                label,
                if primary {
                    ButtonTone::Primary
                } else {
                    ButtonTone::Secondary
                },
                ButtonSize::Md,
                self.accounts.external_busy,
                cx,
            )
            .activate(cx, move |this, window, cx| {
                action(this, window, cx);
                cx.notify();
            })
            .into_any_element()
        };
        let open_site = ui_button("ext-open-site", ButtonTone::Secondary, false, cx)
            .tip(t!("settings.external.openSite"))
            .gap(px(0.))
            .h(px(size::INPUT_H))
            .px(px(spacing::N8))
            .flex_none()
            .activate(cx, |this, _, cx| {
                let url = site_root(&this.settings.external.server);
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
        let accounts = self.accounts.external_accounts.clone();
        let active = accounts.len().checked_sub(1);
        let mut account_rows: Vec<AnyElement> = Vec::new();
        for (index, account) in accounts.iter().enumerate() {
            let is_active = active == Some(index);
            let api_url = account.api_url.clone();
            let uuid = account.uuid.clone();
            let switch_api = api_url.clone();
            let switch_uuid = uuid.clone();
            let display_name = account
                .site_username
                .clone()
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| account.name.clone());
            let display_name = if display_name.is_empty() {
                t!("settings.external.unknownAccount").to_string()
            } else {
                display_name
            };
            let server_text = account
                .server_name
                .clone()
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| account.api_url.clone());
            let delete = icon_action(
                self,
                SharedString::from(format!("ext-del-{index}")),
                IconName::Delete,
                IconActionTone::Danger,
                size::ICON_BOX_LG,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                let _ = elytra_domain::auth::external::remove(&api_url, &uuid);
                this.accounts.external_accounts = elytra_domain::auth::external::read_all();
                cx.notify();
            }))
            .into_any_element();
            let mut row = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(spacing::N8))
                .px(px(spacing::N8))
                .py(px(spacing::N4))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .child(
                    Text::new(if is_active { "✓" } else { "" })
                        .tone(TextTone::Brand)
                        .size(TextSize::Base)
                        .w(px(14.))
                        .flex_none(),
                )
                .child(
                    Text::new(display_name)
                        .tone(TextTone::Primary)
                        .size(TextSize::Base)
                        .weight(FontWeight::SEMIBOLD)
                        .max_w(px(150.))
                        .truncate()
                        .flex_none(),
                )
                .child(
                    Text::new(server_text)
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs)
                        .flex_1()
                        .min_w(px(0.))
                        .truncate(),
                );
            if is_active {
                row = row.child(Tag::brand(t!("settings.external.current")));
            }
            account_rows.push(
                row.id(SharedString::from(format!("ext-account-{index}")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let _ = elytra_domain::auth::external::switch(&switch_api, &switch_uuid);
                        this.accounts.external_accounts = elytra_domain::auth::external::read_all();
                        cx.notify();
                    }))
                    .child(delete)
                    .into_any_element(),
            );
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
        let show_form = accounts.is_empty() || self.accounts.external_form_open;
        if !accounts.is_empty() {
            let toggle = div()
                .id("ext-login-toggle")
                .flex()
                .items_center()
                .gap(px(spacing::N10))
                .my(px(spacing::N6))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.accounts.external_form_open = !this.accounts.external_form_open;
                    this.accounts.external_error = None;
                    cx.notify();
                }))
                .child(div().flex_1().child(Divider::horizontal()))
                .child(
                    Text::new(if self.accounts.external_form_open {
                        t!("settings.external.collapse")
                    } else {
                        t!("settings.external.loginNew")
                    })
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Sm)
                    .flex_none(),
                )
                .child(div().flex_1().child(Divider::horizontal()));
            login_body_children.push(toggle.into_any_element());
        }
        let mut form_children: Vec<AnyElement> = Vec::new();
        {
            form_children.push(
                div()
                    .flex()
                    .items_center()
                    .w_full()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("settings.external.server"))
                            .tone(TextTone::Secondary)
                            .size(TextSize::Base)
                            .flex_none(),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(size::SERVER_SELECT_W))
                            .child(server_select),
                    )
                    .child(open_site)
                    .into_any_element(),
            );
            form_children.push(
                div()
                    .flex()
                    .items_center()
                    .w_full()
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
                    .child(login_btn)
                    .into_any_element(),
            );
            if let Some(error) = self.accounts.external_error.clone() {
                form_children.push(
                    Text::new(error)
                        .tone(TextTone::Danger)
                        .size(TextSize::Sm)
                        .line_height(font::LH_NORMAL)
                        .into_any_element(),
                );
            }
        }
        let form = div()
            .flex()
            .flex_col()
            .w_full()
            .items_stretch()
            .gap(px(spacing::N8))
            .children(form_children);
        login_body_children.push(
            Collapsible::new()
                .w_full()
                .motion_id("ext-login-form")
                .open(show_form)
                .content(form)
                .into_any_element(),
        );
        let login_body = div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(spacing::N8))
            .children(login_body_children)
            .into_any_element();
        let login_card = self.settings_card(
            t!("settings.external.title").to_string(),
            t!("settings.external.subtitle").to_string(),
            login_body,
        );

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
