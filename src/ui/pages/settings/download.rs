//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::settings::download as download_settings;
use crate::ui::theme::*;

use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::components::controls;
use crate::ui::components::feedback::{AlertTone, status_line};
use crate::ui::components::field::{FieldRow, FieldRowStyle, field_row};
use crate::ui::components::link::text_link;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::format::format_error_text;
use crate::ui::motion::HoverConfig;
use elytra_domain::game::community::CurseForgeKeySource;

impl Shell {
    pub(crate) fn settings_download_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let dl = self.settings.download.clone();
        let source_options = || {
            vec![
                (
                    t!("settings.download.sourceMode.auto.label").to_string(),
                    t!("settings.download.sourceMode.auto.desc").to_string(),
                ),
                (
                    t!("settings.download.sourceMode.officialOnly.label").to_string(),
                    t!("settings.download.sourceMode.officialOnly.desc").to_string(),
                ),
                (
                    t!("settings.download.sourceMode.mirrorOnly.label").to_string(),
                    t!("settings.download.sourceMode.mirrorOnly.desc").to_string(),
                ),
            ]
        };
        let source_label = |mode: &str| -> String {
            match mode {
                "official_only" => {
                    t!("settings.download.sourceMode.officialOnly.label").to_string()
                }
                "mirror_only" => t!("settings.download.sourceMode.mirrorOnly.label").to_string(),
                "custom" => t!("settings.download.masterCustom").to_string(),
                _ => t!("settings.download.sourceMode.auto.label").to_string(),
            }
        };
        let master_mode = if dl.source_mode == dl.community_mode && dl.source_mode == dl.jdk_mode {
            dl.source_mode.clone()
        } else {
            "custom".to_string()
        };
        let master_select = controls::select_field_desc(
            self,
            "dl-master",
            source_label(&master_mode),
            source_options(),
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "official_only", "mirror_only"];
                let value = values[index];
                this.settings.download.source_mode = value.into();
                this.settings.download.community_mode = value.into();
                this.settings.download.jdk_mode = value.into();
                this.settings.save();
                download_settings::sync(&this.game_dir);
                cx.notify();
            }),
            cx,
        );
        let detail_open = self.dl_detail_open;
        let detail_closing = self.dl_detail_closing;
        let detail_toggle = self
            .hoverable(
                "dl-detail-toggle",
                HoverConfig::new()
                    .bg(color::TRANSPARENT, color::TRANSPARENT)
                    .border(self.palette.border_default, self.palette.brand)
                    .radius(radius::SM),
                cx,
            )
            .flex()
            .items_center()
            .justify_center()
            .size(px(size::SMALL_BUTTON))
            .flex_none()
            .rounded(px(radius::SM))
            .tip(t!("settings.download.adjustDetail"))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .cursor_pointer()
            .text_color(rgba(self.palette.text_tertiary))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    if this.dl_detail_open {
                        this.close_dl_detail(cx);
                    } else {
                        this.dl_detail_closing = false;
                        this.dl_detail_open = true;
                        cx.notify();
                    }
                }),
            )
            .child(
                Icon::new(IconName::SlidersHorizontal)
                    .size(px(size::ICON_SM))
                    .text_color(if detail_open {
                        rgba(self.palette.brand)
                    } else {
                        rgba(self.palette.text_tertiary)
                    }),
            );
        let game_select = controls::select_field_desc(
            self,
            "dl-game",
            source_label(&dl.source_mode),
            source_options(),
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "official_only", "mirror_only"];
                this.settings.download.source_mode = values[index].into();
                this.settings.save();
                download_settings::sync(&this.game_dir);
                cx.notify();
            }),
            cx,
        );
        let community_select = controls::select_field_desc(
            self,
            "dl-community",
            match dl.community_mode.as_str() {
                "official_only" => {
                    t!("settings.download.communityMode.officialOnly.label").to_string()
                }
                "mirror_only" => t!("settings.download.communityMode.mirrorOnly.label").to_string(),
                _ => t!("settings.download.communityMode.auto.label").to_string(),
            },
            vec![
                (
                    t!("settings.download.communityMode.auto.label").to_string(),
                    t!("settings.download.communityMode.auto.desc").to_string(),
                ),
                (
                    t!("settings.download.communityMode.officialOnly.label").to_string(),
                    t!("settings.download.communityMode.officialOnly.desc").to_string(),
                ),
                (
                    t!("settings.download.communityMode.mirrorOnly.label").to_string(),
                    t!("settings.download.communityMode.mirrorOnly.desc").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "official_only", "mirror_only"];
                this.settings.download.community_mode = values[index].into();
                this.settings.save();
                download_settings::sync(&this.game_dir);
                cx.notify();
            }),
            cx,
        );
        let jdk_select = controls::select_field_desc(
            self,
            "dl-jdk",
            match dl.jdk_mode.as_str() {
                "official_only" => t!("settings.download.jdkMode.officialOnly.label").to_string(),
                "mirror_only" => t!("settings.download.jdkMode.mirrorOnly.label").to_string(),
                _ => t!("settings.download.jdkMode.auto.label").to_string(),
            },
            vec![
                (
                    t!("settings.download.jdkMode.auto.label").to_string(),
                    t!("settings.download.jdkMode.auto.desc").to_string(),
                ),
                (
                    t!("settings.download.jdkMode.officialOnly.label").to_string(),
                    t!("settings.download.jdkMode.officialOnly.desc").to_string(),
                ),
                (
                    t!("settings.download.jdkMode.mirrorOnly.label").to_string(),
                    t!("settings.download.jdkMode.mirrorOnly.desc").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "official_only", "mirror_only"];
                this.settings.download.jdk_mode = values[index].into();
                this.settings.save();
                download_settings::sync(&this.game_dir);
                cx.notify();
            }),
            cx,
        );
        let network_select = controls::select_field_desc(
            self,
            "dl-network",
            match dl.network_mode.as_str() {
                "system" => t!("settings.download.networkMode.system.label").to_string(),
                "direct" => t!("settings.download.networkMode.direct.label").to_string(),
                _ => t!("settings.download.networkMode.auto.label").to_string(),
            },
            vec![
                (
                    t!("settings.download.networkMode.auto.label").to_string(),
                    t!("settings.download.networkMode.auto.desc").to_string(),
                ),
                (
                    t!("settings.download.networkMode.system.label").to_string(),
                    t!("settings.download.networkMode.system.desc").to_string(),
                ),
                (
                    t!("settings.download.networkMode.direct.label").to_string(),
                    t!("settings.download.networkMode.direct.desc").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "system", "direct"];
                this.settings.download.network_mode = values[index].into();
                this.settings.save();
                download_settings::sync(&this.game_dir);
                cx.notify();
            }),
            cx,
        );
        let translate_select = controls::select_field_desc(
            self,
            "dl-translate",
            match dl.translate_mode.as_str() {
                "en" => t!("settings.download.translateMode.en.label").to_string(),
                _ => t!("settings.download.translateMode.zh.label").to_string(),
            },
            vec![
                (
                    t!("settings.download.translateMode.zh.label").to_string(),
                    t!("settings.download.translateMode.zh.desc").to_string(),
                ),
                (
                    t!("settings.download.translateMode.en.label").to_string(),
                    t!("settings.download.translateMode.en.desc").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                this.settings.download.translate_mode = if index == 1 { "en" } else { "zh" }.into();
                this.settings.save();
                download_settings::sync(&this.game_dir);
                cx.notify();
            }),
            cx,
        );
        let release_only = controls::check_toggle(
            self,
            SharedString::from("dl-release"),
            dl.show_release_only,
            t!("settings.download.releaseOnly").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.settings.download.show_release_only = !this.settings.download.show_release_only;
            this.settings.save();
            download_settings::sync(&this.game_dir);
            cx.notify();
        }));
        let threads_slider = controls::slider(self, &self.threads_slider, false);
        let speed_slider = controls::slider(self, &self.speed_slider, false);
        let speed_label = if dl.max_speed_kb == 0 {
            t!("settings.download.unlimited").to_string()
        } else if dl.max_speed_kb >= 1024 {
            format!("{:.1} MB/s", dl.max_speed_kb as f32 / 1024.0)
        } else {
            format!("{} KB/s", dl.max_speed_kb)
        };
        let key_ready = !self.cf_key_input.read(cx).value().trim().is_empty();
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
        let save_key = ui_button(self, "cf-save", ButtonTone::Primary, !key_ready, cx)
            .h(px(size::INPUT_H))
            .px(px(spacing::N12))
            .flex_none()
            .activate(cx, |this, window, cx| {
                let key = this.cf_key_input.read(cx).value().trim().to_string();
                if key.is_empty() {
                    return;
                }
                match elytra_domain::game::community::set_curseforge_key(&key) {
                    Ok(()) => {
                        this.settings.download.curseforge_key.clear();
                        this.settings.save();
                        this.download_error = None;
                        this.cf_key_input
                            .update(cx, |state, cx| state.set_value("", window, cx));
                        this.push_sys_log(t!("settings.download.curseforgeKey.saved").to_string());
                        this.show_toast(
                            t!("settings.download.curseforgeKey.saved").to_string(),
                            cx,
                        );
                    }
                    Err(error) => {
                        let message = format_error_text(&error.to_string());
                        this.download_error = Some(error.to_string());
                        this.show_toast(message, cx);
                    }
                }
                cx.notify();
            })
            .child(t!("settings.download.curseforgeKey.save").to_string());
        let clear_key = if key_source == CurseForgeKeySource::User {
            Some(
                ui_button(self, "cf-clear", ButtonTone::Secondary, false, cx)
                    .h(px(size::INPUT_H))
                    .px(px(spacing::N12))
                    .flex_none()
                    .activate(cx, |this, _, cx| {
                        match elytra_domain::game::community::clear_curseforge_key() {
                            Ok(()) => {
                                this.download_error = None;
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
                                this.download_error = Some(error.to_string());
                                this.show_toast(message, cx);
                            }
                        }
                        cx.notify();
                    })
                    .child(t!("settings.download.curseforgeKey.clear").to_string())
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
                    .child(controls::text_field_masked(self, &self.cf_key_input)),
            )
            .child(save_key);
        let key_field = if let Some(clear_key) = clear_key {
            key_field.child(clear_key)
        } else {
            key_field
        }
        .into_any_element();
        let key_hint = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .ml(px(size::LABEL_W + spacing::N14))
            .pb(px(spacing::N4))
            .text_size(px(font::XXS))
            .text_color(rgba(self.palette.text_secondary))
            .child(t!("settings.download.curseforgeKey.hint").to_string())
            .child(
                div()
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(key_source_label),
            )
            .child(text_link(
                self,
                "cf-get-key",
                t!("settings.download.curseforgeKey.getKey").to_string(),
                "https://console.curseforge.com/",
                false,
                cx,
            ));
        let auto_note = div()
            .ml(px(size::LABEL_W + spacing::N14))
            .pb(px(spacing::N4))
            .text_size(px(font::XS))
            .line_height(relative(font::LH_NORMAL))
            .text_color(rgba(self.palette.text_tertiary))
            .child(t!("settings.download.autoNote").to_string());

        let detail = if detail_open || detail_closing {
            div()
                .flex()
                .flex_col()
                .ml(px(spacing::N12))
                .pl(px(spacing::N14))
                .border_l_1()
                .border_color(rgba(self.palette.border_default))
                .child(field_row(
                    self,
                    FieldRow::new(t!("settings.download.gameSource").to_string(), game_select)
                        .style(FieldRowStyle::DownloadDetail),
                ))
                .child(field_row(
                    self,
                    FieldRow::new(
                        t!("settings.download.communitySource").to_string(),
                        community_select,
                    )
                    .style(FieldRowStyle::DownloadDetail),
                ))
                .child(field_row(
                    self,
                    FieldRow::new(t!("settings.download.jdkSource").to_string(), jdk_select)
                        .style(FieldRowStyle::DownloadDetail),
                ))
                .with_animation(
                    SharedString::from(if detail_open {
                        "dl-detail"
                    } else {
                        "dl-detail-out"
                    }),
                    Animation::new(motion::NORMAL).with_easing(motion::ease),
                    move |el, delta| {
                        if detail_open {
                            el.opacity(delta)
                        } else {
                            el.opacity(1.0 - delta)
                        }
                    },
                )
                .into_any_element()
        } else {
            div().into_any_element()
        };

        self.settings_card(
            t!("settings.download.title").to_string(),
            t!("settings.download.subtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .child(field_row(
                    self,
                    FieldRow::new(
                        t!("settings.download.source").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N14))
                            .child(div().flex_1().min_w(px(0.)).child(master_select))
                            .child(detail_toggle)
                            .into_any_element(),
                    )
                    .style(FieldRowStyle::Download),
                ))
                .child(detail)
                .child(field_row(
                    self,
                    FieldRow::new(
                        t!("settings.download.curseforgeKey.label").to_string(),
                        key_field,
                    )
                    .style(FieldRowStyle::Download),
                ))
                .child(key_hint)
                .child(field_row(
                    self,
                    FieldRow::new(t!("settings.download.network").to_string(), network_select)
                        .style(FieldRowStyle::Download),
                ))
                .child(field_row(
                    self,
                    FieldRow::new(
                        t!("settings.download.translate").to_string(),
                        translate_select,
                    )
                    .style(FieldRowStyle::Download),
                ))
                .child(field_row(
                    self,
                    FieldRow::new(
                        t!("settings.download.releaseOnlyLabel").to_string(),
                        release_only.into_any_element(),
                    )
                    .style(FieldRowStyle::Download),
                ))
                .child(if dl.source_mode == "mirror_only" {
                    div().into_any_element()
                } else {
                    field_row(
                        self,
                        FieldRow::new(
                            t!("settings.download.threads").to_string(),
                            div()
                                .flex()
                                .items_center()
                                .gap(px(spacing::N8))
                                .child(threads_slider)
                                .child(
                                    div()
                                        .w(px(size::VALUE_W))
                                        .flex_none()
                                        .text_size(px(font::SM))
                                        .text_color(rgba(self.palette.text_secondary))
                                        .text_align(gpui_kit::TextAlign::Right)
                                        .child(format!("{} / 256", dl.concurrency)),
                                )
                                .into_any_element(),
                        )
                        .style(FieldRowStyle::Download),
                    )
                })
                .child(field_row(
                    self,
                    FieldRow::new(
                        t!("settings.download.speedLimit").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(speed_slider)
                            .child(
                                div()
                                    .w(px(size::VALUE_W))
                                    .flex_none()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(self.palette.text_secondary))
                                    .text_align(gpui_kit::TextAlign::Right)
                                    .child(speed_label),
                            )
                            .into_any_element(),
                    )
                    .style(FieldRowStyle::Download),
                ))
                .child(if dl.source_mode == "auto" {
                    auto_note.into_any_element()
                } else {
                    div().into_any_element()
                })
                .child(if let Some(error) = &self.download_error {
                    status_line(self, AlertTone::Danger, format_error_text(error), None)
                } else {
                    div().into_any_element()
                })
                .into_any_element(),
        )
    }
}
