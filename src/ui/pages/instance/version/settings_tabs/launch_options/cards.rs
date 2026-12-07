use super::*;

const GC_MIN_W: f32 = 160.0;

impl Shell {
    pub(crate) fn launch_advanced_card(
        &self,
        draft: &elytra_domain::launcher::model::InstanceLaunchOptions,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let check = |id: &'static str, checked: bool, label: String, cx: &mut Context<Shell>| {
            controls::check_toggle(self, SharedString::from(id), checked, label, cx)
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
        let gc_value = match draft.gc_type {
            GcType::PreferZgc => "PreferZgc",
            GcType::PreferGenerationalZgc => "PreferGenerationalZgc",
            GcType::StandardG1Gc => "StandardG1Gc",
            GcType::TunedG1Gc => "TunedG1Gc",
            GcType::Parallel => "parallel",
            GcType::Serial => "serial",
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
                if let Some(draft) = this.instance.launch_draft.as_mut() {
                    draft.gc_type = match index {
                        0 => GcType::PreferZgc,
                        1 => GcType::PreferGenerationalZgc,
                        2 => GcType::StandardG1Gc,
                        4 => GcType::Custom,
                        _ => GcType::TunedG1Gc,
                    };
                    this.instance.launch_saved = false;
                    this.schedule_instance_launch_save(cx);
                }
                cx.notify();
            }),
            cx,
        );

        let wrapper = check(
            "instance-launch-wrapper",
            draft.disable_launch_wrapper,
            t!("settings.jdk.disableWrapper").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(draft) = this.instance.launch_draft.as_mut() {
                draft.disable_launch_wrapper = !draft.disable_launch_wrapper;
                this.instance.launch_saved = false;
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
            if let Some(draft) = this.instance.launch_draft.as_mut() {
                draft.disable_lwjgl_unsafe_agent = !draft.disable_lwjgl_unsafe_agent;
                this.instance.launch_saved = false;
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
            if let Some(draft) = this.instance.launch_draft.as_mut() {
                draft.use_high_performance_gpu = !draft.use_high_performance_gpu;
                this.instance.launch_saved = false;
                this.schedule_instance_launch_save(cx);
            }
            cx.notify();
        }));
        setup_card(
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
                                input: &self.instance.jvm_arg_input,
                                items: &draft.jvm_args,
                                scroll: &self.instance.jvm_args_scroll,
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
                                input: &self.instance.game_arg_input,
                                items: &draft.game_args,
                                scroll: &self.instance.game_args_scroll,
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
                        div()
                            .w(relative(0.2))
                            .min_w(px(GC_MIN_W))
                            .max_w(px(size::FIELD_MAX_W_MD))
                            .child(gc_select)
                            .into_any_element(),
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
        )
    }

    pub(crate) fn launch_memory_card(
        &self,
        draft: &elytra_domain::launcher::model::InstanceLaunchOptions,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let check = |id: &'static str, checked: bool, label: String, cx: &mut Context<Shell>| {
            controls::check_toggle(self, SharedString::from(id), checked, label, cx)
        };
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
        let mem_slider = controls::slider(self, &self.instance.launch_mem_slider, mem_auto);
        let (auto_min, auto_max) = auto_memory_range(&self.memory_base_dir());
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

        setup_card(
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
                                Text::new(mem_min_label)
                                    .tone(TextTone::Secondary)
                                    .size(TextSize::Sm)
                                    .flex_none(),
                            )
                            .child(mem_slider)
                            .child(
                                Text::new(mem_value.clone())
                                    .tone(TextTone::Secondary)
                                    .size(TextSize::Sm)
                                    .flex_none(),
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
                                        Text::new(t!(
                                            "settings.launch.memoryUsed",
                                            size = format!(
                                                "{:.1} GB",
                                                (mem_total - mem_avail) as f32 / 1024.0
                                            )
                                        ))
                                        .tone(TextTone::Tertiary)
                                        .size(TextSize::Xs)
                                        .absolute()
                                        .left_0(),
                                    )
                                    .child(
                                        Text::new(t!(
                                            "settings.launch.memoryGame",
                                            size = mem_value.clone()
                                        ))
                                        .tone(TextTone::Tertiary)
                                        .size(TextSize::Xs)
                                        .absolute()
                                        .left(relative(used_pct.clamp(0.04, 0.96))),
                                    )
                                    .child(
                                        Text::new(t!(
                                            "settings.launch.memoryFree",
                                            size = format!(
                                                "{:.1} GB",
                                                mem_avail.saturating_sub(mem_max) as f32 / 1024.0
                                            )
                                        ))
                                        .tone(TextTone::Tertiary)
                                        .size(TextSize::Xs)
                                        .absolute()
                                        .right_0(),
                                    ),
                            )
                            .child(StackedProgress::new(
                                "launch-options-mem-bar",
                                size::MEM_BAR_H,
                                vec![
                                    ProgressSegment {
                                        percent: used_pct,
                                        tone: ProgressTone::Danger,
                                    },
                                    ProgressSegment {
                                        percent: game_pct,
                                        tone: ProgressTone::Success,
                                    },
                                ],
                            ))
                            .child(
                                Text::new(format!(
                                    "{:.1} GB / {:.1} GB",
                                    (mem_total - mem_avail) as f32 / 1024.0,
                                    mem_total as f32 / 1024.0
                                ))
                                .tone(TextTone::Secondary)
                                .size(TextSize::Sm),
                            ),
                    )
                    .into_any_element(),
            },
        )
    }
}
