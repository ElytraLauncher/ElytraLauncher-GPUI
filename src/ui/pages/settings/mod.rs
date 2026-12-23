//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use crate::ui::ds::hover;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::transition;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::update::UpdateState;
use crate::ui::components::activation::on_activate;
use crate::ui::components::card::settings_card as card_component;
use crate::ui::components::nav::{NavItemSpec, nav_item_spec};
use crate::ui::ds::field::{FieldRow, field_row};
use crate::ui::ds::surface::{card_container, page_container};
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
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsTab {
    Launch,
    External,
    Download,
    Appearance,
    Online,
    Log,
    About,
}

impl SettingsTab {
    pub(crate) fn all() -> [SettingsTab; 7] {
        [
            SettingsTab::Launch,
            SettingsTab::External,
            SettingsTab::Download,
            SettingsTab::Appearance,
            SettingsTab::Online,
            SettingsTab::Log,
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
            SettingsTab::About => IconName::Info,
        }
    }
}

impl Shell {
    pub(crate) fn settings_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let log_tab = self.settings_ui.tab == SettingsTab::Log;
        let panel = match self.settings_ui.tab {
            SettingsTab::Launch => self.settings_launch_panel(cx),
            SettingsTab::External => self.settings_external_panel(cx),
            SettingsTab::Download => self.settings_download_panel(cx),
            SettingsTab::Appearance => self.settings_appearance_panel(cx),
            SettingsTab::Online => self.settings_online_panel(cx),
            SettingsTab::Log => self.settings_log_panel(cx),
            SettingsTab::About => self.settings_about_panel(cx),
        };
        let mut panel_wrap = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N16))
            .w_full()
            .min_w(px(0.))
            .child(panel);
        if log_tab {
            panel_wrap = panel_wrap.flex_1().min_h(px(0.));
        }
        let body_id = SharedString::from(format!("settings-body-{}", self.settings_ui.tab.key()));
        let mut body = page_container(body_id, cx)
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
            .rounded_br(self.theme.window_corners.bottom_right)
            .px(px(spacing::N24))
            .pt(px(size::SETTINGS_BODY_PY))
            .pb(px(size::SETTINGS_BODY_PY));
        body = if log_tab {
            body.overflow_hidden()
        } else {
            body.overflow_y_scroll()
        };
        div()
            .flex()
            .flex_1()
            .w_full()
            .min_w(px(0.))
            .min_h_0()
            .h_full()
            .child(self.settings_nav(cx))
            .child(body.child(transition::switch_in(
                SharedString::from(format!("settings-panel-{}", self.settings_ui.tab.key())),
                panel_wrap,
            )))
            .into_any_element()
    }

    pub(crate) fn settings_nav(&self, cx: &mut Context<Self>) -> AnyElement {
        let tabs: Vec<AnyElement> = SettingsTab::all()
            .into_iter()
            .map(|tab| {
                let active = self.settings_ui.tab == tab;
                let mut spec = NavItemSpec::new(
                    SharedString::from(format!("settings-tab-{}", tab.key())),
                    tab.icon(),
                    tab.label(),
                    active,
                );
                if tab == SettingsTab::About
                    && self.settings.update_notifications
                    && self.update.state == UpdateState::Available
                {
                    spec = spec.dot();
                }
                let element = nav_item_spec(self, spec, cx);
                on_activate(element, cx, move |this, _, cx| {
                    hover::reset_all(cx);
                    this.settings_ui.tab = tab;
                    if tab == SettingsTab::Launch {
                        this.refresh_mem_slider(cx);
                    }
                    if tab == SettingsTab::Log {
                        this.load_launcher_log(cx);
                    }
                    cx.notify();
                })
                .into_any_element()
            })
            .collect();
        card_container("settings-nav", cx)
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .w(relative(size::PAGE_NAV_RATIO))
            .min_w(px(size::PAGE_NAV_MIN_W))
            .max_w(px(size::PAGE_NAV_MAX_W))
            .h_full()
            .rounded_bl(self.theme.window_corners.bottom_left)
            .px(px(spacing::N8))
            .py(px(spacing::N12))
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
        field_row(self, FieldRow::new(label, control))
    }
}

fn gc_label(gc: &str) -> String {
    match gc {
        "PreferZgc" | "prefer_zgc" | "zgc" => t!("settings.jdk.gc.preferZgc").to_string(),
        "PreferGenerationalZgc" | "prefer_gen_zgc" | "generation_zgc" => {
            t!("settings.jdk.gc.preferGenerationalZgc").to_string()
        }
        "StandardG1Gc" | "standard_g1" | "g1" => t!("settings.jdk.gc.standardG1").to_string(),
        "Custom" | "custom" => t!("settings.jdk.gc.custom").to_string(),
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
