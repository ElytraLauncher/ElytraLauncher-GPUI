use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::settings::download as download_settings;
use crate::ui::components::controls;
use crate::ui::ds::field::{FieldRow, FieldRowStyle, field_row};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn download_network_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let dl = self.settings.download.clone();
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
        let threads_slider = controls::slider(self, &self.download.threads_slider, false);
        let speed_slider = controls::slider(self, &self.download.speed_slider, false);
        let speed_label = if dl.max_speed_kb == 0 {
            t!("settings.download.unlimited").to_string()
        } else if dl.max_speed_kb >= 1024 {
            format!("{:.1} MB/s", dl.max_speed_kb as f32 / 1024.0)
        } else {
            format!("{} KB/s", dl.max_speed_kb)
        };
        let auto_note = Text::new(t!("settings.download.autoNote"))
            .tone(TextTone::Tertiary)
            .size(TextSize::Xs)
            .line_height(font::LH_NORMAL)
            .ml(px(size::LABEL_W + spacing::N14))
            .pb(px(spacing::N4));

        let mut rows = vec![
            field_row(
                self,
                FieldRow::new(t!("settings.download.network").to_string(), network_select)
                    .style(FieldRowStyle::Download),
            ),
            field_row(
                self,
                FieldRow::new(
                    t!("settings.download.translate").to_string(),
                    translate_select,
                )
                .style(FieldRowStyle::Download),
            ),
            field_row(
                self,
                FieldRow::new(
                    t!("settings.download.releaseOnlyLabel").to_string(),
                    release_only.into_any_element(),
                )
                .style(FieldRowStyle::Download),
            ),
        ];
        if dl.source_mode != "mirror_only" {
            rows.push(field_row(
                self,
                FieldRow::new(
                    t!("settings.download.threads").to_string(),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .child(threads_slider)
                        .child(
                            Text::new(format!("{} / 256", dl.concurrency))
                                .tone(TextTone::Secondary)
                                .size(TextSize::Sm)
                                .w(px(size::VALUE_W))
                                .flex_none()
                                .text_align(gpui_kit::TextAlign::Right),
                        )
                        .into_any_element(),
                )
                .style(FieldRowStyle::Download),
            ));
        }
        rows.push(field_row(
            self,
            FieldRow::new(
                t!("settings.download.speedLimit").to_string(),
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(speed_slider)
                    .child(
                        Text::new(speed_label)
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .w(px(size::VALUE_W))
                            .flex_none()
                            .text_align(gpui_kit::TextAlign::Right),
                    )
                    .into_any_element(),
            )
            .style(FieldRowStyle::Download),
        ));
        if dl.source_mode == "auto" {
            rows.push(auto_note.into_any_element());
        }
        rows
    }
}
