//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::on_activate;
use crate::ui::components::card::settings_card as card_component;
use crate::ui::components::nav::nav_item;
use crate::ui::theme::*;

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
                    .px(px(spacing::N24))
                    .pt(px(size::SETTINGS_BODY_PY))
                    .pb(px(size::SETTINGS_BODY_PY))
                    .overflow_y_scroll()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N16))
                            .w_full()
                            .max_w(px(size::CONTENT_MAX_W))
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
                                |el, delta| el.opacity(delta),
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
                let element = nav_item(
                    self,
                    SharedString::from(format!("settings-tab-{}", tab.key())),
                    tab.icon(),
                    tab.label(),
                    active,
                    cx,
                );
                on_activate(element, cx, move |this, _, cx| {
                    this.settings_tab = tab;
                    this.settings_tool = None;
                    if tab == SettingsTab::Launch {
                        this.refresh_mem_slider(cx);
                    }
                    cx.notify();
                })
                .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .w(px(size::SETTINGS_NAV_W))
            .h_full()
            .bg(rgba(self.palette.surface_card))
            .border_r_1()
            .border_color(rgba(self.palette.border_default))
            .px(px(spacing::N8))
            .py(px(spacing::N12))
            .child(
                div()
                    .px(px(spacing::N12))
                    .py(px(spacing::N8))
                    .text_size(px(font::XS))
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
        card_component(self, title, subtitle, body)
    }

    pub(crate) fn settings_field_row(&self, label: String, control: AnyElement) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap(px(spacing::N12))
            .min_h(px(32.))
            .child(
                div()
                    .w(px(size::FORM_LABEL_W))
                    .flex_none()
                    .text_size(px(font::BASE))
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
