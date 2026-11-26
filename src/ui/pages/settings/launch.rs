//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{Shell, auto_memory_range, memory_info};
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::theme::*;

use crate::ui::components::controls;
use crate::ui::motion::HoverConfig;

impl Shell {
    pub(crate) fn settings_launch_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let priority = self.settings.launch.priority.clone();
        let priority_label = match priority.as_str() {
            "low" => t!("settings.launch.priorityLow").to_string(),
            "high" => t!("settings.launch.priorityHigh").to_string(),
            "realtime" => t!("settings.launch.priorityRealtime").to_string(),
            _ => t!("settings.launch.priorityNormal").to_string(),
        };
        let priority_select = controls::select_field(
            self,
            "lo-priority",
            priority_label,
            vec![
                ("low".into(), t!("settings.launch.priorityLow").to_string()),
                (
                    "normal".into(),
                    t!("settings.launch.priorityNormal").to_string(),
                ),
                (
                    "high".into(),
                    t!("settings.launch.priorityHigh").to_string(),
                ),
                (
                    "realtime".into(),
                    t!("settings.launch.priorityRealtime").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = ["low", "normal", "high", "realtime"];
                this.settings.launch.priority = values[index].into();
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let win_mode = self.settings.launch.win_mode.clone();
        let win_label = if win_mode == "Custom" {
            t!("settings.launch.windowCustom").to_string()
        } else {
            t!("settings.launch.windowDefault").to_string()
        };
        let win_select = controls::select_field(
            self,
            "lo-winsize",
            win_label,
            vec![
                (
                    "Default".into(),
                    t!("settings.launch.windowDefault").to_string(),
                ),
                (
                    "Custom".into(),
                    t!("settings.launch.windowCustom").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                this.settings.launch.win_mode =
                    if index == 1 { "Custom" } else { "Default" }.into();
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let win_extra = if win_mode == "Custom" {
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .child(controls::text_field(self, &self.launch.width_input))
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child("×"),
                )
                .child(controls::text_field(self, &self.launch.height_input))
                .with_animation(
                    SharedString::from("lo-win-custom"),
                    Animation::new(motion::FAST).with_easing(motion::ease),
                    |el, delta| el.opacity(delta),
                )
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let game_lang = self.settings.launch.game_lang.clone();
        let lang_label = match game_lang.as_str() {
            "zh_CN" => t!("settings.launch.gameLanguageAuto").to_string(),
            "en_US" => "English".to_string(),
            "ja_JP" => t!("common.language.japanese").to_string(),
            _ => t!("settings.launch.gameLanguageAuto").to_string(),
        };
        let lang_select = controls::select_field(
            self,
            "lo-lang",
            lang_label,
            vec![
                (
                    "auto".into(),
                    t!("settings.launch.gameLanguageAuto").to_string(),
                ),
                ("zh_CN".into(), t!("common.language.zhCN").to_string()),
                ("en_US".into(), "English".to_string()),
                ("ja_JP".into(), t!("common.language.japanese").to_string()),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "zh_CN", "en_US", "ja_JP"];
                this.settings.launch.game_lang = values[index].into();
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let gc = self.settings.launch.gc.clone();
        let gc_label = match gc.as_str() {
            "g1" => "G1".to_string(),
            "zgc" => "ZGC".to_string(),
            "parallel" => "Parallel".to_string(),
            "serial" => "Serial".to_string(),
            "custom" => t!("settings.launch.gcCustom").to_string(),
            _ => t!("settings.launch.gcTuned").to_string(),
        };
        let gc_select = controls::select_field(
            self,
            "lo-gc",
            gc_label,
            vec![
                ("tuned_g1".into(), t!("settings.launch.gcTuned").to_string()),
                ("g1".into(), "G1".to_string()),
                ("zgc".into(), "ZGC".to_string()),
                ("parallel".into(), "Parallel".to_string()),
                ("serial".into(), "Serial".to_string()),
                ("custom".into(), t!("settings.launch.gcCustom").to_string()),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = ["tuned_g1", "g1", "zgc", "parallel", "serial", "custom"];
                this.settings.launch.gc = values[index].into();
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let verify_ssl = controls::check_toggle(
            self,
            SharedString::from("lo-verify"),
            self.settings.launch.verify_ssl,
            t!("settings.launch.verifySsl").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.settings.launch.verify_ssl = !this.settings.launch.verify_ssl;
            this.settings.save();
            cx.notify();
        }));
        let optimize = controls::check_toggle(
            self,
            SharedString::from("mem-optimize"),
            self.settings.launch.mem_optimize,
            t!("settings.launch.memoryOptimize").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.settings.launch.mem_optimize = !this.settings.launch.mem_optimize;
            this.settings.save();
            cx.notify();
        }));
        let launch = self.settings_card(
            t!("settings.launch.title").to_string(),
            t!("settings.launch.subtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N16))
                .child(self.settings_field_row(
                    t!("settings.launch.windowTitle").to_string(),
                    controls::text_field(self, &self.launch.title_input).into_any_element(),
                ))
                .child(
                    self.settings_field_row(
                        t!("settings.launch.priority").to_string(),
                        div()
                            .w(px(size::SETTING_SELECT_W))
                            .child(priority_select)
                            .into_any_element(),
                    ),
                )
                .child(
                    self.settings_field_row(
                        t!("settings.launch.windowSize").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(div().w(px(size::SETTING_SELECT_W)).child(win_select))
                            .child(win_extra)
                            .into_any_element(),
                    ),
                )
                .child(
                    self.settings_field_row(
                        t!("settings.launch.gameLanguage").to_string(),
                        div()
                            .w(px(size::SETTING_SELECT_W_LG))
                            .child(lang_select)
                            .into_any_element(),
                    ),
                )
                .child(
                    self.settings_field_row(
                        t!("settings.launch.gc").to_string(),
                        div()
                            .w(px(size::SETTING_SELECT_W_LG))
                            .child(gc_select)
                            .into_any_element(),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N16))
                        .child(verify_ssl)
                        .child(optimize),
                )
                .into_any_element(),
        );

        let mem_custom = self.settings.launch.mem_mode == "Custom";
        // 单开关：勾选 = 自动，取消 = 自定义（滑块随单选状态出现）
        // 滑块始终可拖：拖动即自定义；「自动」按钮恢复按可用内存自动计算的范围
        let auto_button = {
            let active = !mem_custom;
            ui_button(
                self,
                "mem-auto",
                if active {
                    ButtonTone::Soft
                } else {
                    ButtonTone::Secondary
                },
                false,
                cx,
            )
            .gap(px(spacing::N6))
            .h(px(size::ROW_H))
            .px(px(spacing::N10))
            .activate(cx, |this, _window, cx| {
                this.settings.launch.mem_mode = "Auto".into();
                let (start, end) = auto_memory_range();
                this.settings.launch.min_mem = Some(start);
                this.settings.launch.mem_mb = end;
                this.refresh_mem_slider(cx);
                this.settings.save();
                cx.notify();
            })
            .child(t!("settings.launch.memoryAuto").to_string())
            .into_any_element()
        };
        let mem_slider = controls::slider(self, &self.launch.mem_slider, false);
        let (auto_min, auto_max) = auto_memory_range();
        let (mem_total, mem_avail) = memory_info();
        let mem_min = self.settings.launch.min_mem.unwrap_or(auto_min);
        let mem_max = if mem_custom {
            self.settings.launch.mem_mb.min(mem_avail.max(1024))
        } else {
            auto_max
        };
        let mem_label = format!(
            "{:.1} GB – {:.1} GB",
            mem_min as f32 / 1024.0,
            mem_max as f32 / 1024.0
        );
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
        let memory = self.settings_card(
            t!("settings.launch.memoryTitle").to_string(),
            t!("settings.launch.memorySubtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N16))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N12))
                        .h(px(size::BUTTON_H))
                        .child(auto_button)
                        .child(mem_slider)
                        .child(
                            div()
                                .text_size(px(font::SM))
                                .text_color(rgba(self.palette.text_secondary))
                                .child(mem_label),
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
                        .child(
                            div()
                                .relative()
                                .h(px(size::MEM_BAR_H))
                                .w_full()
                                .rounded(px(radius::XS))
                                .overflow_hidden()
                                .bg(rgba(self.palette.border_default))
                                .child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .h_full()
                                        .w(relative(used_pct))
                                        .rounded(px(radius::XS))
                                        .bg(rgba(self.palette.danger)),
                                )
                                .child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left(relative(used_pct))
                                        .h_full()
                                        .w(relative(game_pct))
                                        .bg(rgba(self.palette.success)),
                                ),
                        )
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
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N16))
            .child(launch)
            .child(memory)
            .child(self.settings_jdk_panel(cx))
            .child(self.settings_auto_tasks_panel(cx))
            .into_any_element()
    }

    pub(crate) fn arg_list(&self, is_jvm: bool, cx: &mut Context<Self>) -> AnyElement {
        let items = if is_jvm {
            &self.launch.jvm_args
        } else {
            &self.launch.game_args
        };
        if items.is_empty() {
            return div().into_any_element();
        }
        let rows: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(index, arg)| {
                let id = SharedString::from(format!(
                    "arg-del-{}-{index}",
                    if is_jvm { "jvm" } else { "game" }
                ));
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .h(px(size::ROW_H))
                    .px(px(spacing::N8))
                    .rounded(px(radius::SM))
                    .bg(rgba(self.palette.surface_hover))
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(arg.clone()),
                    )
                    .child(
                        self.hoverable(
                            id,
                            HoverConfig::new()
                                .bg(color::TRANSPARENT, self.palette.danger_bg)
                                .fg(self.palette.text_tertiary, self.palette.danger)
                                .radius(radius::SM),
                            cx,
                        )
                        .size(px(size::ICON_BOX))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::SM))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if is_jvm {
                                this.remove_jvm_arg(index);
                            } else {
                                this.remove_game_arg(index);
                            }
                            cx.notify();
                        }))
                        .child(Icon::new(IconName::X).size(px(size::ICON_XS)))
                        .into_any_element(),
                    )
                    .into_any_element()
            })
            .collect();
        // 28px 行高 + 4px 间距，最多显示 4 条，超出滚动
        div()
            .id(SharedString::from(format!(
                "arg-list-{}",
                if is_jvm { "jvm" } else { "game" }
            )))
            .flex()
            .flex_col()
            .gap(px(spacing::N4))
            .ml(px(size::ARG_LIST_OFFSET + spacing::N12))
            .max_h(px(size::ROW_H * 4.0 + spacing::N4 * 3.0))
            .track_scroll(if is_jvm {
                &self.launch.jvm_args_scroll
            } else {
                &self.launch.game_args_scroll
            })
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .overflow_y_scroll()
            .id(if is_jvm {
                "arg-scroll-jvm"
            } else {
                "arg-scroll-game"
            })
            .children(rows)
            .into_any_element()
    }
}
