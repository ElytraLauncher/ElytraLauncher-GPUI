//! 启动选项：实例级启动参数快照（跟随全局或单独配置）。

use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{Shell, auto_memory_range, memory_info};
use crate::ui::components::args_editor::{ArgsEditorSpec, args_editor};
use crate::ui::components::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::components::controls;
use crate::ui::components::progress::{ProgressSegment, stacked_progress_bar};
use crate::ui::components::setup_card::{SetupCardSpec, setup_card};
use crate::ui::theme::*;

use elytra_domain::jdk::model::JdkSelection;
use elytra_domain::launcher::model::{GcType, MemoryMode, ProcessPriority, WindowSize};

impl Shell {
    pub(crate) fn settings_launch_options_page(
        &self,
        version: &crate::app::model::versions::VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let follow = self.instance_launch_draft.is_none();
        let header_actions = if follow {
            None
        } else {
            let reset_id = version.id.clone();
            let reset = action_button(
                self,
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
                self,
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
                            div()
                                .text_size(px(font::SM))
                                .text_color(rgba(self.palette.text_secondary))
                                .child(
                                    t!("settings.version.setup.launch.followGlobal").to_string(),
                                ),
                        )
                        .child(customize)
                        .into_any_element(),
                },
            ));
            return page.into_any_element();
        }

        let Some(draft) = self.instance_launch_draft.clone() else {
            return page.into_any_element();
        };
        let field = |label: String, control: AnyElement| {
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N12))
                .child(
                    div()
                        .w(px(size::LABEL_W))
                        .flex_none()
                        .text_size(px(font::BASE))
                        .text_color(rgba(self.palette.text_secondary))
                        .child(label),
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
        for jdk in &self.jdk_list {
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
                self.jdk_list
                    .iter()
                    .find(|jdk| jdk.path == java_value)
                    .map(|jdk| format!("{} · {}", jdk.version, jdk.vendor))
                    .unwrap_or_else(|| java_value.clone())
            },
            java_options,
            std::rc::Rc::new(move |index, this, cx| {
                if let Some(draft) = this.instance_launch_draft.as_mut() {
                    draft.java = if index == 0 {
                        JdkSelection::Auto
                    } else {
                        JdkSelection::Manual {
                            path: java_paths.get(index).cloned().unwrap_or_default(),
                        }
                    };
                    this.instance_launch_saved = false;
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
                if let Some(draft) = this.instance_launch_draft.as_mut() {
                    draft.process_priority = match index {
                        0 => ProcessPriority::Low,
                        2 => ProcessPriority::High,
                        3 => ProcessPriority::RealTime,
                        _ => ProcessPriority::Normal,
                    };
                    this.instance_launch_saved = false;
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
                if let Some(draft) = this.instance_launch_draft.as_mut() {
                    draft.window_size = if index == 1 {
                        WindowSize::Custom(1280, 720)
                    } else {
                        WindowSize::Default
                    };
                    this.instance_launch_saved = false;
                    this.schedule_instance_launch_save(cx);
                }
                cx.notify();
            }),
            cx,
        );

        let language = draft.game_language.clone();
        let mut language_options: Vec<(String, String)> =
            crate::tools::minecraft_languages_data::MINECRAFT_LANGUAGES
                .iter()
                .map(|lang| {
                    (
                        lang.code.to_string(),
                        crate::tools::minecraft_languages_data::minecraft_language_label(lang.code),
                    )
                })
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
            crate::tools::minecraft_languages_data::minecraft_language_label(&language),
            language_options,
            std::rc::Rc::new(move |index, this, cx| {
                if let Some(draft) = this.instance_launch_draft.as_mut() {
                    if let Some(code) = language_codes.get(index) {
                        draft.game_language = code.clone();
                    }
                    this.instance_launch_saved = false;
                    this.schedule_instance_launch_save(cx);
                }
                cx.notify();
            }),
            cx,
        );

        let gc_value = match draft.gc_type {
            GcType::PreferZgc => "PreferZgc",
            GcType::PreferGenerationalZgc => "PreferGenerationalZgc",
            GcType::StandardG1Gc => "StandardG1Gc",
            GcType::TunedG1Gc => "TunedG1Gc",
            GcType::Custom => "Custom",
        };
        let gc_select = controls::select_field(
            self,
            "instance-launch-gc",
            gc_value.to_string(),
            vec![
                ("PreferZgc".into(), "ZGC".into()),
                ("PreferGenerationalZgc".into(), "Generational ZGC".into()),
                ("StandardG1Gc".into(), "G1".into()),
                (
                    "TunedG1Gc".into(),
                    t!("settings.jdk.gc.tunedG1").to_string(),
                ),
                ("Custom".into(), t!("settings.jdk.gc.custom").to_string()),
            ],
            std::rc::Rc::new(|index, this, cx| {
                if let Some(draft) = this.instance_launch_draft.as_mut() {
                    draft.gc_type = match index {
                        0 => GcType::PreferZgc,
                        1 => GcType::PreferGenerationalZgc,
                        2 => GcType::StandardG1Gc,
                        4 => GcType::Custom,
                        _ => GcType::TunedG1Gc,
                    };
                    this.instance_launch_saved = false;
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
            if let Some(draft) = this.instance_launch_draft.as_mut() {
                draft.verify_ssl = !draft.verify_ssl;
                this.instance_launch_saved = false;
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
            if let Some(draft) = this.instance_launch_draft.as_mut() {
                draft.pre_launch_memory_optimize = !draft.pre_launch_memory_optimize;
                this.instance_launch_saved = false;
                this.schedule_instance_launch_save(cx);
            }
            cx.notify();
        }));
        let wrapper = check(
            "instance-launch-wrapper",
            draft.disable_launch_wrapper,
            t!("settings.jdk.disableWrapper").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(draft) = this.instance_launch_draft.as_mut() {
                draft.disable_launch_wrapper = !draft.disable_launch_wrapper;
                this.instance_launch_saved = false;
                this.schedule_instance_launch_save(cx);
            }
            cx.notify();
        }));
        let agent = check(
            "instance-launch-agent",
            draft.disable_lwjgl_unsafe_agent,
            t!("settings.jdk.disableAgent").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(draft) = this.instance_launch_draft.as_mut() {
                draft.disable_lwjgl_unsafe_agent = !draft.disable_lwjgl_unsafe_agent;
                this.instance_launch_saved = false;
                this.schedule_instance_launch_save(cx);
            }
            cx.notify();
        }));
        let high_gpu = check(
            "instance-launch-gpu",
            draft.use_high_performance_gpu,
            t!("settings.jdk.highGpu").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(draft) = this.instance_launch_draft.as_mut() {
                draft.use_high_performance_gpu = !draft.use_high_performance_gpu;
                this.instance_launch_saved = false;
                this.schedule_instance_launch_save(cx);
            }
            cx.notify();
        }));
        let mem_auto = matches!(draft.memory, MemoryMode::Auto);
        let mem_auto_toggle = check(
            "instance-launch-mem-auto",
            mem_auto,
            t!("settings.launch.memoryAuto").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.toggle_instance_launch_auto_memory(cx);
        }));
        let mem_slider = controls::slider(self, &self.instance_launch_mem_slider, mem_auto);
        let (auto_min, auto_max) = auto_memory_range();
        let (mem_total, mem_avail) = memory_info();
        let (mem_min, mem_max) = match draft.memory {
            MemoryMode::Auto => (draft.min_memory.unwrap_or(auto_min), auto_max),
            MemoryMode::Custom(max) => (draft.min_memory.unwrap_or(1024), max),
        };
        let mem_min_label = format!("{:.1} GB", mem_min as f32 / 1024.0);
        let mem_value = format!("{:.1} GB", mem_max as f32 / 1024.0);
        let used_pct = if mem_total > 0 {
            (mem_total - mem_avail) as f32 / mem_total as f32
        } else {
            0.0
        };
        let game_pct = if mem_total > 0 {
            (mem_max as f32 / mem_total as f32).min(1.0 - used_pct)
        } else {
            0.0
        };

        let win_extra = if win_custom {
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .child(div().w(px(96.)).child(controls::text_field(
                    self,
                    &self.instance_launch_width_input,
                )))
                .child(div().text_size(px(font::SM)).child("×"))
                .child(div().w(px(96.)).child(controls::text_field(
                    self,
                    &self.instance_launch_height_input,
                )))
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let save_state = if self.instance_launch_saving {
            div()
                .text_size(px(font::XS))
                .text_color(rgba(self.palette.text_tertiary))
                .child(t!("settings.version.setup.launch.saving").to_string())
                .into_any_element()
        } else if self.instance_launch_saved {
            div()
                .text_size(px(font::XS))
                .text_color(rgba(self.palette.success))
                .child(t!("settings.version.setup.launch.saved").to_string())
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
                    .child(div().w(px(320.)).child(java_select))
                    .child(
                        action_button(
                            self,
                            "instance-launch-java-refresh",
                            Some(IconName::RefreshCw),
                            t!("settings.jdk.refresh").to_string(),
                            ButtonTone::Secondary,
                            ButtonSize::Sm,
                            self.jdk_loading,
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
                        controls::text_field(self, &self.instance_launch_title_input),
                    ))
                    .child(field(
                        t!("settings.launch.priority").to_string(),
                        div().w(px(180.)).child(priority_select).into_any_element(),
                    ))
                    .child(field(
                        t!("settings.launch.windowSize").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(div().w(px(180.)).child(win_select))
                            .child(win_extra)
                            .into_any_element(),
                    ))
                    .child(field(
                        t!("settings.launch.gameLanguage").to_string(),
                        div().w(px(280.)).child(language_select).into_any_element(),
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
        .child(setup_card(
            self,
            SetupCardSpec {
                title: t!("settings.launch.memoryTitle").to_string(),
                desc: Some(t!("settings.launch.memorySubtitle").to_string()),
                actions: None,
                flush: false,
                fill: false,
                body: div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N16))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N12))
                            .h(px(size::BUTTON_H))
                            .child(mem_auto_toggle)
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(self.palette.text_secondary))
                                    .child(mem_min_label),
                            )
                            .child(mem_slider)
                            .child(
                                div()
                                    .flex_none()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(self.palette.text_secondary))
                                    .child(mem_value.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N6))
                            .child(
                                div()
                                    .relative()
                                    .h(px(size::MEM_LABEL_H))
                                    .child(
                                        div()
                                            .absolute()
                                            .left_0()
                                            .text_size(px(font::XS))
                                            .text_color(rgba(self.palette.text_tertiary))
                                            .child(
                                                t!(
                                                    "settings.launch.memoryUsed",
                                                    size = format!(
                                                        "{:.1} GB",
                                                        (mem_total - mem_avail) as f32 / 1024.0
                                                    )
                                                )
                                                .to_string(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .absolute()
                                            .left(relative(used_pct.clamp(0.04, 0.96)))
                                            .text_size(px(font::XS))
                                            .text_color(rgba(self.palette.text_tertiary))
                                            .child(
                                                t!(
                                                    "settings.launch.memoryGame",
                                                    size = mem_value.clone()
                                                )
                                                .to_string(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .absolute()
                                            .right_0()
                                            .text_size(px(font::XS))
                                            .text_color(rgba(self.palette.text_tertiary))
                                            .child(
                                                t!(
                                                    "settings.launch.memoryFree",
                                                    size = format!(
                                                        "{:.1} GB",
                                                        mem_avail.saturating_sub(mem_max) as f32
                                                            / 1024.0
                                                    )
                                                )
                                                .to_string(),
                                            ),
                                    ),
                            )
                            .child(stacked_progress_bar(
                                vec![
                                    ProgressSegment {
                                        percent: used_pct,
                                        color: self.palette.danger,
                                    },
                                    ProgressSegment {
                                        percent: game_pct,
                                        color: self.palette.success,
                                    },
                                ],
                                size::MEM_BAR_H,
                                self.palette.border_default,
                            ))
                            .child(
                                div()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(self.palette.text_secondary))
                                    .child(format!(
                                        "{:.1} GB / {:.1} GB",
                                        (mem_total - mem_avail) as f32 / 1024.0,
                                        mem_total as f32 / 1024.0
                                    )),
                            ),
                    )
                    .into_any_element(),
            },
        ))
        .child(setup_card(
            self,
            SetupCardSpec {
                title: t!("settings.version.setup.launch.advancedTitle").to_string(),
                desc: Some(t!("settings.version.setup.launch.advancedDesc").to_string()),
                actions: None,
                flush: false,
                fill: false,
                body: div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N12))
                    .child(field(
                        t!("settings.jdk.jvmArgs").to_string(),
                        args_editor(
                            self,
                            ArgsEditorSpec {
                                input: &self.instance_jvm_arg_input,
                                items: &draft.jvm_args,
                                scroll: &self.instance_jvm_args_scroll,
                                add_id: "instance-jvm-add",
                                list_id: "instance-jvm-list",
                                remove_prefix: "instance-jvm-remove",
                                on_add: std::rc::Rc::new(
                                    |this: &mut Shell,
                                     window: &mut Window,
                                     cx: &mut Context<Shell>| {
                                        this.add_instance_jvm_arg(window, cx);
                                    },
                                ),
                                on_remove: std::rc::Rc::new(
                                    |this: &mut Shell, index: usize, cx: &mut Context<Shell>| {
                                        this.remove_instance_jvm_arg(index, cx);
                                    },
                                ),
                            },
                            cx,
                        ),
                    ))
                    .child(field(
                        t!("settings.jdk.gameArgs").to_string(),
                        args_editor(
                            self,
                            ArgsEditorSpec {
                                input: &self.instance_game_arg_input,
                                items: &draft.game_args,
                                scroll: &self.instance_game_args_scroll,
                                add_id: "instance-game-add",
                                list_id: "instance-game-list",
                                remove_prefix: "instance-game-remove",
                                on_add: std::rc::Rc::new(
                                    |this: &mut Shell,
                                     window: &mut Window,
                                     cx: &mut Context<Shell>| {
                                        this.add_instance_game_arg(window, cx);
                                    },
                                ),
                                on_remove: std::rc::Rc::new(
                                    |this: &mut Shell, index: usize, cx: &mut Context<Shell>| {
                                        this.remove_instance_game_arg(index, cx);
                                    },
                                ),
                            },
                            cx,
                        ),
                    ))
                    .child(field(
                        t!("settings.jdk.memoryManagement").to_string(),
                        div().w(px(200.)).child(gc_select).into_any_element(),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N16))
                            .child(wrapper)
                            .child(agent)
                            .child(high_gpu),
                    )
                    .into_any_element(),
            },
        ))
        .id("instance-launch-scroll")
        .overflow_y_scrollbar()
        .into_any_element()
    }
}
