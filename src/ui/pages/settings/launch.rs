//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{Shell, auto_memory_range, memory_info};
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
        let lang_options: Vec<(String, String)> =
            crate::tools::minecraft_languages_data::MINECRAFT_LANGUAGES
                .iter()
                .map(|lang| {
                    (
                        lang.code.to_string(),
                        crate::tools::minecraft_languages_data::minecraft_language_label(lang.code),
                    )
                })
                .collect();
        let lang_label =
            crate::tools::minecraft_languages_data::minecraft_language_label(&game_lang);
        let lang_codes: Vec<String> = lang_options.iter().map(|(code, _)| code.clone()).collect();
        let lang_select = controls::select_field(
            self,
            "lo-lang",
            lang_label,
            lang_options,
            std::rc::Rc::new(move |index, this, cx| {
                if let Some(code) = lang_codes.get(index) {
                    this.settings.launch.game_lang = code.clone();
                    this.settings.save();
                }
                cx.notify();
            }),
            cx,
        );
        let close_action = self.settings.launch.close_action.clone();
        let close_label = match close_action.as_str() {
            "tray" => t!("settings.launch.closeTray").to_string(),
            "exit" => t!("settings.launch.closeExit").to_string(),
            _ => t!("settings.launch.closeAsk").to_string(),
        };
        let mut close_options = vec![(
            "ask".to_string(),
            t!("settings.launch.closeAsk").to_string(),
        )];
        if self.tray_available {
            close_options.push((
                "tray".to_string(),
                t!("settings.launch.closeTray").to_string(),
            ));
        }
        close_options.push((
            "exit".to_string(),
            t!("settings.launch.closeExit").to_string(),
        ));
        let close_values: Vec<String> = close_options
            .iter()
            .map(|(value, _)| value.clone())
            .collect();
        let close_select = controls::select_field(
            self,
            "lo-close",
            close_label,
            close_options,
            std::rc::Rc::new(move |index, this, cx| {
                if let Some(value) = close_values.get(index) {
                    this.settings.launch.close_action = value.clone();
                    this.settings.save();
                }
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
                .child(self.settings_field_row(
                    t!("settings.launch.gameLanguage").to_string(),
                    div().w(px(280.)).child(lang_select).into_any_element(),
                ))
                .child(self.settings_field_row(
                    t!("settings.launch.closeBehavior").to_string(),
                    div().w(px(180.)).child(close_select).into_any_element(),
                ))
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
        let auto_mem = controls::check_toggle(
            self,
            SharedString::from("mem-auto"),
            !mem_custom,
            t!("settings.launch.memoryAuto").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            let to_auto = this.settings.launch.mem_mode != "Auto";
            if to_auto {
                this.settings.launch.mem_mode = "Auto".into();
                let (start, end) = auto_memory_range();
                this.settings.launch.min_mem = Some(start);
                this.settings.launch.mem_mb = end;
            } else {
                let (_, end) = auto_memory_range();
                this.settings.launch.mem_mode = "Custom".into();
                this.settings.launch.min_mem = Some(1024);
                this.settings.launch.mem_mb = end;
            }
            this.refresh_mem_slider(cx);
            this.settings.save();
            cx.notify();
        }));
        let mem_slider = controls::slider(self, &self.launch.mem_slider, !mem_custom);
        let (auto_min, auto_max) = auto_memory_range();
        let (mem_total, mem_avail) = memory_info();
        let mem_min = self.settings.launch.min_mem.unwrap_or(auto_min);
        let mem_max = if mem_custom {
            self.settings.launch.mem_mb.min(mem_avail.max(1024))
        } else {
            auto_max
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
                        .child(auto_mem)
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
                                        .rounded_l(px(radius::XS))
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
            .ml(px(size::FORM_LABEL_W + spacing::N12))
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
