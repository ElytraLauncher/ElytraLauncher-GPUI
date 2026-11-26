use std::path::Path;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::Input;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::model::versions::loader_title;
use crate::app::{Nav, Shell};
use crate::ui::components::controls;
use crate::ui::format::fmt_size;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::{color, font, lerp_color, motion, radius, size, spacing};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DetailTab {
    Mods,
    Upgrade,
    Saves,
    Resourcepacks,
    Shaderpacks,
    Datapacks,
    Server,
    LaunchOptions,
    AutoTasks,
    Misc,
    Logs,
    Export,
}

/// 启动页右侧版本卡的精简资源 tab；完整 12 项只在实例设置页出现。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LaunchTab {
    Saves,
    Mods,
    Resourcepacks,
    Datapacks,
    Shaderpacks,
}

impl LaunchTab {
    pub(crate) fn all() -> [LaunchTab; 5] {
        [
            LaunchTab::Saves,
            LaunchTab::Mods,
            LaunchTab::Resourcepacks,
            LaunchTab::Datapacks,
            LaunchTab::Shaderpacks,
        ]
    }

    pub(crate) fn icon(self) -> IconName {
        match self {
            LaunchTab::Saves => IconName::Map,
            LaunchTab::Mods => IconName::Puzzle,
            LaunchTab::Resourcepacks => IconName::Palette,
            LaunchTab::Datapacks => IconName::Database,
            LaunchTab::Shaderpacks => IconName::Sun,
        }
    }

    pub(crate) fn dir_name(self) -> &'static str {
        match self {
            LaunchTab::Saves => "saves",
            LaunchTab::Mods => "mods",
            LaunchTab::Resourcepacks => "resourcepacks",
            LaunchTab::Datapacks => "datapacks",
            LaunchTab::Shaderpacks => "shaderpacks",
        }
    }

    pub(crate) fn empty(self) -> String {
        match self {
            LaunchTab::Saves => t!("launch.version.emptyWorlds").to_string(),
            LaunchTab::Mods => t!("launch.version.emptyMods").to_string(),
            LaunchTab::Resourcepacks => t!("launch.version.emptyResourcepacks").to_string(),
            LaunchTab::Datapacks => t!("launch.version.emptyDatapacks").to_string(),
            LaunchTab::Shaderpacks => t!("launch.version.emptyShaderpacks").to_string(),
        }
    }
}

impl DetailTab {
    fn all() -> [DetailTab; 12] {
        [
            DetailTab::Mods,
            DetailTab::Upgrade,
            DetailTab::Saves,
            DetailTab::Resourcepacks,
            DetailTab::Shaderpacks,
            DetailTab::Datapacks,
            DetailTab::Server,
            DetailTab::LaunchOptions,
            DetailTab::AutoTasks,
            DetailTab::Misc,
            DetailTab::Logs,
            DetailTab::Export,
        ]
    }

    fn label(self) -> String {
        t!(match self {
            DetailTab::Mods => "settings.version.setup.tabs.mods",
            DetailTab::Upgrade => "settings.version.setup.tabs.upgrade",
            DetailTab::Saves => "settings.version.setup.tabs.saves",
            DetailTab::Resourcepacks => "settings.version.setup.tabs.resourcepacks",
            DetailTab::Shaderpacks => "settings.version.setup.tabs.shaderpacks",
            DetailTab::Datapacks => "settings.version.setup.tabs.datapacks",
            DetailTab::Server => "settings.version.setup.tabs.server",
            DetailTab::LaunchOptions => "settings.version.setup.tabs.launchOptions",
            DetailTab::AutoTasks => "settings.version.setup.tabs.autoTasks",
            DetailTab::Misc => "settings.version.setup.tabs.misc",
            DetailTab::Logs => "settings.version.setup.tabs.logs",
            DetailTab::Export => "settings.version.setup.tabs.export",
        })
        .to_string()
    }

    fn icon(self) -> IconName {
        match self {
            DetailTab::Mods => IconName::Puzzle,
            DetailTab::Upgrade => IconName::ArrowUp,
            DetailTab::Saves => IconName::Map,
            DetailTab::Resourcepacks => IconName::Palette,
            DetailTab::Shaderpacks => IconName::Sun,
            DetailTab::Datapacks => IconName::Database,
            DetailTab::Server => IconName::Server,
            DetailTab::LaunchOptions => IconName::SlidersHorizontal,
            DetailTab::AutoTasks => IconName::Play,
            DetailTab::Misc => IconName::ImagePlus,
            DetailTab::Logs => IconName::FileText,
            DetailTab::Export => IconName::Upload,
        }
    }

    pub(crate) fn dir_name(self) -> &'static str {
        match self {
            DetailTab::Mods => "mods",
            DetailTab::Saves => "saves",
            DetailTab::Resourcepacks => "resourcepacks",
            DetailTab::Datapacks => "datapacks",
            DetailTab::Shaderpacks => "shaderpacks",
            _ => "",
        }
    }

    fn empty(self) -> String {
        match self {
            DetailTab::Saves => t!("launch.version.emptyWorlds").to_string(),
            DetailTab::Mods => t!("launch.version.emptyMods").to_string(),
            DetailTab::Resourcepacks => t!("launch.version.emptyResourcepacks").to_string(),
            DetailTab::Datapacks => t!("launch.version.emptyDatapacks").to_string(),
            DetailTab::Shaderpacks => t!("launch.version.emptyShaderpacks").to_string(),
            _ => t!("launch.version.emptyMods").to_string(),
        }
    }
}

pub(crate) fn loader_icon_path(loader: &str) -> &'static str {
    match loader {
        "fabric" => "assets/loader/fabric.png",
        "forge" => "assets/loader/forge.png",
        "neoforge" => "assets/loader/neoforge.png",
        "optifine" => "assets/loader/optifine.png",
        "quilt" => "assets/loader/quilt.png",
        _ => "assets/loader/vanilla.png",
    }
}

impl Shell {
    /// 实例设置外壳：左侧 240 导航 + 右侧内容，对齐 Tauri 版 VersionSetup 布局。
    pub(crate) fn instance_settings_shell(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(version) = self
            .selected
            .and_then(|index| self.versions.get(index))
            .cloned()
        else {
            return div()
                .flex()
                .items_center()
                .justify_center()
                .size_full()
                .child(t!("settings.version.select.noVersions").to_string())
                .into_any_element();
        };
        div()
            .flex()
            .size_full()
            .min_h_0()
            .child(self.instance_settings_nav(&version, cx))
            .child(self.instance_settings_body(&version, cx))
            .into_any_element()
    }

    fn instance_settings_nav(
        &self,
        version: &crate::app::model::versions::VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut nav = div()
            .id("settings-nav")
            .w(px(240.))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(2.))
            .p(px(spacing::N12))
            .min_h_0()
            .overflow_y_scroll()
            .bg(rgba(self.palette.surface_card))
            .border_r_1()
            .border_color(rgba(self.palette.border_default));
        for tab in DetailTab::all() {
            let active = self.detail_tab == tab;
            let tab_id = tab as u8;
            let id = SharedString::from(format!("settings-nav-{tab_id}"));
            let hovered = self
                .hover_states
                .get(&id)
                .map(|state| state.hovered)
                .unwrap_or(false);
            let refreshable = !tab.dir_name().is_empty() && tab != DetailTab::Export;
            let label = tab.label();

            let mut item = self
                .hoverable(
                    id,
                    HoverConfig::new()
                        .bg(
                            if active {
                                self.palette.brand_bg
                            } else {
                                color::TRANSPARENT
                            },
                            self.palette.surface_hover,
                        )
                        .radius(radius::SM),
                    cx,
                )
                .h(px(36.))
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .px(px(spacing::N12))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .text_size(px(font::BASE))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if active {
                    rgba(self.palette.brand)
                } else {
                    rgba(self.palette.text_secondary)
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.detail_tab = tab;
                    this.refresh_detail_items();
                    this.hover_states.clear();
                    cx.notify();
                }))
                .child(Icon::new(tab.icon()).size(px(16.)).text_color(if active {
                    rgba(self.palette.brand)
                } else {
                    rgba(self.palette.text_tertiary)
                }))
                .child(div().flex_1().min_w_0().child(label));
            if refreshable {
                item = item.child(
                    div()
                        .id(SharedString::from(format!("settings-refresh-{tab_id}")))
                        .w(px(22.))
                        .h(px(22.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::SM))
                        .opacity(if hovered { 1.0 } else { 0.0 })
                        .hover(|style| style.bg(rgba(self.palette.brand_bg)))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.detail_tab = tab;
                            this.refresh_detail_items();
                            cx.notify();
                        }))
                        .child(
                            Icon::new(IconName::RefreshCw)
                                .size(px(12.))
                                .text_color(rgba(self.palette.text_tertiary)),
                        ),
                );
            }
            nav = nav.child(item);
        }
        let _ = version;
        nav.into_any_element()
    }

    fn instance_settings_body(
        &self,
        version: &crate::app::model::versions::VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let content = if self.detail_tab.dir_name().is_empty() {
            self.settings_placeholder(cx)
        } else {
            self.settings_resource_page(version, cx)
        };
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgba(self.palette.surface_page))
            .child(content)
            .into_any_element()
    }

    fn settings_resource_page(
        &self,
        version: &crate::app::model::versions::VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_mods = self.detail_tab == DetailTab::Mods;
        let query = if is_mods {
            self.detail_search.read(cx).value().trim().to_lowercase()
        } else {
            String::new()
        };
        let items: Vec<(String, bool, bool, u64)> = self
            .detail_items
            .iter()
            .filter(|item| query.is_empty() || item.name.to_lowercase().contains(&query))
            .map(|item| (item.name.clone(), item.enabled, item.is_dir, item.size))
            .collect();
        let total = items.len();
        let mut page = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .flex_1()
            .min_w_0()
            .min_h_0()
            .p(px(spacing::N20));
        if is_mods {
            page = page.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .h(px(36.))
                    .px(px(spacing::N10))
                    .rounded(px(radius::MD))
                    .bg(rgba(self.palette.surface_card))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .child(
                        Icon::new(IconName::Search)
                            .size(px(16.))
                            .text_color(rgba(self.palette.text_tertiary)),
                    )
                    .child(div().flex_1().child(Input::new(&self.detail_search))),
            );
        }
        if !query.is_empty() && total == 0 {
            page = page.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(font::BASE))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(
                        t!(
                            "settings.version.setup.mods.noMatch",
                            query = query.as_str()
                        )
                        .to_string(),
                    ),
            );
            return page.into_any_element();
        }
        let mut panel = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .rounded(px(radius::LG))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(spacing::N12))
                    .px(px(spacing::N16))
                    .py(px(spacing::N10))
                    .border_b_1()
                    .border_color(rgba(self.palette.border_default))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N16))
                            .child(
                                div()
                                    .text_size(px(font::SM))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(self.palette.brand))
                                    .border_b_2()
                                    .border_color(rgba(self.palette.brand))
                                    .pb(px(spacing::N8))
                                    .child(
                                        t!("settings.version.setup.mods.tabAll", count = total)
                                            .to_string(),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(self.palette.text_tertiary))
                                    .pb(px(spacing::N8))
                                    .child(
                                        t!("settings.version.setup.mods.tabUpdatable", count = 0)
                                            .to_string(),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(self.settings_action_button(
                                "settings-check-updates",
                                IconName::RefreshCw,
                                t!("settings.version.setup.mods.checkUpdates").to_string(),
                                cx,
                            ))
                            .child(self.settings_action_button(
                                "settings-open-folder",
                                IconName::FolderOpen,
                                t!("settings.version.setup.common.openFolder").to_string(),
                                cx,
                            )),
                    ),
            );
        if items.is_empty() {
            panel = panel.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(spacing::N24))
                    .text_size(px(font::BASE))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(if is_mods {
                        t!("launch.version.emptyMods").to_string()
                    } else {
                        self.detail_tab.empty()
                    }),
            );
        } else {
            let mut list = div()
                .id("settings-resource-list")
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .p(px(spacing::N12))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll();
            for (name, enabled, is_dir, size) in items {
                list = list.child(self.settings_resource_row(name, enabled, is_dir, size, cx));
            }
            panel = panel.child(list);
        }
        page = page.child(panel);
        let _ = version;
        page.into_any_element()
    }

    fn settings_action_button(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(5.))
            .px(px(spacing::N10))
            .py(px(spacing::N6))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .text_size(px(font::SM))
            .text_color(rgba(self.palette.text_secondary))
            .cursor_pointer()
            .hover(|style| {
                style
                    .border_color(rgba(self.palette.brand))
                    .text_color(rgba(self.palette.brand))
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                if id == "settings-open-folder" {
                    if let Some(dir) = this.current_version_dir() {
                        let target = if this.detail_tab.dir_name().is_empty() {
                            dir
                        } else {
                            dir.join(this.detail_tab.dir_name())
                        };
                        let _ = std::fs::create_dir_all(&target);
                        let _ = std::process::Command::new("explorer").arg(target).spawn();
                    }
                } else {
                    this.refresh_detail_items();
                }
                cx.notify();
            }))
            .child(Icon::new(icon).size(px(14.)))
            .child(label)
            .into_any_element()
    }

    fn settings_resource_row(
        &self,
        name: String,
        enabled: bool,
        is_dir: bool,
        size: u64,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = SharedString::from(format!("settings-resource-{name}"));
        let hovered = self
            .hover_states
            .get(&id)
            .map(|state| state.hovered)
            .unwrap_or(false);
        let kind = self.detail_tab.dir_name().to_string();
        let toggle_kind = kind.clone();
        let action_name = name.clone();
        let toggle_name = name.clone();
        let enabled_for_icon = enabled;
        self.hoverable(
            id,
            HoverConfig::new()
                .bg(self.palette.surface_card, self.palette.surface_hover)
                .border(self.palette.border_default, self.palette.border_strong)
                .radius(radius::MD),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(spacing::N12))
        .p(px(spacing::N12))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(rgba(self.palette.border_default))
        .child(
            div()
                .w(px(40.))
                .h(px(40.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .bg(rgba(self.palette.brand_bg))
                .child(
                    Icon::new(if is_dir {
                        IconName::Folder
                    } else if self.detail_tab == DetailTab::Mods {
                        IconName::Puzzle
                    } else {
                        IconName::File
                    })
                    .size(px(20.))
                    .text_color(rgba(self.palette.brand)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(self.palette.text_primary))
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(name),
                )
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(format!(
                            "{}{}{}",
                            fmt_size(size),
                            if enabled { "" } else { " · " },
                            if enabled {
                                String::new()
                            } else {
                                t!("settings.version.setup.mods.disabledBadge").to_string()
                            }
                        )),
                ),
        )
        .child(
            div()
                .w(px(72.))
                .flex_none()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(4.))
                .child(if hovered {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(
                            div()
                                .id(SharedString::from(format!(
                                    "settings-toggle-{}",
                                    toggle_name
                                )))
                                .w(px(28.))
                                .h(px(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(radius::SM))
                                .cursor_pointer()
                                .hover(|style| style.bg(rgba(self.palette.surface_hover)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_resource(&toggle_kind, &toggle_name);
                                    cx.notify();
                                }))
                                .child(
                                    Icon::new(if enabled_for_icon {
                                        IconName::Eye
                                    } else {
                                        IconName::EyeOff
                                    })
                                    .size(px(15.))
                                    .text_color(rgba(self.palette.text_tertiary)),
                                ),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!(
                                    "settings-delete-{}",
                                    action_name
                                )))
                                .w(px(28.))
                                .h(px(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(radius::SM))
                                .cursor_pointer()
                                .hover(|style| style.bg(rgba(self.palette.surface_hover)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.delete_resource(&kind, &action_name);
                                    cx.notify();
                                }))
                                .child(
                                    Icon::new(IconName::Trash)
                                        .size(px(15.))
                                        .text_color(rgba(self.palette.text_tertiary)),
                                ),
                        )
                        .into_any_element()
                } else {
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(fmt_size(size))
                        .into_any_element()
                }),
        )
        .into_any_element()
    }

    fn settings_placeholder(&self, _cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .p(px(spacing::N24))
            .child(
                div()
                    .max_w(px(420.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(spacing::N12))
                    .text_center()
                    .child(
                        div()
                            .w(px(52.))
                            .h(px(52.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius::LG))
                            .bg(rgba(self.palette.brand_bg))
                            .child(
                                Icon::new(self.detail_tab.icon())
                                    .size(px(24.))
                                    .text_color(rgba(self.palette.brand)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(font::LG))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(self.palette.text_primary))
                            .child(self.detail_tab.label()),
                    )
                    .child(
                        div()
                            .text_size(px(font::BASE))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("settings.version.setup.notMigrated").to_string()),
                    ),
            )
            .into_any_element()
    }

    #[allow(dead_code)]
    pub(crate) fn version_detail_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(version) = self.selected.and_then(|index| self.versions.get(index)) else {
            return div()
                .flex()
                .flex_1()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spacing::N12))
                .text_size(px(font::MD))
                .text_color(rgba(self.palette.text_tertiary))
                .child(
                    Icon::new(IconName::FileText)
                        .size(px(size::ICON_2XL))
                        .opacity(0.3),
                )
                .child(t!("launch.noSelection").to_string())
                .into_any_element();
        };

        let tab = self.launch_tab;
        let subtitle = format!(
            "{} {}",
            loader_title(&version.loader),
            version.loader_version
        );
        let online = self.online_panel(cx);
        let cx_ref = &*cx;

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(radius::LG))
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(spacing::N16))
                    .py(px(spacing::N12))
                    .border_b_1()
                    .border_color(rgba(self.palette.border_default))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N12))
                            .child(
                                img(Path::new(loader_icon_path(&version.loader)))
                                    .size(px(size::ICON_LG))
                                    .object_fit(ObjectFit::Contain),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(px(font::XL))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgba(self.palette.text_primary))
                                            .child(version.id.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(font::BASE))
                                            .text_color(rgba(self.palette.text_tertiary))
                                            .child(subtitle),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(spacing::N4))
                            .child(
                                self.detail_icon_button(
                                    "detail-setup",
                                    IconName::Settings2,
                                    cx_ref,
                                )
                                .on_click(cx_ref.listener(
                                    |this, _, _, cx| {
                                        this.detail_tab = DetailTab::Mods;
                                        this.refresh_detail_items();
                                        this.instance_detail = true;
                                        this.active = crate::app::Nav::InstanceManage;
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(self.detail_icon_button(
                                "detail-icon",
                                IconName::ImagePlus,
                                cx_ref,
                            ))
                            .child(self.detail_icon_button(
                                "detail-rename",
                                IconName::Pencil,
                                cx_ref,
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .w(px(size::DETAIL_RAIL_W))
                            .flex()
                            .flex_col()
                            .items_center()
                            .py(px(spacing::N8))
                            .gap(px(spacing::N6))
                            .border_r_1()
                            .border_color(rgba(self.palette.border_default))
                            .children(LaunchTab::all().map(|item| {
                                let active = item == tab;
                                let id = SharedString::from(format!("detail-tab-{}", item as u8));
                                let state = self.hover_states.get(&id).copied().unwrap_or_default();
                                let base = if active {
                                    self.palette.brand
                                } else {
                                    self.palette.text_tertiary
                                };
                                let hover = self.palette.text_primary;
                                let key = state.key;
                                let hovered = state.hovered;
                                let icon = Icon::new(item.icon())
                                    .size(px(size::ICON_MD))
                                    .cursor_pointer()
                                    .with_animation(
                                        SharedString::from(format!("tab-fg-{key}")),
                                        Animation::new(motion::FAST).with_easing(motion::ease),
                                        move |icon, delta| {
                                            let color = if key == 0 {
                                                base
                                            } else {
                                                lerp_color(
                                                    base,
                                                    hover,
                                                    if hovered { delta } else { 1.0 - delta },
                                                )
                                            };
                                            icon.text_color(rgba(color))
                                        },
                                    );
                                self.hoverable(
                                    id,
                                    HoverConfig::new()
                                        .bg(color::TRANSPARENT, self.palette.brand_bg)
                                        .radius(radius::MD),
                                    cx_ref,
                                )
                                .size(px(size::ICON_BOX_XL))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .right_0()
                                        .bottom_0()
                                        .rounded(px(radius::MD))
                                        .cursor_pointer()
                                        .bg(rgba(self.palette.brand_bg))
                                        .with_animation(
                                            SharedString::from(format!(
                                                "tab-active-{}-{active}",
                                                item as u8
                                            )),
                                            Animation::new(motion::NORMAL)
                                                .with_easing(motion::ease),
                                            move |el, delta| {
                                                el.opacity(if active { delta } else { 0.0 })
                                            },
                                        ),
                                )
                                .on_click(cx_ref.listener(move |this, _, _, cx| {
                                    this.launch_tab = item;
                                    this.refresh_launch_items();
                                    cx.notify();
                                }))
                                .child(icon)
                            }))
                            .child(div().flex_1())
                            .child(
                                self.hoverable(
                                    "detail-open-folder",
                                    HoverConfig::new()
                                        .border(self.palette.border_default, self.palette.brand)
                                        .radius(radius::MD),
                                    cx_ref,
                                )
                                .size(px(size::ICON_BOX_XL))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_color(rgba(self.palette.text_secondary))
                                .child(Icon::new(IconName::FolderOpen).size(px(size::ICON_SM))),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .child(if self.detail_items.is_empty() {
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(spacing::N12))
                                    .child(
                                        Icon::new(tab.icon())
                                            .size(px(size::ICON_2XL))
                                            .text_color(rgba(self.palette.text_tertiary)),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(font::BASE))
                                            .text_color(rgba(self.palette.text_tertiary))
                                            .child(tab.empty()),
                                    )
                                    .into_any_element()
                            } else {
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .overflow_hidden()
                                    .children(self.detail_items.iter().take(50).map(|item| {
                                        let item_name = item.name.clone();
                                        let kind = tab.dir_name().to_string();
                                        let row_id =
                                            SharedString::from(format!("res-{kind}-{}", item.name));
                                        let state = self
                                            .hover_states
                                            .get(&row_id)
                                            .copied()
                                            .unwrap_or_default();
                                        let enabled = item.enabled;
                                        let is_dir = item.is_dir;
                                        let size = item.size;
                                        let toggle_kind = kind.clone();
                                        let toggle_name = item_name.clone();
                                        let delete_kind = kind.clone();
                                        let delete_name = item_name.clone();
                                        let name_color = if enabled {
                                            self.palette.text_primary
                                        } else {
                                            self.palette.text_tertiary
                                        };
                                        self.hoverable(
                                            row_id,
                                            HoverConfig::new()
                                                .bg(color::TRANSPARENT, self.palette.surface_hover),
                                            cx_ref,
                                        )
                                        .flex()
                                        .items_center()
                                        .gap(px(spacing::N8))
                                        .px(px(spacing::N12))
                                        .py(px(spacing::N8))
                                        .child(
                                            Icon::new(if is_dir {
                                                IconName::Folder
                                            } else {
                                                IconName::File
                                            })
                                            .size(px(size::ICON_SM))
                                            .text_color(rgba(self.palette.text_tertiary)),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_size(px(font::SM))
                                                .text_color(rgba(name_color))
                                                .child(item_name.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(font::XS))
                                                .text_color(rgba(self.palette.text_tertiary))
                                                .child(fmt_size(size)),
                                        )
                                        .child(
                                            if state.hovered {
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(spacing::N2))
                                                    .child(
                                                        self.hoverable(
                                                            SharedString::from(format!(
                                                                "res-toggle-{kind}-{item_name}"
                                                            )),
                                                            HoverConfig::new()
                                                                .bg(
                                                                    color::TRANSPARENT,
                                                                    self.palette.surface_hover,
                                                                )
                                                                .fg(
                                                                    self.palette.text_secondary,
                                                                    self.palette.brand,
                                                                )
                                                                .radius(radius::SM),
                                                            cx_ref,
                                                        )
                                                        .size(px(size::ICON_ACTION))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .rounded(px(radius::SM))
                                                        .cursor_pointer()
                                                        .on_click(cx_ref.listener(
                                                            move |this, _, _, cx| {
                                                                this.toggle_resource(
                                                                    &toggle_kind,
                                                                    &toggle_name,
                                                                );
                                                                cx.notify();
                                                            },
                                                        ))
                                                        .child(
                                                            Icon::new(if enabled {
                                                                IconName::EyeOff
                                                            } else {
                                                                IconName::Eye
                                                            })
                                                            .size(px(size::ICON_SM)),
                                                        ),
                                                    )
                                                    .child(
                                                        self.hoverable(
                                                            SharedString::from(format!(
                                                                "res-delete-{kind}-{item_name}"
                                                            )),
                                                            HoverConfig::new()
                                                                .bg(
                                                                    color::TRANSPARENT,
                                                                    self.palette.danger_bg,
                                                                )
                                                                .fg(
                                                                    self.palette.text_secondary,
                                                                    self.palette.danger,
                                                                )
                                                                .radius(radius::SM),
                                                            cx_ref,
                                                        )
                                                        .size(px(size::ICON_ACTION))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .rounded(px(radius::SM))
                                                        .cursor_pointer()
                                                        .on_click(cx_ref.listener(
                                                            move |this, _, _, cx| {
                                                                this.close_all_transient_popups(cx);
                                                                this.pending_delete = Some((
                                                                    delete_kind.clone(),
                                                                    delete_name.clone(),
                                                                ));
                                                                cx.notify();
                                                            },
                                                        ))
                                                        .child(
                                                            Icon::new(IconName::Trash)
                                                                .size(px(size::ICON_SM)),
                                                        ),
                                                    )
                                                    .into_any_element()
                                            } else {
                                                div().into_any_element()
                                            },
                                        )
                                    }))
                                    .child(if self.detail_items.len() > 50 {
                                        div()
                                            .px(px(spacing::N12))
                                            .py(px(spacing::N8))
                                            .text_size(px(font::XS))
                                            .text_color(rgba(self.palette.text_tertiary))
                                            .child(format!("+{}", self.detail_items.len() - 50))
                                            .into_any_element()
                                    } else {
                                        div().into_any_element()
                                    })
                                    .into_any_element()
                            })
                            .with_animation(
                                SharedString::from(format!("detail-{}", tab as u8)),
                                Animation::new(motion::NORMAL).with_easing(motion::ease),
                                |el, delta| el.opacity(delta),
                            ),
                    ),
            )
            .child(online)
            .child(
                div()
                    .flex()
                    .gap(px(spacing::N8))
                    .p(px(spacing::N12))
                    .border_t_1()
                    .border_color(rgba(self.palette.border_default))
                    .child(self.detail_foot_button(
                        "detail-folder",
                        IconName::FolderOpen,
                        t!("launch.action.gameFolder").to_string(),
                        cx_ref,
                    ))
                    .child(self.detail_foot_button(
                        "detail-repair",
                        IconName::Wrench,
                        t!("launch.action.repair").to_string(),
                        cx_ref,
                    )),
            )
            .into_any_element()
    }

    fn online_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let expanded = self.accounts.online_expanded;
        let closing = self.accounts.online_closing;
        let host_tab = self.accounts.online_tab == 0;
        let trigger = self
            .hoverable(
                "online-header",
                HoverConfig::new()
                    .bg(self.palette.surface_card, self.palette.surface_hover)
                    .radius(0.0),
                cx,
            )
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .h(px(size::ONLINE_HEADER_H))
            .px(px(spacing::N12))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| {
                if this.accounts.online_expanded {
                    this.start_online_close(cx);
                } else {
                    this.accounts.online_expanded = true;
                    cx.notify();
                }
            }))
            .child(
                Icon::new(IconName::Users)
                    .size(px(size::ICON_SM))
                    .text_color(rgba(self.palette.text_secondary)),
            )
            .child(
                div()
                    .text_size(px(font::SM))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(self.palette.text_secondary))
                    .child(t!("tools.online.title").to_string()),
            )
            .child(
                div()
                    .flex_1()
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("tools.online.statusIdle").to_string()),
            )
            .child(
                div()
                    .size(px(size::STATUS_DOT))
                    .rounded_full()
                    .bg(rgba(self.palette.text_tertiary)),
            )
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(size::ICON_SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .with_animation(
                        SharedString::from(format!("online-chevron-{expanded}")),
                        Animation::new(motion::FAST).with_easing(motion::ease),
                        move |icon, delta| {
                            let angle = if expanded {
                                std::f32::consts::PI * delta
                            } else {
                                std::f32::consts::PI * (1.0 - delta)
                            };
                            icon.rotate(radians(angle))
                        },
                    ),
            );
        let popover = if expanded {
            let primary =
                |id: &'static str, icon: IconName, label: String, cx: &mut Context<Self>| {
                    simple_button(self, SharedString::from(id), icon, label, true, cx)
                };
            let secondary =
                |id: &'static str, icon: IconName, label: String, cx: &mut Context<Self>| {
                    simple_button(self, SharedString::from(id), icon, label, false, cx)
                };
            let tab = |host: bool, label: String, cx: &mut Context<Self>| -> Stateful<Div> {
                let active = host_tab == host;
                div()
                    .id(SharedString::from(if host {
                        "online-tab-host"
                    } else {
                        "online-tab-join"
                    }))
                    .flex_1()
                    .h(px(30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .text_size(px(font::BASE))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(if active {
                        self.palette.brand
                    } else {
                        self.palette.text_secondary
                    }))
                    .bg(rgba(if active {
                        self.palette.surface_card
                    } else {
                        color::TRANSPARENT
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.accounts.online_tab = if host { 0 } else { 1 };
                        cx.notify();
                    }))
                    .child(label)
            };
            let settings_link = div()
                .id("online-open-settings")
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .cursor_pointer()
                .text_size(px(font::XS))
                .text_color(rgba(self.palette.brand))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.active = Nav::Settings;
                    this.settings_tab = crate::ui::pages::settings::SettingsTab::Online;
                    this.accounts.online_expanded = false;
                    cx.notify();
                }))
                .child(t!("tools.online.openOnlineSettings").to_string());
            let host_section = div()
                .flex()
                .flex_col()
                .py(px(spacing::N12))
                .border_t_1()
                .border_color(rgba(self.palette.border_default))
                .child(
                    div()
                        .text_size(px(font::MD))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(self.palette.text_primary))
                        .mb(px(spacing::N4))
                        .child(t!("tools.online.hostSection").to_string()),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .mb(px(spacing::N8))
                        .child(t!("tools.online.hostDesc1").to_string()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(spacing::N8))
                        .mb(px(spacing::N8))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(font::XS))
                                .text_color(rgba(self.palette.text_tertiary))
                                .child(t!("tools.online.hostDesc2").to_string()),
                        )
                        .child(settings_link),
                )
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .pt(px(spacing::N8))
                        .child(primary(
                            "online-start-host",
                            IconName::Link,
                            t!("tools.online.startHost").to_string(),
                            cx,
                        )),
                );
            let join_section =
                div()
                    .flex()
                    .flex_col()
                    .py(px(spacing::N12))
                    .border_t_1()
                    .border_color(rgba(self.palette.border_default))
                    .child(
                        div()
                            .text_size(px(font::MD))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(self.palette.text_primary))
                            .mb(px(spacing::N4))
                            .child(t!("tools.online.joinSection").to_string()),
                    )
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_tertiary))
                            .mb(px(spacing::N8))
                            .child(t!("tools.online.joinDesc").to_string()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N10))
                            .py(px(spacing::N5))
                            .child(
                                div()
                                    .w(px(size::ROOM_LABEL_W))
                                    .text_size(px(font::BASE))
                                    .text_color(rgba(self.palette.text_secondary))
                                    .child(t!("tools.online.roomCode").to_string()),
                            )
                            .child(div().flex_1().child(controls::text_field(
                                self,
                                &self.accounts.online_room_input,
                            ))),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .pt(px(spacing::N8))
                            .child(secondary(
                                "online-join",
                                IconName::Link,
                                t!("tools.online.join").to_string(),
                                cx,
                            )),
                    );
            deferred(
                div()
                    .id("online-pop")
                    .absolute()
                    .bottom_full()
                    .left(px(spacing::N8))
                    .right(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .max_h(px(size::ONLINE_POP_MAX_H))
                    .overflow_y_scroll()
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .px(px(spacing::N14))
                    .py(px(spacing::N12))
                    .bg(rgba(self.palette.surface_card))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .rounded(px(radius::LG))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .with_animation(
                        SharedString::from(if closing {
                            "online-pop-out"
                        } else {
                            "online-pop"
                        }),
                        Animation::new(motion::NORMAL).with_easing(motion::ease),
                        move |el, delta| {
                            if closing {
                                el.opacity(1.0 - delta).mt(px(4.0 * delta))
                            } else {
                                el.opacity(delta).mt(px(4.0 * (1.0 - delta)))
                            }
                        },
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .pb(px(spacing::N8))
                            .border_b_1()
                            .border_color(rgba(self.palette.border_default))
                            .text_size(px(font::SM))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(self.palette.text_primary))
                            .child(t!("tools.online.title").to_string())
                            .child(
                                self.hoverable(
                                    "online-close",
                                    HoverConfig::new()
                                        .bg(color::TRANSPARENT, self.palette.surface_hover)
                                        .fg(self.palette.text_tertiary, self.palette.text_primary)
                                        .radius(radius::SM),
                                    cx,
                                )
                                .size(px(size::ICON_BOX_LG))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(radius::SM))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.start_online_close(cx);
                                }))
                                .child(Icon::new(IconName::X).size(px(size::ICON_SM))),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(spacing::N8))
                            .py(px(spacing::N8))
                            .child(
                                div()
                                    .size(px(size::STATUS_DOT))
                                    .rounded_full()
                                    .bg(rgba(self.palette.text_tertiary)),
                            )
                            .child(
                                div()
                                    .text_size(px(font::SM))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgba(self.palette.text_secondary))
                                    .child(t!("tools.online.statusIdle").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_tertiary))
                            .text_align(TextAlign::Right)
                            .mb(px(spacing::N6))
                            .child(t!("tools.online.protocol").to_string()),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(spacing::N4))
                            .p(px(spacing::N4))
                            .mb(px(spacing::N2))
                            .rounded(px(radius::MD))
                            .bg(rgba(self.palette.surface_hover))
                            .child(tab(true, t!("tools.online.hostSection").to_string(), cx))
                            .child(tab(false, t!("tools.online.joinSection").to_string(), cx)),
                    )
                    .child(if host_tab {
                        host_section.into_any_element()
                    } else {
                        join_section.into_any_element()
                    }),
            )
            .into_any_element()
        } else {
            div().into_any_element()
        };
        div()
            .relative()
            .flex_shrink_0()
            .border_t_1()
            .border_color(rgba(self.palette.border_default))
            .child(trigger)
            .child(popover)
            .into_any_element()
    }

    fn detail_icon_button(
        &self,
        id: &'static str,
        icon: IconName,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        self.hoverable(
            id,
            HoverConfig::new()
                .bg(color::TRANSPARENT, self.palette.brand_bg)
                .radius(radius::SM),
            cx,
        )
        .size(px(size::ICON_BOX_MD))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_color(rgba(self.palette.text_tertiary))
        .child(Icon::new(icon).size(px(size::ICON_SM)))
    }

    fn detail_foot_button(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        self.hoverable(
            id,
            HoverConfig::new()
                .border(self.palette.border_default, self.palette.brand)
                .fg(self.palette.text_secondary, self.palette.brand)
                .radius(radius::MD),
            cx,
        )
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(spacing::N4))
        .py(px(spacing::N8))
        .cursor_pointer()
        .text_size(px(font::SM))
        .child(Icon::new(icon).size(px(size::ICON_SM)))
        .child(label)
    }

    pub(crate) fn launch_area(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.and_then(|index| self.versions.get(index));
        let running = self.launch.running;
        let (label, subtitle) = match selected {
            Some(version) if running => (
                t!("launch.action.launching").to_string(),
                version.id.clone(),
            ),
            Some(version) => (t!("launch.action.launch").to_string(), version.id.clone()),
            None => (
                t!("launch.action.downloadGame").to_string(),
                t!("launch.status.noVersion").to_string(),
            ),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .w_full()
            .child(
                div()
                    .id("launch-game")
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(spacing::N2))
                    .p(px(spacing::N16))
                    .rounded(px(radius::LG))
                    .bg(linear_gradient(
                        135.0,
                        LinearColorStop {
                            color: rgba(self.palette.brand).into(),
                            percentage: 0.0,
                        },
                        LinearColorStop {
                            color: rgba(self.palette.brand_light).into(),
                            percentage: 1.0,
                        },
                    ))
                    .text_color(rgba(self.palette.text_inverse))
                    .shadow_lg()
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.96))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.start_game(cx);
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(spacing::N2))
                            .child(
                                div()
                                    .text_size(px(font::XL))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(label),
                            )
                            .child(div().text_size(px(font::SM)).opacity(0.8).child(subtitle)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(spacing::N8))
                    .w_full()
                    .child(self.launch_shortcut(
                        "manage-instances",
                        IconName::LayoutGrid,
                        t!("launch.action.selectVersion").to_string(),
                        Nav::InstanceManage,
                        cx,
                    ))
                    .child(self.launch_shortcut(
                        "open-tools",
                        IconName::Wrench,
                        t!("tools.tabs.title").to_string(),
                        Nav::Tools,
                        cx,
                    )),
            )
    }

    fn launch_shortcut(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        target: Nav,
        cx: &Context<Self>,
    ) -> AnyElement {
        self.hoverable(
            id,
            HoverConfig::new()
                .bg(self.palette.surface_card, self.palette.surface_card)
                .border(self.palette.border_default, self.palette.brand)
                .fg(self.palette.text_secondary, self.palette.brand)
                .radius(radius::MD),
            cx,
        )
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(spacing::N6))
        .py(px(spacing::N8))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(rgba(self.palette.border_strong))
        .bg(rgba(self.palette.surface_card))
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.active = target;
            cx.notify();
        }))
        .child(Icon::new(icon).size(px(size::ICON_SM)))
        .child(label)
        .into_any_element()
    }
}

fn simple_button(
    shell: &Shell,
    id: SharedString,
    icon: IconName,
    label: String,
    primary: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let palette = shell.palette;
    let log_text = label.clone();
    shell
        .hoverable(
            id,
            HoverConfig::new()
                .bg(
                    if primary {
                        palette.brand
                    } else {
                        color::TRANSPARENT
                    },
                    if primary {
                        palette.brand_dark
                    } else {
                        palette.brand_bg
                    },
                )
                .border(
                    if primary {
                        palette.brand
                    } else {
                        palette.border_default
                    },
                    palette.brand,
                )
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(spacing::N6))
        .h(px(size::BUTTON_H))
        .px(px(spacing::N14))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(if primary {
            rgba(palette.brand)
        } else {
            rgba(palette.border_default)
        })
        .bg(if primary {
            rgba(palette.brand)
        } else {
            rgba(color::TRANSPARENT)
        })
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if primary {
            rgba(palette.text_inverse)
        } else {
            rgba(palette.text_secondary)
        })
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.push_sys_log(t!("logs.migrating", label = log_text.clone()).to_string());
            cx.notify();
        }))
        .child(Icon::new(icon).size(px(size::ICON_SM)))
        .child(label)
        .into_any_element()
}
