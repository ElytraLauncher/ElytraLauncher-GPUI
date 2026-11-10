//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::theme::*;

use crate::ui::controls;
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
            let mut button = self
                .hoverable(
                    SharedString::from(format!("ext-{id}")),
                    HoverConfig::new()
                        .bg(
                            if primary { palette.brand } else { 0x00000000 },
                            if primary {
                                palette.brand_dark
                            } else {
                                0x00000000
                            },
                        )
                        .border(
                            if primary {
                                palette.brand
                            } else {
                                palette.border_strong
                            },
                            palette.brand,
                        )
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_center()
                .gap(px(4.))
                .px(px(12.))
                .py(px(5.))
                .flex_none()
                .rounded(px(radius::SM))
                .border_1()
                .border_color(if primary {
                    rgba(palette.brand)
                } else {
                    rgba(palette.border_strong)
                })
                .bg(if primary {
                    rgba(palette.brand)
                } else {
                    rgba(0x00000000)
                })
                .cursor_pointer()
                .text_size(px(12.))
                .text_color(if primary {
                    rgba(0xFFFFFFFF)
                } else {
                    rgba(palette.text_secondary)
                });
            if primary {
                button = button.hover(|style| style.opacity(0.9));
            }
            button
                .on_click(cx.listener(move |this, _, window, cx| {
                    action(this, window, cx);
                    cx.notify();
                }))
                .child(label)
                .into_any_element()
        };
        let open_site = self
            .hoverable(
                "ext-open-site",
                HoverConfig::new()
                    .bg(0x00000000, 0x00000000)
                    .border(palette.border_strong, palette.brand)
                    .radius(radius::SM),
                cx,
            )
            .flex()
            .items_center()
            .justify_center()
            .px(px(9.))
            .py(px(5.))
            .flex_none()
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(palette.border_strong))
            .cursor_pointer()
            .text_color(rgba(palette.text_secondary))
            .on_click(cx.listener(|this, _, _, cx| {
                let url = this.settings.external.server.clone();
                if !url.is_empty() {
                    cx.open_url(&url);
                }
                cx.notify();
            }))
            .child(Icon::new(IconName::ExternalLink).size(px(13.)))
            .into_any_element();
        let ext_server = self.settings.external.server.clone();
        let login_btn = btn(
            "login",
            t!("settings.external.login").to_string(),
            true,
            std::rc::Rc::new(
                move |this: &mut Shell, _window: &mut Window, _cx: &mut Context<Shell>| {
                    let _ = &ext_server;
                    this.push_sys_log(t!("settings.external.login").to_string());
                },
            ),
            cx,
        );
        let login_body = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(12.5))
                            .text_color(rgba(palette.text_secondary))
                            .child(t!("settings.external.server").to_string()),
                    )
                    .child(div().w(px(220.)).child(server_select))
                    .child(open_site),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(controls::text_field_sized(self, &self.ext_user_input, 30.)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(controls::text_field_masked(self, &self.ext_pass_input)),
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
            .mb(px(10.))
            .text_size(px(11.5))
            .line_height(relative(1.6))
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
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_none()
                            .max_w(px(160.))
                            .overflow_hidden()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(palette.text_primary))
                            .child(preset.label.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .text_size(px(11.5))
                            .text_color(rgba(palette.text_tertiary))
                            .child(preset.value.clone()),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("preset-open-{index}")))
                            .size(px(22.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .cursor_pointer()
                            .text_color(rgba(palette.text_tertiary))
                            .hover(|style| style.text_color(rgba(palette.brand)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(preset) = this.settings.external.presets.get(index) {
                                    let url = preset.value.clone();
                                    cx.open_url(&url);
                                }
                                cx.notify();
                            }))
                            .child(Icon::new(IconName::ExternalLink).size(px(13.)))
                            .into_any_element(),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("preset-del-{index}")))
                            .size(px(22.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4.))
                            .cursor_pointer()
                            .text_color(rgba(palette.text_tertiary))
                            .hover(|style| {
                                style
                                    .text_color(rgba(palette.danger))
                                    .bg(rgba(palette.danger_bg))
                            })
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
                            .child(Icon::new(IconName::Trash).size(px(13.)))
                            .into_any_element(),
                    )
                    .into_any_element()
            })
            .collect();
        let empty = if presets.is_empty() {
            div()
                .py(px(10.))
                .text_size(px(12.))
                .text_color(rgba(palette.text_tertiary))
                .text_center()
                .child(t!("settings.external.emptyPresets").to_string())
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let add_button = self
            .hoverable(
                "preset-add",
                HoverConfig::new()
                    .bg(0x00000000, 0x00000000)
                    .border(palette.border_strong, palette.brand)
                    .radius(radius::SM),
                cx,
            )
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(12.))
            .py(px(5.))
            .flex_none()
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(palette.border_strong))
            .cursor_pointer()
            .text_size(px(12.))
            .text_color(rgba(palette.text_secondary))
            .on_click(cx.listener(|this, _, window, cx| {
                let label = this.preset_label_input.read(cx).value().trim().to_string();
                let value = this.preset_value_input.read(cx).value().trim().to_string();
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
                this.settings
                    .external
                    .presets
                    .push(crate::core::settings::PresetServer {
                        label: label.clone(),
                        value: value.clone(),
                    });
                if this.settings.external.server.is_empty() {
                    this.settings.external.server = value;
                }
                this.settings.save();
                this.preset_label_input
                    .update(cx, |state, cx| state.set_value("", window, cx));
                this.preset_value_input
                    .update(cx, |state, cx| state.set_value("", window, cx));
                cx.notify();
            }))
            .child(Icon::new(IconName::Plus).size(px(13.)))
            .child(t!("settings.external.add").to_string())
            .into_any_element();
        let add_row =
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(10.))
                .py(px(6.))
                .rounded(px(6.))
                .border_1()
                .border_dashed()
                .border_color(rgba(palette.border_strong))
                .child(div().flex_none().max_w(px(140.)).w(px(140.)).child(
                    controls::text_field_sized(self, &self.preset_label_input, 30.),
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(controls::text_field_sized(
                            self,
                            &self.preset_value_input,
                            30.,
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
                        .gap(px(6.))
                        .children(preset_rows)
                        .child(empty)
                        .child(add_row),
                )
                .into_any_element(),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(login_card)
            .child(preset_card)
            .into_any_element()
    }
}
