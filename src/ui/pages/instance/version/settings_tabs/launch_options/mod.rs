//! 启动选项：实例级启动参数快照（跟随全局或单独配置）。

use crate::ui::ds::icon::IconName;
use crate::ui::ds::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::model::versions::VersionEntry;
use crate::app::{Shell, auto_memory_range, memory_info};
use crate::mc::minecraft_languages_data::{MINECRAFT_LANGUAGES, minecraft_language_label};
use crate::ui::components::args_editor::{ArgsEditorSpec, args_editor};
use crate::ui::components::controls;
use crate::ui::components::setup_card::{SetupCardSpec, setup_card};
use crate::ui::ds::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::ds::progress::{ProgressSegment, ProgressTone, StackedProgress};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

use elytra_domain::jdk::model::JdkSelection;
use elytra_domain::launcher::model::{GcType, MemoryMode, ProcessPriority, WindowSize};

const WIN_FIELD_MIN_W: f32 = 76.0;
const WIN_FIELD_MAX_W: f32 = 120.0;

mod cards;

impl Shell {
    pub(crate) fn settings_launch_options_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let follow = self.instance.launch_draft.is_none();
        let header_actions = if follow {
            None
        } else {
            let reset_id = version.id.clone();
            let reset = action_button(
                "instance-launch-reset",
                Some(IconName::RefreshCw),
                t!("settings.version.setup.launch.reset").to_string(),
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.reset_instance_launch(&reset_id, window, cx);
            }));
            Some(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(reset)
                    .into_any_element(),
            )
        };
        let mut page = super::page_container();
        if follow {
            let customize = action_button(
                "instance-launch-customize",
                None,
                t!("settings.version.setup.launch.customize").to_string(),
                ButtonTone::Primary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.customize_instance_launch(window, cx);
            }));
            page = page.child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.launch.title").to_string(),
                    desc: Some(t!("settings.version.setup.launch.followGlobalDesc").to_string()),
                    actions: None,
                    flush: false,
                    fill: false,
                    body: div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(spacing::N12))
                        .child(
                            Text::new(t!("settings.version.setup.launch.followGlobal"))
                                .tone(TextTone::Secondary)
                                .size(TextSize::Sm),
                        )
                        .child(customize)
                        .into_any_element(),
                },
            ));
            return page.into_any_element();
        }

        let Some(draft) = self.instance.launch_draft.clone() else {
            return page.into_any_element();
        };
        let field = |label: String, control: AnyElement| {
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N12))
                .child(
                    Text::new(label)
                        .tone(TextTone::Secondary)
                        .size(TextSize::Base)
                        .w(px(size::LABEL_W))
                        .flex_none(),
                )
                .child(div().flex_1().min_w(px(0.)).child(control))
        };
        let java_value = match &draft.java {
            JdkSelection::Manual { path } => path.clone(),
            _ => "__auto__".to_string(),
        };
        let mut java_options = vec![(
            "__auto__".to_string(),
            t!("settings.jdk.autoLabel").to_string(),
        )];
        for jdk in &self.jdk.list {
            java_options.push((
                jdk.path.clone(),
                format!("{} · {}", jdk.version, jdk.vendor),
            ));
        }
        if java_value != "__auto__" && !java_options.iter().any(|(path, _)| path == &java_value) {
            java_options.push((java_value.clone(), java_value.clone()));
        }
        let java_paths: Vec<String> = java_options.iter().map(|(path, _)| path.clone()).collect();
        let java_select = controls::select_field(
            self,
            "instance-launch-java",
            if java_value == "__auto__" {
                t!("settings.jdk.autoLabel").to_string()
            } else {
                self.jdk
                    .list
                    .iter()
                    .find(|jdk| jdk.path == java_value)
                    .map(|jdk| format!("{} · {}", jdk.version, jdk.vendor))
                    .unwrap_or_else(|| java_value.clone())
            },
            java_options,
            std::rc::Rc::new(move |index, this, cx| {
                if let Some(draft) = this.instance.launch_draft.as_mut() {
                    draft.java = if index == 0 {
                        JdkSelection::Auto
                    } else {
                        JdkSelection::Manual {
                            path: java_paths.get(index).cloned().unwrap_or_default(),
                        }
                    };
                    this.instance.launch_saved = false;
                    this.schedule_instance_launch_save(cx);
                }
                cx.notify();
            }),
            cx,
        );

        let priority_value = match draft.process_priority {
            ProcessPriority::Low => "Low",
            ProcessPriority::Normal => "Normal",
            ProcessPriority::High => "High",
            ProcessPriority::RealTime => "RealTime",
        };
        let priority_select = controls::select_field(
            self,
            "instance-launch-priority",
            t!(match priority_value {
                "Low" => "settings.launch.priorityLow",
                "High" => "settings.launch.priorityHigh",
                "RealTime" => "settings.launch.priorityRealtime",
                _ => "settings.launch.priorityNormal",
            })
            .to_string(),
            vec![
                ("0".into(), t!("settings.launch.priorityLow").to_string()),
                ("1".into(), t!("settings.launch.priorityNormal").to_string()),
                ("2".into(), t!("settings.launch.priorityHigh").to_string()),
                (
                    "3".into(),
                    t!("settings.launch.priorityRealtime").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                if let Some(draft) = this.instance.launch_draft.as_mut() {
                    draft.process_priority = match index {
                        0 => ProcessPriority::Low,
                        2 => ProcessPriority::High,
                        3 => ProcessPriority::RealTime,
                        _ => ProcessPriority::Normal,
                    };
                    this.instance.launch_saved = false;
                    this.schedule_instance_launch_save(cx);
                }
                cx.notify();
            }),
            cx,
        );

        let win_custom = matches!(draft.window_size, WindowSize::Custom(..));
        let win_select = controls::select_field(
            self,
            "instance-launch-win",
            if win_custom {
                t!("settings.launch.windowCustom").to_string()
            } else {
                t!("settings.launch.windowDefault").to_string()
            },
            vec![
                ("0".into(), t!("settings.launch.windowDefault").to_string()),
                ("1".into(), t!("settings.launch.windowCustom").to_string()),
            ],
            std::rc::Rc::new(|index, this, cx| {
                if let Some(draft) = this.instance.launch_draft.as_mut() {
                    draft.window_size = if index == 1 {
                        WindowSize::Custom(1280, 720)
                    } else {
                        WindowSize::Default
                    };
                    this.instance.launch_saved = false;
                    this.schedule_instance_launch_save(cx);
                }
                cx.notify();
            }),
            cx,
        );

        let language = draft.game_language.clone();
        let mut language_options: Vec<(String, String)> = MINECRAFT_LANGUAGES
            .iter()
            .map(|lang| (lang.code.to_string(), minecraft_language_label(lang.code)))
            .collect();
        if !language_options.iter().any(|(code, _)| code == &language) {
            language_options.insert(0, (language.clone(), language.clone()));
        }
        let language_codes: Vec<String> = language_options
            .iter()
            .map(|(code, _)| code.clone())
            .collect();
        let language_select = controls::select_field(
            self,
            "instance-launch-lang",
            minecraft_language_label(&language),
            language_options,
            std::rc::Rc::new(move |index, this, cx| {
                if let Some(draft) = this.instance.launch_draft.as_mut() {
                    if let Some(code) = language_codes.get(index) {
                        draft.game_language = code.clone();
                    }
                    this.instance.launch_saved = false;
                    this.schedule_instance_launch_save(cx);
                }
                cx.notify();
            }),
            cx,
        );

        let check = |id: &'static str, checked: bool, label: String, cx: &mut Context<Shell>| {
            controls::check_toggle(self, SharedString::from(id), checked, label, cx)
        };
        let verify = check(
            "instance-launch-verify",
            draft.verify_ssl,
            t!("settings.launch.verifySsl").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(draft) = this.instance.launch_draft.as_mut() {
                draft.verify_ssl = !draft.verify_ssl;
                this.instance.launch_saved = false;
                this.schedule_instance_launch_save(cx);
            }
            cx.notify();
        }));
        let optimize = check(
            "instance-launch-mem-opt",
            draft.pre_launch_memory_optimize,
            t!("settings.launch.memoryOptimize").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(draft) = this.instance.launch_draft.as_mut() {
                draft.pre_launch_memory_optimize = !draft.pre_launch_memory_optimize;
                this.instance.launch_saved = false;
                this.schedule_instance_launch_save(cx);
            }
            cx.notify();
        }));
        let win_extra = if win_custom {
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .child(
                    div()
                        .w(relative(0.12))
                        .min_w(px(WIN_FIELD_MIN_W))
                        .max_w(px(WIN_FIELD_MAX_W))
                        .child(controls::text_field(
                            self,
                            &self.instance.launch_width_input,
                        )),
                )
                .child(div().text_size(px(font::SM)).child("×"))
                .child(
                    div()
                        .w(relative(0.12))
                        .min_w(px(WIN_FIELD_MIN_W))
                        .max_w(px(WIN_FIELD_MAX_W))
                        .child(controls::text_field(
                            self,
                            &self.instance.launch_height_input,
                        )),
                )
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let save_state = if self.instance.launch_saving {
            Text::new(t!("settings.version.setup.launch.saving"))
                .tone(TextTone::Tertiary)
                .size(TextSize::Xs)
                .into_any_element()
        } else if self.instance.launch_saved {
            Text::new(t!("settings.version.setup.launch.saved"))
                .tone(TextTone::Success)
                .size(TextSize::Xs)
                .into_any_element()
        } else {
            div().into_any_element()
        };

        page.child(setup_card(
            self,
            SetupCardSpec {
                title: t!("settings.version.setup.launch.title").to_string(),
                desc: Some(t!("settings.version.setup.launch.customized").to_string()),
                actions: header_actions,
                flush: false,
                fill: false,
                body: div().child(save_state).into_any_element(),
            },
        ))
        .child(setup_card(
            self,
            SetupCardSpec {
                title: t!("settings.version.setup.launch.javaTitle").to_string(),
                desc: Some(t!("settings.version.setup.launch.javaDesc").to_string()),
                actions: None,
                flush: false,
                fill: false,
                body: div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(size::FIELD_MIN_W_LG))
                            .max_w(px(size::FIELD_MAX_W_XL))
                            .child(java_select),
                    )
                    .child(
                        action_button(
                            "instance-launch-java-refresh",
                            Some(IconName::RefreshCw),
                            t!("settings.jdk.refresh").to_string(),
                            ButtonTone::Secondary,
                            ButtonSize::Sm,
                            self.jdk.loading,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_jdks(cx))),
                    )
                    .into_any_element(),
            },
        ))
        .child(setup_card(
            self,
            SetupCardSpec {
                title: t!("settings.version.setup.launch.gameTitle").to_string(),
                desc: Some(t!("settings.launch.subtitle").to_string()),
                actions: None,
                flush: false,
                fill: false,
                body: div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N12))
                    .child(field(
                        t!("settings.launch.windowTitle").to_string(),
                        controls::text_field(self, &self.instance.launch_title_input),
                    ))
                    .child(field(
                        t!("settings.launch.priority").to_string(),
                        div()
                            .w(relative(0.2))
                            .min_w(px(size::FIELD_MIN_W))
                            .max_w(px(size::FIELD_MAX_W))
                            .child(priority_select)
                            .into_any_element(),
                    ))
                    .child(field(
                        t!("settings.launch.windowSize").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(
                                div()
                                    .w(relative(0.2))
                                    .min_w(px(size::FIELD_MIN_W))
                                    .max_w(px(size::FIELD_MAX_W))
                                    .child(win_select),
                            )
                            .child(win_extra)
                            .into_any_element(),
                    ))
                    .child(field(
                        t!("settings.launch.gameLanguage").to_string(),
                        div()
                            .flex_1()
                            .min_w(px(size::FIELD_MIN_W_LG))
                            .max_w(px(size::FIELD_MAX_W_XL))
                            .child(language_select)
                            .into_any_element(),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N16))
                            .child(verify)
                            .child(optimize),
                    )
                    .into_any_element(),
            },
        ))
        .child(self.launch_memory_card(&draft, cx))
        .child(self.launch_advanced_card(&draft, cx))
        .id("instance-launch-scroll")
        .overflow_y_scrollbar()
        .into_any_element()
    }
}
