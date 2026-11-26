//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

use crate::ui::components::controls;

use super::gc_label;

impl Shell {
    pub(crate) fn settings_jdk_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let jdk_options: Vec<(String, String)> = std::iter::once((
            t!("settings.jdk.autoLabel").to_string(),
            t!("settings.jdk.autoDesc").to_string(),
        ))
        .chain(self.jdk_list.iter().map(|jdk| {
            (
                jdk.version.clone(),
                t!(
                    "settings.jdk.optionDesc",
                    vendor = jdk.vendor.clone(),
                    bits = jdk.bits,
                    path = jdk.path.clone()
                )
                .to_string(),
            )
        }))
        .collect();
        let current_jdk = if self.jdk_auto {
            t!("settings.jdk.autoLabel").to_string()
        } else {
            self.jdk_list
                .iter()
                .find(|jdk| Some(&jdk.path) == self.jdk_selected.as_ref())
                .map(|jdk| jdk.version.clone())
                .unwrap_or_else(|| t!("settings.jdk.autoLabel").to_string())
        };
        let known = self.jdk_list.clone();
        let jdk_select = controls::select_field_desc(
            self,
            "jdk-select",
            current_jdk,
            jdk_options,
            std::rc::Rc::new(move |index, this, cx| {
                if index == 0 {
                    this.select_jdk_auto();
                } else if let Some(info) = known.get(index - 1) {
                    this.select_jdk(info.clone());
                }
                cx.notify();
            }),
            cx,
        );
        let refresh = self.tool_button_action(
            "jdk-refresh",
            IconName::RefreshCw,
            t!("settings.jdk.refresh").to_string(),
            std::rc::Rc::new(|this: &mut Shell, cx: &mut Context<Shell>| this.refresh_jdks(cx)),
            cx,
        );
        let custom_dir = self.tool_button_action(
            "jdk-custom",
            IconName::FolderPlus,
            t!("settings.jdk.customDir").to_string(),
            std::rc::Rc::new(|this: &mut Shell, cx: &mut Context<Shell>| {
                this.scan_custom_jdk_dir(cx)
            }),
            cx,
        );
        let majors = [8u32, 17, 21, 25];
        let major_select = controls::select_field(
            self,
            "jdk-major",
            format!("Java {}", self.jdk_download_major),
            majors
                .iter()
                .map(|major| (major.to_string(), format!("Java {major}")))
                .collect(),
            std::rc::Rc::new(move |index, this, cx| {
                this.jdk_download_major = majors[index];
                cx.notify();
            }),
            cx,
        );
        let download_label = if self.jdk_loading {
            t!("settings.jdk.downloading").to_string()
        } else {
            t!("settings.jdk.download").to_string()
        };
        let download = self.tool_button_action(
            "jdk-download",
            IconName::Download,
            download_label,
            std::rc::Rc::new(|this: &mut Shell, cx: &mut Context<Shell>| {
                this.start_jdk_install(this.jdk_download_major, cx);
            }),
            cx,
        );
        let status: Option<AnyElement> = if self.jdk_loading {
            Some(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(spacing::N8))
                    .child(gpui_kit::component::spinner::Spinner::new())
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("settings.jdk.processing").to_string()),
                    )
                    .into_any_element(),
            )
        } else if let Some(error) = &self.jdk_error {
            Some(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.danger))
                    .child(error.clone())
                    .into_any_element(),
            )
        } else {
            self.jdk_notice.as_ref().map(|notice| {
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(notice.clone())
                    .into_any_element()
            })
        };

        let gc = self.settings.launch.gc.clone();
        let gc_label = gc_label(&gc);
        let gc_select = controls::select_field(
            self,
            "jdk-gc",
            gc_label,
            vec![
                (
                    "PreferZgc".into(),
                    t!("settings.jdk.gc.preferZgc").to_string(),
                ),
                (
                    "PreferGenerationalZgc".into(),
                    t!("settings.jdk.gc.preferGenerationalZgc").to_string(),
                ),
                (
                    "StandardG1Gc".into(),
                    t!("settings.jdk.gc.standardG1").to_string(),
                ),
                (
                    "TunedG1Gc".into(),
                    t!("settings.jdk.gc.tunedG1").to_string(),
                ),
                ("Custom".into(), t!("settings.jdk.gc.custom").to_string()),
            ],
            std::rc::Rc::new(|index, this, cx| {
                let values = [
                    "PreferZgc",
                    "PreferGenerationalZgc",
                    "StandardG1Gc",
                    "TunedG1Gc",
                    "Custom",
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
                .gap(px(spacing::N16))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .child(div().flex_1().min_w(px(0.)).child(jdk_select))
                        .child(refresh)
                        .child(custom_dir),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(spacing::N12))
                        .px(px(spacing::N10))
                        .py(px(spacing::N8))
                        .bg(rgba(self.palette.surface_page))
                        .border_1()
                        .border_color(rgba(self.palette.border_default))
                        .rounded(px(radius::MD))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(font::SM))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba(self.palette.text_secondary))
                                .child(t!("settings.jdk.downloadMissing").to_string()),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(spacing::N8))
                                .child(div().w(px(88.)).child(major_select))
                                .child(download),
                        ),
                )
                .children(status)
                .child(
                    div()
                        .h(px(1.))
                        .w_full()
                        .bg(rgba(self.palette.border_default)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N8))
                        .child(
                            self.settings_field_row(
                                t!("settings.jdk.jvmArgs").to_string(),
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N8))
                                    .child(div().flex_1().child(controls::text_field_clear(
                                        self,
                                        &self.launch.jvm_args_input,
                                    )))
                                    .child(
                                        self.hoverable(
                                            "jvm-add",
                                            HoverConfig::new()
                                                .border(
                                                    self.palette.border_default,
                                                    self.palette.brand,
                                                )
                                                .fg(self.palette.text_secondary, self.palette.brand)
                                                .radius(radius::MD),
                                            cx,
                                        )
                                        .h(px(size::BUTTON_H))
                                        .px(px(spacing::N14))
                                        .flex()
                                        .items_center()
                                        .gap(px(spacing::N6))
                                        .rounded(px(radius::MD))
                                        .border_1()
                                        .border_color(rgba(self.palette.border_default))
                                        .cursor_pointer()
                                        .text_size(px(font::SM))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.add_jvm_arg(window, cx);
                                        }))
                                        .child(Icon::new(IconName::Plus).size(px(size::ICON_SM)))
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
                        .gap(px(spacing::N8))
                        .child(
                            self.settings_field_row(
                                t!("settings.jdk.gameArgs").to_string(),
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N8))
                                    .child(div().flex_1().child(controls::text_field_clear(
                                        self,
                                        &self.launch.game_args_input,
                                    )))
                                    .child(
                                        self.hoverable(
                                            "game-add",
                                            HoverConfig::new()
                                                .border(
                                                    self.palette.border_default,
                                                    self.palette.brand,
                                                )
                                                .fg(self.palette.text_secondary, self.palette.brand)
                                                .radius(radius::MD),
                                            cx,
                                        )
                                        .h(px(size::BUTTON_H))
                                        .px(px(spacing::N14))
                                        .flex()
                                        .items_center()
                                        .gap(px(spacing::N6))
                                        .rounded(px(radius::MD))
                                        .border_1()
                                        .border_color(rgba(self.palette.border_default))
                                        .cursor_pointer()
                                        .text_size(px(font::SM))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.add_game_arg(window, cx);
                                        }))
                                        .child(Icon::new(IconName::Plus).size(px(size::ICON_SM)))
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
                        .gap(px(spacing::N16))
                        .child(wrapper)
                        .child(agent)
                        .child(gpu),
                )
                .into_any_element(),
        )
    }
}
