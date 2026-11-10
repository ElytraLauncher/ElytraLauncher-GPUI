//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{InputState, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::theme::*;
use gpui_kit::component::scroll::ScrollableElement;

use crate::ui::controls;
use crate::ui::motion::HoverConfig;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsTab {
    Launch,
    External,
    Download,
    Appearance,
    Online,
    Log,
    Tools,
    About,
}

impl SettingsTab {
    pub(crate) fn all() -> [SettingsTab; 8] {
        [
            SettingsTab::Launch,
            SettingsTab::External,
            SettingsTab::Download,
            SettingsTab::Appearance,
            SettingsTab::Online,
            SettingsTab::Log,
            SettingsTab::Tools,
            SettingsTab::About,
        ]
    }

    fn key(self) -> &'static str {
        match self {
            SettingsTab::Launch => "launch",
            SettingsTab::External => "external",
            SettingsTab::Download => "download",
            SettingsTab::Appearance => "appearance",
            SettingsTab::Online => "online",
            SettingsTab::Log => "log",
            SettingsTab::Tools => "tools",
            SettingsTab::About => "about",
        }
    }

    fn label(self) -> String {
        t!(format!("settings.tabs.{}", self.key())).to_string()
    }

    fn icon(self) -> IconName {
        match self {
            SettingsTab::Launch => IconName::SlidersHorizontal,
            SettingsTab::External => IconName::KeyRound,
            SettingsTab::Download => IconName::Download,
            SettingsTab::Appearance => IconName::Palette,
            SettingsTab::Online => IconName::Link2,
            SettingsTab::Log => IconName::FileText,
            SettingsTab::Tools => IconName::Wrench,
            SettingsTab::About => IconName::Info,
        }
    }
}

struct ToolDef {
    icon: IconName,
    title_key: &'static str,
    desc_key: &'static str,
}

const TOOLS: [ToolDef; 9] = [
    ToolDef {
        icon: IconName::Server,
        title_key: "tools.tabs.status",
        desc_key: "tools.status.subtitle",
    },
    ToolDef {
        icon: IconName::Type,
        title_key: "tools.tabs.motd",
        desc_key: "tools.motd.subtitle",
    },
    ToolDef {
        icon: IconName::Sword,
        title_key: "tools.tabs.give",
        desc_key: "tools.give.subtitle",
    },
    ToolDef {
        icon: IconName::PawPrint,
        title_key: "tools.tabs.entity",
        desc_key: "tools.entity.subtitle",
    },
    ToolDef {
        icon: IconName::Terminal,
        title_key: "tools.tabs.command",
        desc_key: "tools.command.subtitle",
    },
    ToolDef {
        icon: IconName::Paintbrush,
        title_key: "tools.tabs.skinpaint",
        desc_key: "tools.skinpainter.subtitle",
    },
    ToolDef {
        icon: IconName::Map,
        title_key: "tools.tabs.seedmap",
        desc_key: "tools.seedmap.subtitle",
    },
    ToolDef {
        icon: IconName::MapPin,
        title_key: "tools.tabs.worldpreview",
        desc_key: "tools.worldpreview.subtitle",
    },
    ToolDef {
        icon: IconName::Download,
        title_key: "tools.tabs.download",
        desc_key: "tools.download.subtitle",
    },
];

impl Shell {
    pub(crate) fn settings_page(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .h_full()
            .child(self.settings_nav(cx))
            .child(
                div()
                    .id("settings-body")
                    .capture_any_mouse_down(|_, window, cx| {
                        window.blur(cx);
                    })
                    .flex()
                    .flex_col()
                    .gap(px(spacing::LG))
                    .flex_1()
                    .min_h_0()
                    .h_full()
                    .bg(rgba(self.palette.surface_page))
                    .p(px(spacing::XXL))
                    .overflow_y_scroll()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::LG))
                            .child(match self.settings_tab {
                                SettingsTab::Launch => self.settings_launch_panel(cx),
                                SettingsTab::External => self.settings_external_panel(cx),
                                SettingsTab::Download => self.settings_download_panel(cx),
                                SettingsTab::Appearance => self.settings_appearance_panel(cx),
                                SettingsTab::Online => self.settings_online_panel(cx),
                                SettingsTab::Log => self.settings_log_panel(cx),
                                SettingsTab::Tools => self.settings_tools_panel(cx),
                                SettingsTab::About => self.settings_about_panel(cx),
                            })
                            .with_animation(
                                SharedString::from(format!(
                                    "settings-panel-{}",
                                    self.settings_tab.key()
                                )),
                                Animation::new(motion::NORMAL).with_easing(motion::ease),
                                |el, delta| el.opacity(delta).mt(px(6.0 * (1.0 - delta))),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn settings_nav(&self, cx: &mut Context<Self>) -> AnyElement {
        let tabs: Vec<AnyElement> = SettingsTab::all()
            .into_iter()
            .map(|tab| {
                let active = self.settings_tab == tab;
                self.hoverable(
                    SharedString::from(format!("settings-tab-{}", tab.key())),
                    HoverConfig::new()
                        .bg(
                            if active {
                                self.palette.brand_bg
                            } else {
                                0x00000000
                            },
                            self.palette.surface_hover,
                        )
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(radius::SM))
                .text_size(px(font::SM))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .text_color(if active {
                    rgba(self.palette.brand)
                } else {
                    rgba(self.palette.text_secondary)
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings_tab = tab;
                    this.settings_tool = None;
                    if tab == SettingsTab::Launch {
                        this.refresh_mem_slider(cx);
                    }
                    cx.notify();
                }))
                .child(Icon::new(tab.icon()).size(px(16.)))
                .child(tab.label())
                .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .w(px(180.))
            .h_full()
            .bg(rgba(self.palette.surface_card))
            .border_r_1()
            .border_color(rgba(self.palette.border_default))
            .p(px(spacing::SM))
            .child(
                div()
                    .px(px(12.))
                    .py(px(8.))
                    .text_size(px(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("nav.settings").to_string()),
            )
            .children(tabs)
            .into_any_element()
    }

    fn settings_card(&self, title: String, subtitle: String, body: AnyElement) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .p(px(spacing::XL))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(radius::LG))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(self.palette.text_primary))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(subtitle),
                    ),
            )
            .child(body)
            .into_any_element()
    }

    fn settings_field_row(&self, label: String, control: AnyElement) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap(px(spacing::MD))
            .min_h(px(32.))
            .child(
                div()
                    .w(px(96.))
                    .flex_none()
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_secondary))
                    .child(label),
            )
            .child(div().flex_1().child(control))
            .into_any_element()
    }

    fn settings_launch_panel(&self, cx: &mut Context<Self>) -> AnyElement {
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
                .gap(px(spacing::SM))
                .child(controls::text_field(self, &self.win_w_input))
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child("×"),
                )
                .child(controls::text_field(self, &self.win_h_input))
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let game_lang = self.settings.launch.game_lang.clone();
        let lang_label = match game_lang.as_str() {
            "zh_CN" => t!("settings.launch.gameLanguageAuto").to_string(),
            "en_US" => "English".to_string(),
            "ja_JP" => "日本語".to_string(),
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
                ("zh_CN".into(), "简体中文".to_string()),
                ("en_US".into(), "English".to_string()),
                ("ja_JP".into(), "日本語".to_string()),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "zh_CN", "en_US", "ja_JP"];
                this.settings.launch.game_lang = values[index].into();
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
                .gap(px(spacing::LG))
                .child(self.settings_field_row(
                    t!("settings.launch.windowTitle").to_string(),
                    controls::text_field(self, &self.launch_title_input).into_any_element(),
                ))
                .child(self.settings_field_row(
                    t!("settings.launch.priority").to_string(),
                    div().w(px(220.)).child(priority_select).into_any_element(),
                ))
                .child(
                    self.settings_field_row(
                        t!("settings.launch.windowSize").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::SM))
                            .child(div().w(px(220.)).child(win_select))
                            .child(win_extra)
                            .into_any_element(),
                    ),
                )
                .child(self.settings_field_row(
                    t!("settings.launch.gameLanguage").to_string(),
                    div().w(px(220.)).child(lang_select).into_any_element(),
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::LG))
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
            let mut button = self
                .hoverable(
                    "mem-auto",
                    HoverConfig::new()
                        .bg(
                            if active {
                                self.palette.brand_bg
                            } else {
                                0x00000000
                            },
                            self.palette.brand_bg,
                        )
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_center()
                .gap(px(6.))
                .h(px(28.))
                .px(px(10.))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .text_size(px(font::SM))
                .text_color(if active {
                    rgba(self.palette.brand)
                } else {
                    rgba(self.palette.text_secondary)
                });
            button = button.on_click(cx.listener(|this, _, _window, cx| {
                this.settings.launch.mem_mode = "Auto".into();
                let (start, end) = crate::app::auto_memory_range();
                this.settings.launch.min_mem = Some(start);
                this.settings.launch.mem_mb = end;
                this.refresh_mem_slider(cx);
                this.settings.save();
                cx.notify();
            }));
            button
                .child(t!("settings.launch.memoryAuto").to_string())
                .into_any_element()
        };
        let mem_slider = controls::slider(self, &self.mem_slider, false);
        let (auto_min, auto_max) = crate::app::auto_memory_range();
        let (mem_total, mem_avail) = crate::app::memory_info();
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
        let memory = self.settings_card(
            t!("settings.launch.memoryTitle").to_string(),
            t!("settings.launch.memorySubtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::LG))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::MD))
                        .h(px(32.))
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
                        .gap(px(6.))
                        .child(
                            div()
                                .relative()
                                .h(px(16.))
                                .child(
                                    div()
                                        .absolute()
                                        .left_0()
                                        .text_size(px(11.))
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
                                        .text_size(px(11.))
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
                                        .text_size(px(11.))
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
                                .h(px(10.))
                                .w_full()
                                .rounded(px(5.))
                                .overflow_hidden()
                                .bg(rgba(self.palette.border_default))
                                .child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .h_full()
                                        .w(relative(used_pct))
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
                                .text_size(px(12.))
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
        let autotasks = self.settings_card(
            t!("settings.autoTasks.title").to_string(),
            t!("settings.autoTasks.desc").to_string(),
            div()
                .flex()
                .items_center()
                .justify_center()
                .min_h(px(64.))
                .text_size(px(font::SM))
                .text_color(rgba(self.palette.text_tertiary))
                .child(t!("settings.tools.pending").to_string())
                .into_any_element(),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::LG))
            .child(launch)
            .child(memory)
            .child(self.settings_jdk_panel(cx))
            .child(autotasks)
            .into_any_element()
    }

    fn arg_list(&self, is_jvm: bool, cx: &mut Context<Self>) -> AnyElement {
        let items = if is_jvm {
            &self.jvm_args
        } else {
            &self.game_args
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
                    .gap(px(spacing::SM))
                    .h(px(28.))
                    .px(px(spacing::SM))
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
                        div()
                            .id(id)
                            .size(px(20.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius::SM))
                            .cursor_pointer()
                            .text_color(rgba(self.palette.text_tertiary))
                            .hover(|style| style.bg(rgba(0xE5484D1F)).text_color(rgba(0xE5484DFF)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if is_jvm {
                                    this.remove_jvm_arg(index);
                                } else {
                                    this.remove_game_arg(index);
                                }
                                cx.notify();
                            }))
                            .child(Icon::new(IconName::X).size(px(12.)))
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
            .gap(px(4.))
            .ml(px(96. + spacing::MD))
            .max_h(px(28. * 4. + 4. * 3.))
            .track_scroll(if is_jvm {
                &self.jvm_args_scroll
            } else {
                &self.game_args_scroll
            })
            .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
            .overflow_y_scrollbar()
            .id(if is_jvm {
                "arg-scroll-jvm"
            } else {
                "arg-scroll-game"
            })
            .children(rows)
            .into_any_element()
    }

    fn settings_jdk_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let jdk_select = controls::select_field(
            self,
            "jdk-select",
            t!("settings.jdk.autoLabel").to_string(),
            vec![("auto".into(), t!("settings.jdk.autoLabel").to_string())],
            std::rc::Rc::new(|_index, _this, _cx| {}),
            cx,
        );
        let refresh = self.tool_button(
            "jdk-refresh",
            IconName::RefreshCw,
            t!("settings.jdk.refresh").to_string(),
            cx,
        );
        let custom_dir = self.tool_button(
            "jdk-custom",
            IconName::FolderPlus,
            t!("settings.jdk.customDir").to_string(),
            cx,
        );
        let gc = self.settings.launch.gc.clone();
        let gc_label = gc_label(&gc);
        let gc_select = controls::select_field(
            self,
            "jdk-gc",
            gc_label,
            vec![
                (
                    "prefer_zgc".into(),
                    t!("settings.jdk.gc.preferZgc").to_string(),
                ),
                (
                    "prefer_gen_zgc".into(),
                    t!("settings.jdk.gc.preferGenerationalZgc").to_string(),
                ),
                (
                    "standard_g1".into(),
                    t!("settings.jdk.gc.standardG1").to_string(),
                ),
                ("tuned_g1".into(), t!("settings.jdk.gc.tunedG1").to_string()),
                ("custom".into(), t!("settings.jdk.gc.custom").to_string()),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = [
                    "prefer_zgc",
                    "prefer_gen_zgc",
                    "standard_g1",
                    "tuned_g1",
                    "custom",
                ];
                this.settings.launch.gc = values[index].into();
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let wrapper = controls::check_toggle(
            self,
            SharedString::from("jdk-wrapper"),
            self.settings.launch.disable_wrapper,
            t!("settings.jdk.disableWrapper").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.settings.launch.disable_wrapper = !this.settings.launch.disable_wrapper;
            this.settings.save();
            cx.notify();
        }));
        let agent = controls::check_toggle(
            self,
            SharedString::from("jdk-agent"),
            self.settings.launch.disable_agent,
            t!("settings.jdk.disableAgent").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.settings.launch.disable_agent = !this.settings.launch.disable_agent;
            this.settings.save();
            cx.notify();
        }));
        let gpu = controls::check_toggle(
            self,
            SharedString::from("jdk-gpu"),
            self.settings.launch.high_gpu,
            t!("settings.jdk.highGpu").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.settings.launch.high_gpu = !this.settings.launch.high_gpu;
            this.settings.save();
            cx.notify();
        }));
        self.settings_card(
            t!("settings.jdk.title").to_string(),
            t!("settings.jdk.subtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::LG))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::SM))
                        .child(div().w(px(260.)).child(jdk_select))
                        .child(refresh)
                        .child(custom_dir),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::MD))
                        .child(
                            div()
                                .text_size(px(font::SM))
                                .text_color(rgba(self.palette.text_tertiary))
                                .child(t!("settings.jdk.downloadMissing").to_string()),
                        )
                        .child(
                            div()
                                .h(px(30.))
                                .px(px(spacing::SM))
                                .flex()
                                .items_center()
                                .rounded(px(radius::SM))
                                .border_1()
                                .border_color(rgba(self.palette.border_default))
                                .text_size(px(font::SM))
                                .text_color(rgba(self.palette.text_primary))
                                .child("21"),
                        )
                        .child(self.tool_button(
                            "jdk-download",
                            IconName::Download,
                            t!("settings.jdk.download").to_string(),
                            cx,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::SM))
                        .child(
                            self.settings_field_row(
                                t!("settings.jdk.jvmArgs").to_string(),
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::SM))
                                    .child(div().flex_1().child(controls::text_field_clear(
                                        self,
                                        &self.jvm_args_input,
                                    )))
                                    .child(
                                        div()
                                            .id("jvm-add")
                                            .h(px(32.))
                                            .px(px(14.))
                                            .flex()
                                            .items_center()
                                            .gap(px(6.))
                                            .rounded(px(radius::MD))
                                            .border_1()
                                            .border_color(rgba(self.palette.border_default))
                                            .cursor_pointer()
                                            .text_size(px(font::SM))
                                            .text_color(rgba(self.palette.text_secondary))
                                            .hover(|style| {
                                                style
                                                    .border_color(rgba(self.palette.brand))
                                                    .text_color(rgba(self.palette.brand))
                                            })
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.add_jvm_arg(window, cx);
                                            }))
                                            .child(Icon::new(IconName::Plus).size(px(14.)))
                                            .child(t!("settings.jdk.addArg").to_string()),
                                    )
                                    .into_any_element(),
                            ),
                        )
                        .child(self.arg_list(true, cx)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::SM))
                        .child(
                            self.settings_field_row(
                                t!("settings.jdk.gameArgs").to_string(),
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::SM))
                                    .child(div().flex_1().child(controls::text_field_clear(
                                        self,
                                        &self.game_args_input,
                                    )))
                                    .child(
                                        div()
                                            .id("game-add")
                                            .h(px(32.))
                                            .px(px(14.))
                                            .flex()
                                            .items_center()
                                            .gap(px(6.))
                                            .rounded(px(radius::MD))
                                            .border_1()
                                            .border_color(rgba(self.palette.border_default))
                                            .cursor_pointer()
                                            .text_size(px(font::SM))
                                            .text_color(rgba(self.palette.text_secondary))
                                            .hover(|style| {
                                                style
                                                    .border_color(rgba(self.palette.brand))
                                                    .text_color(rgba(self.palette.brand))
                                            })
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.add_game_arg(window, cx);
                                            }))
                                            .child(Icon::new(IconName::Plus).size(px(14.)))
                                            .child(t!("settings.jdk.addArg").to_string()),
                                    )
                                    .into_any_element(),
                            ),
                        )
                        .child(self.arg_list(false, cx)),
                )
                .child(self.settings_field_row(
                    t!("settings.jdk.memoryManagement").to_string(),
                    div().w(px(240.)).child(gc_select).into_any_element(),
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::LG))
                        .child(wrapper)
                        .child(agent)
                        .child(gpu),
                )
                .into_any_element(),
        )
    }

    fn tool_button(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label_for_log = label.clone();
        self.hoverable(
            SharedString::from(format!("tool-btn-{id}")),
            HoverConfig::new()
                .bg(self.palette.surface_card, self.palette.surface_card)
                .border(self.palette.border_default, self.palette.brand)
                .radius(radius::MD),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(spacing::LG))
        .py(px(8.))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(rgba(self.palette.border_default))
        .cursor_pointer()
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgba(self.palette.text_secondary))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.push_sys_log(format!("{label_for_log}（迁移中）"));
            cx.notify();
        }))
        .child(Icon::new(icon).size(px(14.)))
        .child(label)
        .into_any_element()
    }

    fn settings_external_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let presets = self.settings.external.presets.clone();
        let current = self.settings.external.server.clone();
        let server_label = presets
            .iter()
            .find(|preset| preset.value == current)
            .map(|preset| preset.label.clone())
            .unwrap_or_else(|| t!("settings.external.selectServer").to_string());
        let server_options: Vec<(String, String)> = presets
            .iter()
            .map(|preset| (preset.value.clone(), preset.label.clone()))
            .collect();
        let server_select = controls::select_field(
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
        let open_site = self.tool_button(
            "ext-open-site",
            IconName::ExternalLink,
            t!("settings.external.openSite").to_string(),
            cx,
        );
        let login_button = self.tool_button(
            "ext-login",
            IconName::LogIn,
            t!("settings.external.login").to_string(),
            cx,
        );
        let login_card = self.settings_card(
            t!("settings.external.title").to_string(),
            t!("settings.external.subtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::LG))
                .child(
                    self.settings_field_row(
                        t!("settings.external.server").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::SM))
                            .child(div().w(px(260.)).child(server_select))
                            .child(open_site)
                            .into_any_element(),
                    ),
                )
                .child(
                    self.settings_field_row(
                        t!("settings.external.presetTitle").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::SM))
                            .child(
                                div()
                                    .flex_1()
                                    .child(controls::text_field(self, &self.ext_user_input)),
                            )
                            .child(
                                div()
                                    .w(px(180.))
                                    .child(controls::text_field_masked(self, &self.ext_pass_input)),
                            )
                            .child(login_button)
                            .into_any_element(),
                    ),
                )
                .into_any_element(),
        );
        let preset_rows: Vec<AnyElement> = presets
            .iter()
            .enumerate()
            .map(|(index, preset)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .h(px(30.))
                    .child(
                        div()
                            .w(px(160.))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_primary))
                            .child(preset.label.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(preset.value.clone()),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("preset-del-{index}")))
                            .size(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius::SM))
                            .cursor_pointer()
                            .text_color(rgba(self.palette.text_tertiary))
                            .hover(|style| style.bg(rgba(0xE5484D1F)).text_color(rgba(0xE5484DFF)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.settings.external.presets.remove(index);
                                this.settings.save();
                                cx.notify();
                            }))
                            .child(Icon::new(IconName::Trash).size(px(13.)))
                            .into_any_element(),
                    )
                    .into_any_element()
            })
            .collect();
        let add_button = self.tool_button(
            "preset-add",
            IconName::Plus,
            t!("settings.external.add").to_string(),
            cx,
        );
        let preset_card = self.settings_card(
            t!("settings.external.presetTitle").to_string(),
            t!("settings.external.presetSubtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::SM))
                .children(preset_rows)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::SM))
                        .child(
                            div()
                                .w(px(160.))
                                .child(controls::text_field(self, &self.preset_label_input)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .child(controls::text_field(self, &self.preset_value_input)),
                        )
                        .child(add_button)
                        .into_any_element(),
                )
                .into_any_element(),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::LG))
            .child(login_card)
            .child(preset_card)
            .into_any_element()
    }

    fn settings_download_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let dl = self.settings.download.clone();
        let mode_label = |mode: &str| -> String {
            match mode {
                "official_only" => {
                    t!("settings.download.sourceMode.officialOnly.label").to_string()
                }
                "mirror_only" => t!("settings.download.sourceMode.mirrorOnly.label").to_string(),
                _ => t!("settings.download.sourceMode.auto.label").to_string(),
            }
        };
        let mode_options = || -> Vec<(String, String)> {
            vec![
                (
                    "auto".into(),
                    t!("settings.download.sourceMode.auto.label").to_string(),
                ),
                (
                    "official_only".into(),
                    t!("settings.download.sourceMode.officialOnly.label").to_string(),
                ),
                (
                    "mirror_only".into(),
                    t!("settings.download.sourceMode.mirrorOnly.label").to_string(),
                ),
            ]
        };
        let source_select = controls::select_field(
            self,
            "dl-source",
            mode_label(&dl.source_mode),
            mode_options(),
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "official_only", "mirror_only"];
                this.settings.download.source_mode = values[index].into();
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let game_select = controls::select_field(
            self,
            "dl-game",
            mode_label(&dl.source_mode),
            mode_options(),
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "official_only", "mirror_only"];
                this.settings.download.source_mode = values[index].into();
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let community_select = controls::select_field(
            self,
            "dl-community",
            mode_label(&dl.community_mode),
            vec![
                (
                    "auto".into(),
                    t!("settings.download.communityMode.auto.label").to_string(),
                ),
                (
                    "official_only".into(),
                    t!("settings.download.communityMode.officialOnly.label").to_string(),
                ),
                (
                    "mirror_only".into(),
                    t!("settings.download.communityMode.mirrorOnly.label").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "official_only", "mirror_only"];
                this.settings.download.community_mode = values[index].into();
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let jdk_select = controls::select_field(
            self,
            "dl-jdk",
            mode_label(&dl.jdk_mode),
            vec![
                (
                    "auto".into(),
                    t!("settings.download.jdkMode.auto.label").to_string(),
                ),
                (
                    "official_only".into(),
                    t!("settings.download.jdkMode.officialOnly.label").to_string(),
                ),
                (
                    "mirror_only".into(),
                    t!("settings.download.jdkMode.mirrorOnly.label").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "official_only", "mirror_only"];
                this.settings.download.jdk_mode = values[index].into();
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let network_select = controls::select_field(
            self,
            "dl-network",
            match dl.network_mode.as_str() {
                "system" => t!("settings.download.networkMode.system.label").to_string(),
                "direct" => t!("settings.download.networkMode.direct.label").to_string(),
                _ => t!("settings.download.networkMode.auto.label").to_string(),
            },
            vec![
                (
                    "auto".into(),
                    t!("settings.download.networkMode.auto.label").to_string(),
                ),
                (
                    "system".into(),
                    t!("settings.download.networkMode.system.label").to_string(),
                ),
                (
                    "direct".into(),
                    t!("settings.download.networkMode.direct.label").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = ["auto", "system", "direct"];
                this.settings.download.network_mode = values[index].into();
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let translate_select = controls::select_field(
            self,
            "dl-translate",
            match dl.translate_mode.as_str() {
                "en" => t!("settings.download.translateMode.en.label").to_string(),
                _ => t!("settings.download.translateMode.zh.label").to_string(),
            },
            vec![
                (
                    "zh".into(),
                    t!("settings.download.translateMode.zh.label").to_string(),
                ),
                (
                    "en".into(),
                    t!("settings.download.translateMode.en.label").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                this.settings.download.translate_mode = if index == 1 { "en" } else { "zh" }.into();
                this.settings.save();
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
            cx.notify();
        }));
        let threads_slider = controls::slider(self, &self.threads_slider, false);
        let speed_slider = controls::slider(self, &self.speed_slider, false);
        let speed_label = if dl.max_speed_kb == 0 {
            t!("settings.download.unlimited").to_string()
        } else {
            format!("{:.1} MB/s", dl.max_speed_kb as f32 / 1024.0)
        };
        let save_key = self.tool_button(
            "cf-save",
            IconName::Check,
            t!("settings.download.curseforgeKey.save").to_string(),
            cx,
        );
        let cf_row = div()
            .flex()
            .items_center()
            .gap(px(spacing::SM))
            .child(
                div()
                    .flex_1()
                    .child(controls::text_field_masked(self, &self.cf_key_input)),
            )
            .child(save_key)
            .into_any_element();
        let get_key = div()
            .id("cf-get-key")
            .text_size(px(font::XS))
            .text_color(rgba(self.palette.brand))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.push_sys_log("请在 CurseForge 控制台获取 API Key".into());
                cx.notify();
            }))
            .child(t!("settings.download.curseforgeKey.getKey").to_string());
        self.settings_card(
            t!("settings.download.title").to_string(),
            t!("settings.download.subtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::LG))
                .child(self.settings_field_row(
                    t!("settings.download.source").to_string(),
                    div().w(px(260.)).child(source_select).into_any_element(),
                ))
                .child(self.settings_field_row(
                    t!("settings.download.gameSource").to_string(),
                    div().w(px(260.)).child(game_select).into_any_element(),
                ))
                .child(self.settings_field_row(
                    t!("settings.download.communitySource").to_string(),
                    div().w(px(260.)).child(community_select).into_any_element(),
                ))
                .child(self.settings_field_row(
                    t!("settings.download.jdkSource").to_string(),
                    div().w(px(260.)).child(jdk_select).into_any_element(),
                ))
                .child(self.settings_field_row(
                    t!("settings.download.curseforgeKey.label").to_string(),
                    cf_row,
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::SM))
                        .child(
                            div()
                                .text_size(px(font::XS))
                                .text_color(rgba(self.palette.text_tertiary))
                                .child(t!("settings.download.curseforgeKey.hint").to_string()),
                        )
                        .child(get_key)
                        .into_any_element(),
                )
                .child(self.settings_field_row(
                    t!("settings.download.network").to_string(),
                    div().w(px(260.)).child(network_select).into_any_element(),
                ))
                .child(self.settings_field_row(
                    t!("settings.download.translate").to_string(),
                    div().w(px(260.)).child(translate_select).into_any_element(),
                ))
                .child(self.settings_field_row(
                    t!("settings.download.releaseOnlyLabel").to_string(),
                    release_only.into_any_element(),
                ))
                .child(
                    self.settings_field_row(
                        t!("settings.download.threads").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::SM))
                            .child(threads_slider)
                            .child(
                                div()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(self.palette.text_tertiary))
                                    .child(format!("{} / 256", dl.concurrency)),
                            )
                            .into_any_element(),
                    ),
                )
                .child(
                    self.settings_field_row(
                        t!("settings.download.speedLimit").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::SM))
                            .child(speed_slider)
                            .child(
                                div()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(self.palette.text_tertiary))
                                    .child(speed_label),
                            )
                            .into_any_element(),
                    ),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("settings.download.autoNote").to_string()),
                )
                .into_any_element(),
        )
    }

    fn settings_online_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let nodes = self.settings.online.nodes.clone();
        let rows: Vec<AnyElement> = nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .h(px(30.))
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(node.clone()),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("online-node-del-{index}")))
                            .size(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius::SM))
                            .cursor_pointer()
                            .text_color(rgba(self.palette.text_tertiary))
                            .hover(|style| style.bg(rgba(0xE5484D1F)).text_color(rgba(0xE5484DFF)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.settings.online.nodes.remove(index);
                                this.settings.save();
                                cx.notify();
                            }))
                            .child(Icon::new(IconName::Trash).size(px(13.)))
                            .into_any_element(),
                    )
                    .into_any_element()
            })
            .collect();
        let add_node = self.tool_button(
            "online-add",
            IconName::Plus,
            t!("settings.online.addNode").to_string(),
            cx,
        );
        let coord_card = self.settings_card(
            t!("settings.online.coordTitle").to_string(),
            t!("settings.online.coordDesc").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::SM))
                .children(rows)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::SM))
                        .child(
                            div()
                                .flex_1()
                                .child(controls::text_field(self, &self.online_node_input)),
                        )
                        .child(add_node)
                        .into_any_element(),
                )
                .into_any_element(),
        );
        let save_broadcast = self.tool_button(
            "online-save-broadcast",
            IconName::Check,
            t!("settings.download.curseforgeKey.save").to_string(),
            cx,
        );
        let broadcast_card = self.settings_card(
            t!("settings.online.motdTitle").to_string(),
            t!("settings.online.motdDesc").to_string(),
            div()
                .flex()
                .items_center()
                .gap(px(spacing::SM))
                .child(
                    div()
                        .flex_1()
                        .child(controls::text_field(self, &self.online_broadcast_input)),
                )
                .child(save_broadcast)
                .into_any_element(),
        );
        let save_nickname = self.tool_button(
            "online-save-nickname",
            IconName::Check,
            t!("settings.download.curseforgeKey.save").to_string(),
            cx,
        );
        let nickname_card = self.settings_card(
            t!("settings.online.nicknameTitle").to_string(),
            t!("settings.online.nicknameDesc").to_string(),
            div()
                .flex()
                .items_center()
                .gap(px(spacing::SM))
                .child(
                    div()
                        .w(px(320.))
                        .child(controls::text_field(self, &self.online_nickname_input)),
                )
                .child(save_nickname)
                .into_any_element(),
        );
        let relay = controls::check_toggle(
            self,
            SharedString::from("online-relay"),
            self.settings.online.allow_relay,
            t!("settings.online.relayToggle").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.settings.online.allow_relay = !this.settings.online.allow_relay;
            this.settings.save();
            cx.notify();
        }));
        let relay_card = self.settings_card(
            t!("settings.online.relayTitle").to_string(),
            t!("settings.online.relayDesc").to_string(),
            relay.into_any_element(),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::LG))
            .child(coord_card)
            .child(broadcast_card)
            .child(nickname_card)
            .child(relay_card)
            .into_any_element()
    }

    fn settings_log_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let open_dir = self.tool_button(
            "log-open-dir",
            IconName::FolderOpen,
            t!("settings.log.openDir").to_string(),
            cx,
        );
        let refresh = self.tool_button(
            "log-refresh",
            IconName::RefreshCw,
            t!("settings.log.refresh").to_string(),
            cx,
        );
        let lines: Vec<AnyElement> = if self.sys_log.is_empty() {
            vec![
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.log.empty").to_string())
                    .into_any_element(),
            ]
        } else {
            self.sys_log
                .iter()
                .map(|line| {
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_secondary))
                        .child(line.clone())
                        .into_any_element()
                })
                .collect()
        };
        self.settings_card(
            t!("settings.log.title").to_string(),
            t!("settings.log.subtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::SM))
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(spacing::SM))
                        .child(open_dir)
                        .child(refresh),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .min_h(px(220.))
                        .p(px(spacing::SM))
                        .rounded(px(radius::SM))
                        .bg(rgba(0x0000000A))
                        .children(lines),
                )
                .into_any_element(),
        )
    }

    fn settings_about_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let link = |label: String, url: &'static str| -> AnyElement {
            div()
                .id(SharedString::from(format!("about-{url}")))
                .text_size(px(font::SM))
                .text_color(rgba(self.palette.brand))
                .cursor_pointer()
                .on_click(cx.listener(move |_this, _, _window, cx| {
                    cx.open_url(url);
                    cx.notify();
                }))
                .child(label)
                .into_any_element()
        };
        let card = self.settings_card(
            t!("settings.about.title").to_string(),
            t!("settings.about.tagline").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::MD))
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(self.palette.text_primary))
                        .child("Elytra Launcher 1.1.0"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(spacing::LG))
                        .child(link(
                            "GitHub".into(),
                            "https://github.com/nefelibetas/ElytraLauncher",
                        ))
                        .child(link(
                            t!("settings.about.issues").to_string(),
                            "https://github.com/nefelibetas/ElytraLauncher/issues",
                        ))
                        .child(link(
                            t!("settings.about.releases").to_string(),
                            "https://github.com/nefelibetas/ElytraLauncher/releases",
                        )),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("settings.about.specialThanks").to_string()),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child("PCL2 · HMCL · EasyTier · Terracotta · cubiomes · GPUI / GPUI Kit"),
                )
                .into_any_element(),
        );
        card
    }

    fn settings_appearance_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let themes: Vec<AnyElement> = ThemeKind::all()
            .into_iter()
            .map(|kind| {
                let active = self.theme_kind == kind;
                let (label, desc) = theme_copy(kind);
                self.hoverable(
                    SharedString::from(format!("theme-card-{}", kind.key())),
                    HoverConfig::new()
                        .bg(
                            if active {
                                self.palette.brand_bg
                            } else {
                                self.palette.surface_card
                            },
                            self.palette.brand_bg,
                        )
                        .border(
                            if active {
                                self.palette.brand
                            } else {
                                self.palette.border_default
                            },
                            self.palette.brand,
                        )
                        .radius(radius::LG),
                    cx,
                )
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .aspect_ratio(1.0)
                .rounded(px(radius::LG))
                .border_1()
                .border_color(if active {
                    rgba(self.palette.brand)
                } else {
                    rgba(self.palette.border_default)
                })
                .cursor_pointer()
                .child(
                    div()
                        .size(px(56.))
                        .rounded(px(radius::MD))
                        .bg(rgba(kind.palette().brand)),
                )
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if active {
                            rgba(self.palette.brand)
                        } else {
                            rgba(self.palette.text_primary)
                        })
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(desc),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply_theme(kind, cx);
                    cx.notify();
                }))
                .into_any_element()
            })
            .collect();
        let add_custom = self
            .hoverable(
                "theme-add",
                HoverConfig::new()
                    .bg(self.palette.surface_card, self.palette.brand_bg)
                    .border(self.palette.border_default, self.palette.brand)
                    .radius(radius::LG),
                cx,
            )
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .aspect_ratio(1.0)
            .rounded(px(radius::LG))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .cursor_pointer()
            .child(
                Icon::new(IconName::Plus)
                    .size(px(26.))
                    .text_color(rgba(self.palette.text_tertiary)),
            )
            .child(
                div()
                    .text_size(px(font::BASE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(self.palette.text_secondary))
                    .child(t!("settings.appearance.addCustom").to_string()),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.appearance.addCustomDesc").to_string()),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.push_sys_log("自定义主题编辑器迁移中".into());
                cx.notify();
            }))
            .into_any_element();
        let theme_card = self.settings_card(
            t!("settings.appearance.title").to_string(),
            t!("settings.appearance.subtitle").to_string(),
            div()
                .grid()
                .grid_cols(4)
                .gap(px(spacing::MD))
                .children(themes)
                .child(add_custom)
                .into_any_element(),
        );
        let lang_card = self.settings_card(
            t!("common.language.title").to_string(),
            t!("common.language.desc").to_string(),
            div()
                .flex()
                .gap(px(spacing::SM))
                .child(self.locale_button("zh-CN", t!("common.language.zhCN").to_string(), cx))
                .child(self.locale_button("en-US", t!("common.language.enUS").to_string(), cx))
                .into_any_element(),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::LG))
            .overflow_hidden()
            .child(theme_card)
            .child(lang_card)
            .into_any_element()
    }

    fn locale_button(
        &self,
        locale: &'static str,
        label: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active = self.settings.locale() == locale;
        self.hoverable(
            SharedString::from(format!("locale-{locale}")),
            HoverConfig::new()
                .bg(
                    if active {
                        self.palette.brand_bg
                    } else {
                        self.palette.surface_card
                    },
                    self.palette.surface_hover,
                )
                .border(
                    if active {
                        self.palette.brand
                    } else {
                        self.palette.border_default
                    },
                    self.palette.brand,
                )
                .radius(radius::SM),
            cx,
        )
        .px(px(spacing::LG))
        .py(px(6.))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(if active {
            rgba(self.palette.brand)
        } else {
            rgba(self.palette.border_default)
        })
        .cursor_pointer()
        .text_size(px(font::SM))
        .text_color(if active {
            rgba(self.palette.brand)
        } else {
            rgba(self.palette.text_secondary)
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            rust_i18n::set_locale(locale);
            this.settings.set_locale(locale);
            this.settings.save();
            cx.notify();
        }))
        .child(label)
        .into_any_element()
    }

    fn tool_motd_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        const COLORS: [(u32, &str); 16] = [
            (0x000000FF, "0"),
            (0x0000AAFF, "1"),
            (0x00AA00FF, "2"),
            (0x00AAAAFF, "3"),
            (0xAA0000FF, "4"),
            (0xAA00AAFF, "5"),
            (0xFFAA00FF, "6"),
            (0xAAAAAAFF, "7"),
            (0x555555FF, "8"),
            (0x5555FFFF, "9"),
            (0x55FF55FF, "a"),
            (0x55FFFFFF, "b"),
            (0xFF5555FF, "c"),
            (0xFF55FFFF, "d"),
            (0xFFFF55FF, "e"),
            (0xFFFFFFFF, "f"),
        ];
        let swatches: Vec<AnyElement> = COLORS
            .iter()
            .map(|(color, code)| {
                let code = code.to_string();
                div()
                    .id(SharedString::from(format!("motd-color-{code}")))
                    .size(px(22.))
                    .rounded(px(4.))
                    .bg(rgba(*color))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let mut text = this.motd_input.read(cx).value().to_string();
                        text.push_str(&format!("§{code}"));
                        this.motd_input.update(cx, |state, cx| {
                            state.set_value(text.clone(), window, cx);
                        });
                        this.motd_text = text;
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        let style_button = |icon: IconName, code: &'static str, this: &Shell| -> AnyElement {
            let _ = this;
            let button = div()
                .id(SharedString::from(format!("motd-style-{code}")))
                .size(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .border_1()
                .border_color(rgba(0x00000000))
                .cursor_pointer()
                .text_color(rgba(0x6B7280FF))
                .hover(|style| style.bg(rgba(0x0000000A)))
                .child(Icon::new(icon).size(px(14.)));
            button.into_any_element()
        };
        let _ = style_button;
        let style_codes: [(&'static str, IconName); 6] = [
            ("l", IconName::Bold),
            ("o", IconName::Italic),
            ("n", IconName::Underline),
            ("m", IconName::Strikethrough),
            ("k", IconName::Sparkles),
            ("r", IconName::Eraser),
        ];
        let style_buttons: Vec<AnyElement> = style_codes
            .iter()
            .map(|(code, icon)| {
                let code = code.to_string();
                div()
                    .id(SharedString::from(format!("motd-style-{code}")))
                    .size(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .text_color(rgba(self.palette.text_secondary))
                    .hover(|style| style.bg(rgba(0x0000000A)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let mut text = this.motd_input.read(cx).value().to_string();
                        text.push_str(&format!("§{code}"));
                        this.motd_input.update(cx, |state, cx| {
                            state.set_value(text.clone(), window, cx);
                        });
                        this.motd_text = text;
                        cx.notify();
                    }))
                    .child(Icon::new(*icon).size(px(14.)))
                    .into_any_element()
            })
            .collect();
        let clear = self.tool_button(
            "motd-clear",
            IconName::Eraser,
            t!("tools.motd.clearFormat").to_string(),
            cx,
        );
        let copy_raw = self.tool_button(
            "motd-copy-raw",
            IconName::Copy,
            t!("tools.motd.copyRaw").to_string(),
            cx,
        );
        let copy_escaped = self.tool_button(
            "motd-copy-escaped",
            IconName::Copy,
            t!("tools.motd.copyEscaped").to_string(),
            cx,
        );
        let count = self.motd_text.chars().count();
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(div().min_h(px(84.)).child(Textarea::new(&self.motd_input)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .w(px(48.))
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("tools.motd.color").to_string()),
                    )
                    .children(swatches),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .w(px(48.))
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("tools.motd.style").to_string()),
                    )
                    .children(style_buttons)
                    .child(clear),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::LG))
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(format!(
                                "{} {}",
                                t!("tools.motd.preview").to_string(),
                                t!("tools.motd.charCount", count = count).to_string()
                            )),
                    )
                    .child(copy_raw)
                    .child(copy_escaped),
            )
            .into_any_element()
    }

    fn tool_download_panel(&self, _cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(controls::text_area(
                self,
                &self.tool_dl_urls_input,
                84.,
                self.dl_urls_focused,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .child(
                        div()
                            .w(px(72.))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("tools.download.saveDir").to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tool_dl_dir_input)),
                    )
                    .child(self.tool_button(
                        "tdl-pick-dir",
                        IconName::FolderOpen,
                        t!("tools.download.chooseDir").to_string(),
                        _cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::LG))
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("tools.download.concurrent").to_string()),
                    )
                    .child(
                        div()
                            .h(px(30.))
                            .px(px(spacing::SM))
                            .flex()
                            .items_center()
                            .rounded(px(radius::SM))
                            .border_1()
                            .border_color(rgba(self.palette.border_default))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_primary))
                            .child(self.tool_dl_max_files.to_string()),
                    )
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("tools.download.segments").to_string()),
                    )
                    .child(
                        div()
                            .h(px(30.))
                            .px(px(spacing::SM))
                            .flex()
                            .items_center()
                            .rounded(px(radius::SM))
                            .border_1()
                            .border_color(rgba(self.palette.border_default))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_primary))
                            .child(self.tool_dl_segments.to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .child(self.tool_button(
                        "tdl-start",
                        IconName::Download,
                        t!("tools.download.start").to_string(),
                        _cx,
                    ))
                    .child(self.tool_button(
                        "tdl-clear",
                        IconName::Trash,
                        t!("tools.download.clearFinished").to_string(),
                        _cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(120.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("tools.download.empty").to_string()),
            )
            .into_any_element()
    }

    fn tool_value_panel(
        &self,
        cx: &mut Context<Self>,
        label_key: &'static str,
        placeholder_key: &'static str,
        action_key: &'static str,
        input: &Entity<InputState>,
    ) -> AnyElement {
        let _ = placeholder_key;
        let action = self.tool_button(
            "tool-value-generate",
            IconName::Play,
            t!(action_key).to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .child(
                        div()
                            .w(px(96.))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!(label_key).to_string()),
                    )
                    .child(div().flex_1().child(controls::text_field(self, input)))
                    .child(action),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(140.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.tools.pending").to_string()),
            )
            .into_any_element()
    }

    fn tool_skinpaint_panel(&self, _cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(280.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .bg(rgba(0x0000000A))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.tools.pending").to_string()),
            )
            .into_any_element()
    }

    fn tool_seedmap_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = self.tool_button(
            "seedmap-view",
            IconName::Map,
            t!("tools.seedmap.view").to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .child(
                        div()
                            .w(px(96.))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("tools.seedmap.seedLabel").to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tool_seed_input)),
                    )
                    .child(view),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(280.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("tools.seedmap.empty").to_string()),
            )
            .into_any_element()
    }

    fn tool_worldpreview_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let pick = self.tool_button(
            "worldpreview-pick",
            IconName::FolderOpen,
            t!("tools.worldpreview.chooseFolder").to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(pick)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(280.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("tools.worldpreview.empty").to_string()),
            )
            .into_any_element()
    }

    fn tool_status_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let edition = self.tool_status_edition.clone();
        let edition_label = if edition == "bedrock" {
            t!("tools.status.editionBedrock").to_string()
        } else {
            t!("tools.status.editionJava").to_string()
        };
        let edition_select = controls::select_field(
            self,
            "status-edition",
            edition_label,
            vec![
                ("java".into(), t!("tools.status.editionJava").to_string()),
                (
                    "bedrock".into(),
                    t!("tools.status.editionBedrock").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                this.tool_status_edition = if index == 1 { "bedrock" } else { "java" }.into();
                cx.notify();
            }),
            cx,
        );
        let check = self.tool_button(
            "status-check",
            IconName::RefreshCw,
            t!("tools.status.check").to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tool_status_input)),
                    )
                    .child(div().w(px(120.)).child(edition_select))
                    .child(check),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(Icon::new(IconName::Radio).size(px(13.)))
                    .child(t!("tools.status.hint").to_string()),
            )
            .into_any_element()
    }

    fn settings_tools_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(index) = self.settings_tool {
            let tool = &TOOLS[index];
            let direction = if self.tool_nav_forward { 24.0 } else { -24.0 };
            let content = match index {
                0 => self.tool_status_panel(cx),
                1 => self.tool_motd_panel(cx),
                2 => self.tool_value_panel(
                    cx,
                    "tools.give.item",
                    "tools.give.itemPlaceholder",
                    "tools.give.generate",
                    &self.tool_give_input,
                ),
                3 => self.tool_value_panel(
                    cx,
                    "tools.entity.type",
                    "tools.entity.typePlaceholder",
                    "tools.entity.generate",
                    &self.tool_entity_input,
                ),
                4 => self.tool_value_panel(
                    cx,
                    "tools.command.input",
                    "tools.command.inputPlaceholder",
                    "tools.command.generate",
                    &self.tool_command_input,
                ),
                5 => self.tool_skinpaint_panel(cx),
                6 => self.tool_seedmap_panel(cx),
                7 => self.tool_worldpreview_panel(cx),
                8 => self.tool_download_panel(cx),
                _ => div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(240.))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.tools.pending").to_string())
                    .into_any_element(),
            };
            return div()
                .flex()
                .flex_col()
                .gap(px(spacing::LG))
                .h_full()
                .min_h(px(0.))
                .with_animation(
                    SharedString::from(format!("tool-detail-{index}")),
                    Animation::new(motion::NORMAL).with_easing(motion::ease),
                    move |el, delta| el.opacity(delta).ml(px(direction * (1.0 - delta))),
                )
                .child(
                    self.hoverable(
                        "tool-back",
                        HoverConfig::new()
                            .bg(0x00000000, self.palette.surface_hover)
                            .radius(radius::SM),
                        cx,
                    )
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(spacing::SM))
                    .py(px(4.))
                    .w(px(96.))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_secondary))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings_tool = None;
                        this.tool_nav_forward = false;
                        cx.notify();
                    }))
                    .child(Icon::new(IconName::ArrowLeft).size(px(14.)))
                    .child(t!("settings.tools.back").to_string()),
                )
                .child(self.settings_card(
                    t!(tool.title_key).to_string(),
                    t!(tool.desc_key).to_string(),
                    content,
                ))
                .into_any_element();
        }
        let cards: Vec<AnyElement> = TOOLS
            .iter()
            .enumerate()
            .map(|(index, tool)| {
                self.hoverable(
                    SharedString::from(format!("tool-card-{index}")),
                    HoverConfig::new()
                        .bg(self.palette.surface_card, self.palette.brand_bg)
                        .border(self.palette.border_default, self.palette.brand)
                        .radius(radius::LG),
                    cx,
                )
                .flex()
                .flex_col()
                .items_start()
                .gap(px(spacing::SM))
                .p(px(spacing::LG))
                .rounded(px(radius::LG))
                .border_1()
                .border_color(rgba(self.palette.border_default))
                .cursor_pointer()
                .child(
                    Icon::new(tool.icon)
                        .size(px(20.))
                        .text_color(rgba(self.palette.brand)),
                )
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(self.palette.text_primary))
                        .child(t!(tool.title_key).to_string()),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!(tool.desc_key).to_string()),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings_tool = Some(index);
                    this.tool_nav_forward = true;
                    cx.notify();
                }))
                .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::LG))
            .overflow_hidden()
            .child(
                div()
                    .text_size(px(17.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(self.palette.text_primary))
                    .child(t!("tools.tabs.title").to_string()),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(3)
                    .gap(px(spacing::MD))
                    .children(cards),
            )
            .into_any_element()
    }
}

fn gc_label(gc: &str) -> String {
    match gc {
        "prefer_zgc" => t!("settings.jdk.gc.preferZgc").to_string(),
        "prefer_gen_zgc" => t!("settings.jdk.gc.preferGenerationalZgc").to_string(),
        "standard_g1" => t!("settings.jdk.gc.standardG1").to_string(),
        "custom" => t!("settings.jdk.gc.custom").to_string(),
        _ => t!("settings.jdk.gc.tunedG1").to_string(),
    }
}

fn theme_copy(kind: ThemeKind) -> (String, String) {
    match kind {
        ThemeKind::Grass => (
            t!("settings.appearance.theme.grass.label").to_string(),
            t!("settings.appearance.theme.grass.desc").to_string(),
        ),
        ThemeKind::End => (
            t!("settings.appearance.theme.end.label").to_string(),
            t!("settings.appearance.theme.end.desc").to_string(),
        ),
        ThemeKind::Nether => (
            t!("settings.appearance.theme.nether.label").to_string(),
            t!("settings.appearance.theme.nether.desc").to_string(),
        ),
        ThemeKind::Ice => (
            t!("settings.appearance.theme.ice.label").to_string(),
            t!("settings.appearance.theme.ice.desc").to_string(),
        ),
    }
}
