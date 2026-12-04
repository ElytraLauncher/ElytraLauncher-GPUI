use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::settings::download as download_settings;
use crate::ui::components::controls;
use crate::ui::ds::divider::Divider;
use crate::ui::ds::field::{FieldRow, FieldRowStyle, field_row};
use crate::ui::ds::icon::IconName;
use crate::ui::ds::icon_button::{IconButton, IconButtonTone};
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn download_source_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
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
        let detail_open = self.download.detail_open;
        let detail_closing = self.download.detail_closing;
        let detail_toggle = IconButton::new("dl-detail-toggle", IconName::SlidersHorizontal)
            .tone(if detail_open {
                IconButtonTone::Brand
            } else {
                IconButtonTone::Neutral
            })
            .active(detail_open)
            .size(size::SMALL_BUTTON)
            .tooltip(t!("settings.download.adjustDetail"))
            .on_click(cx.listener(|this, _, _, cx| {
                if this.download.detail_open {
                    this.close_dl_detail(cx);
                } else {
                    this.download.detail_closing = false;
                    this.download.detail_open = true;
                    cx.notify();
                }
            }));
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
        let detail = if detail_open || detail_closing {
            div()
                .flex()
                .ml(px(spacing::N12))
                .gap(px(spacing::N14))
                .child(Divider::vertical())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(px(0.))
                        .child(field_row(
                            self,
                            FieldRow::new(
                                t!("settings.download.gameSource").to_string(),
                                game_select,
                            )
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
                            FieldRow::new(
                                t!("settings.download.jdkSource").to_string(),
                                jdk_select,
                            )
                            .style(FieldRowStyle::DownloadDetail),
                        )),
                )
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

        vec![
            field_row(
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
            ),
            detail,
        ]
    }
}
