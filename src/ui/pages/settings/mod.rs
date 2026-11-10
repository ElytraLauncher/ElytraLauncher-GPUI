//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::theme::*;

use crate::ui::motion::HoverConfig;

mod about;
mod appearance;
mod auto_tasks;
mod download;
mod external;
mod jdk;
mod launch;
mod log;
mod online;
mod tool_command;
mod tool_entity;
mod tool_give;
mod tool_skinpaint;
mod tools;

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

    pub(crate) fn key(self) -> &'static str {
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

    pub(crate) fn label(self) -> String {
        t!(format!("settings.tabs.{}", self.key())).to_string()
    }

    pub(crate) fn icon(self) -> IconName {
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
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.close_all_menus(cx);
                        }),
                    )
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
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
                            .w_full()
                            .min_w(px(0.))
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

    pub(crate) fn settings_nav(&self, cx: &mut Context<Self>) -> AnyElement {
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

    pub(crate) fn settings_card(
        &self,
        title: String,
        subtitle: String,
        body: AnyElement,
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w(px(0.))
            .gap(px(spacing::LG))
            .px(px(24.))
            .py(px(20.))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(12.))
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

    pub(crate) fn settings_field_row(&self, label: String, control: AnyElement) -> AnyElement {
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
