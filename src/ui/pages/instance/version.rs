use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::model::versions::{VersionEntry, version_icon};
use crate::app::{Nav, Shell};
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, icon_action,
};
use crate::ui::components::community_file_row::{CommunityFileRowSpec, community_file_row};
use crate::ui::components::controls;
use crate::ui::components::empty::{EmptyState, empty_state};
use crate::ui::components::feedback::loading_line;
use crate::ui::components::list_row::{ResourceRow, resource_row};
use crate::ui::components::nav::{NavColumn, NavItemSpec, nav_column, nav_item_spec};
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::format::{fmt_size, fmt_unix};
use crate::ui::motion::HoverConfig;
use crate::ui::pages::settings::SettingsTab;
use crate::ui::theme::{color, font, lerp_color, motion, radius, size, spacing};

mod settings_tabs;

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
    /// 可见 tab（顺序对齐旧版：存档 → 光影 → 资源包 → 数据包 → Mod）。
    pub(crate) fn available(version: &VersionEntry) -> Vec<LaunchTab> {
        let mut tabs = vec![
            LaunchTab::Saves,
            LaunchTab::Shaderpacks,
            LaunchTab::Resourcepacks,
        ];
        if version.supports_datapacks() {
            tabs.push(LaunchTab::Datapacks);
        }
        if version.is_mod_loader() {
            tabs.push(LaunchTab::Mods);
        }
        tabs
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

/// 自定义图标走文件；没有自定义图标时使用嵌入的 loader 图标，
/// 避免 release 从任意工作目录启动时默认实例图标失效。
pub(crate) fn version_icon_source(version_dir: &std::path::Path, loader: &str) -> ImageSource {
    version_icon(version_dir)
        .map(ImageSource::from)
        .unwrap_or_else(|| ImageSource::from(loader_icon_path(loader)))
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
                .child(empty_state(
                    self,
                    EmptyState::page(t!("settings.version.select.noVersions").to_string()),
                ))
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

    fn instance_settings_nav(&self, version: &VersionEntry, cx: &mut Context<Self>) -> AnyElement {
        let mut children: Vec<AnyElement> = Vec::new();
        for tab in DetailTab::all() {
            let active = self.detail_tab == tab;
            let tab_id = tab as u8;
            let id = SharedString::from(format!("settings-nav-{tab_id}"));
            let hovered = self
                .hover_states
                .get(&id)
                .map(|state| state.hovered)
                .unwrap_or(false);
            let refreshable = matches!(
                tab,
                DetailTab::Mods
                    | DetailTab::Saves
                    | DetailTab::Resourcepacks
                    | DetailTab::Shaderpacks
                    | DetailTab::Datapacks
            );
            let mut spec = NavItemSpec::new(id, tab.icon(), tab.label(), active);
            if refreshable {
                let refresh = icon_action(
                    self,
                    SharedString::from(format!("settings-refresh-{tab_id}")),
                    IconName::RefreshCw,
                    IconActionTone::Brand,
                    22.,
                    cx,
                )
                .opacity(if hovered { 1.0 } else { 0.0 })
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.activate_detail_tab(tab, true, window, cx);
                }));
                spec = spec.trailing(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_end()
                        .child(refresh)
                        .into_any_element(),
                );
            }
            children.push(
                nav_item_spec(self, spec, cx)
                    .h(px(36.))
                    .text_size(px(font::BASE))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate_detail_tab(tab, false, window, cx);
                    }))
                    .into_any_element(),
            );
        }
        let _ = version;
        nav_column(
            self,
            NavColumn {
                width: 240.,
                min_width: None,
                padding_x: spacing::N12,
                padding_y: spacing::N12,
                scroll: true,
                children,
            },
        )
    }

    fn instance_settings_body(&self, version: &VersionEntry, cx: &mut Context<Self>) -> AnyElement {
        let content = match self.detail_tab {
            DetailTab::Mods => self.settings_mods_page(version, cx),
            DetailTab::Saves => self.settings_saves_page(version, cx),
            DetailTab::Resourcepacks | DetailTab::Shaderpacks | DetailTab::Datapacks => {
                self.settings_resource_page(version, cx)
            }
            DetailTab::Misc => self.settings_misc_page(version, cx),
            DetailTab::Server => self.settings_server_page(version, cx),
            DetailTab::Logs => self.settings_logs_page(version, cx),
            DetailTab::Export => self.settings_export_page(version, cx),
            DetailTab::LaunchOptions => self.settings_launch_options_page(version, cx),
            DetailTab::AutoTasks => self.settings_auto_tasks_page(version, cx),
            DetailTab::Upgrade => self.settings_upgrade_page(version, cx),
        };
        self.switch_in(
            SharedString::from(format!("instance-settings-{}", self.detail_tab as u8)),
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .bg(rgba(self.palette.surface_page))
                .rounded_br(px(radius::LG))
                .child(content),
        )
        .into_any_element()
    }

    /// 启动页刷新资源列表：同时加载当前 tab 的 Modrinth 元数据。
    pub(crate) fn refresh_launch_items_with_details(&mut self, cx: &mut Context<Self>) {
        self.refresh_launch_items();
        self.load_launch_tab_details(cx);
    }

    pub(crate) fn load_launch_tab_details(&mut self, cx: &mut Context<Self>) {
        if self.launch_tab == LaunchTab::Saves {
            return;
        }
        let kind = self.launch_tab.dir_name();
        if kind.is_empty() {
            return;
        }
        if let Some(version_id) = self.current_version_id() {
            self.load_instance_file_details(&version_id, kind, false, cx);
        }
    }

    pub(crate) fn open_instance_settings(&mut self, version_id: &str, cx: &mut Context<Self>) {
        if let Some(index) = self
            .versions
            .iter()
            .position(|entry| entry.id == version_id)
        {
            self.selected = Some(index);
        }
        self.detail_tab = DetailTab::Mods;
        self.refresh_detail_items();
        self.load_instance_file_details(version_id, "mods", false, cx);
        self.instance_detail = true;
        self.active = Nav::InstanceManage;
        self.hover_states.clear();
        cx.notify();
    }

    pub(crate) fn version_detail_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(version) = self
            .selected
            .and_then(|index| self.versions.get(index))
            .cloned()
        else {
            return div()
                .flex()
                .flex_1()
                .h_full()
                .items_center()
                .justify_center()
                .child(empty_state(
                    self,
                    EmptyState::page(t!("launch.noSelection").to_string())
                        .icon(IconName::FileText)
                        .icon_size(size::ICON_2XL),
                ))
                .into_any_element();
        };

        let tab = self.launch_tab;
        let elevated = lerp_color(self.palette.surface_card, self.palette.text_primary, 0.03);
        let version_dir = self.game_dir.join("versions").join(&version.id);
        let icon_source = version_icon_source(&version_dir, &version.loader);
        let subtitle = super::version_subtitle(&version);
        let available = LaunchTab::available(&version);
        let cx_ref = &*cx;

        let setup_id = version.id.clone();
        let icon_id = version.id.clone();
        let rename_id = version.id.clone();
        let actions = div()
            .flex()
            .items_center()
            .gap(px(spacing::N2))
            .child(
                self.detail_icon_button("detail-setup", IconName::Settings2, cx_ref)
                    .tip(t!("launch.action.setup"))
                    .on_click(cx_ref.listener(move |this, _, _, cx| {
                        this.open_instance_settings(&setup_id, cx);
                    })),
            )
            .child(
                self.detail_icon_button("detail-icon", IconName::ImagePlus, cx_ref)
                    .tip(t!("launch.action.addIcon"))
                    .on_click(cx_ref.listener(move |this, _, window, cx| {
                        let version_dir = this.game_dir.join("versions").join(&icon_id);
                        let rx = cx.prompt_for_paths(PathPromptOptions {
                            files: true,
                            directories: false,
                            multiple: false,
                            prompt: None,
                        });
                        cx.spawn_in(window, async move |this, cx| {
                            let result = rx.await;
                            this.update_in(cx, |this, _window, cx| {
                                let Ok(Ok(Some(paths))) = result else {
                                    return;
                                };
                                let Some(path) = paths.into_iter().next() else {
                                    return;
                                };
                                match std::fs::read(&path) {
                                    Ok(bytes)
                                        if bytes.len() <= 1024 * 1024
                                            && elytra_domain::util::is_supported_image(&bytes) =>
                                    {
                                        let target = version_dir.join(
                                            elytra_domain::game::version::icon::CUSTOM_ICON_NAME,
                                        );
                                        match std::fs::write(target, bytes) {
                                            Ok(()) => {
                                                this.push_sys_log(
                                                    t!("launch.version.iconUpdated").to_string(),
                                                );
                                                this.show_toast(
                                                    t!("launch.version.iconUpdated").to_string(),
                                                    cx,
                                                );
                                            }
                                            Err(error) => {
                                                let message = t!(
                                                    "errors.version.iconWrite",
                                                    error = error.to_string()
                                                )
                                                .to_string();
                                                this.push_sys_log(message.clone());
                                                this.show_toast(message, cx);
                                            }
                                        }
                                    }
                                    Ok(_) => {
                                        let message = t!("errors.version.iconFormat").to_string();
                                        this.push_sys_log(message.clone());
                                        this.show_toast(message, cx);
                                    }
                                    Err(error) => {
                                        let message = t!(
                                            "errors.version.iconRead",
                                            error = error.to_string()
                                        )
                                        .to_string();
                                        this.push_sys_log(message.clone());
                                        this.show_toast(message, cx);
                                    }
                                }
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                    })),
            )
            .child(
                self.detail_icon_button("detail-rename", IconName::Pencil, cx_ref)
                    .tip(t!("launch.action.rename"))
                    .on_click(cx_ref.listener(move |this, _, window, cx| {
                        this.version_rename_target = Some(rename_id.clone());
                        this.version_rename_error = None;
                        this.close_all_transient_popups(cx);
                        this.version_rename_open = true;
                        this.version_rename_state.update(cx, |state, cx| {
                            state.set_value(rename_id.clone(), window, cx);
                        });
                        cx.notify();
                    })),
            )
            .into_any_element();

        let header = div()
            .flex_none()
            .border_b_1()
            .border_color(rgba(self.palette.border_default))
            .child(resource_row(
                self,
                ResourceRow::new(
                    SharedString::from(format!("detail-head-{}", version.id)),
                    img(icon_source)
                        .size(px(size::ICON_LG))
                        .rounded(px(radius::XXS))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element(),
                    version.id.clone(),
                )
                .subtitle(subtitle)
                .tail_width(96.)
                .trailing(div().into_any_element())
                .actions(actions),
                {
                    let row_version_id = version.id.clone();
                    Some(Box::new(cx_ref.listener(move |this, _, _, cx| {
                        this.open_instance_settings(&row_version_id, cx);
                    })))
                },
                cx_ref,
            ));

        let open_dir = version_dir.clone();
        let open_kind = tab.dir_name().to_string();
        let rail = div()
            .w(px(size::DETAIL_RAIL_W))
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .py(px(spacing::N8))
            .gap(px(spacing::N6))
            .border_r_1()
            .border_color(rgba(self.palette.border_default))
            .bg(rgba(elevated))
            .children(available.iter().copied().map(|item| {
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
                                lerp_color(base, hover, if hovered { delta } else { 1.0 - delta })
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
                            SharedString::from(format!("tab-active-{}-{active}", item as u8)),
                            Animation::new(motion::NORMAL).with_easing(motion::ease),
                            move |el, delta| el.opacity(if active { delta } else { 0.0 }),
                        ),
                )
                .on_click(cx_ref.listener(move |this, _, _, cx| {
                    this.launch_tab = item;
                    this.refresh_launch_items_with_details(cx);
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
                .on_click(cx_ref.listener(move |_this, _, _, cx| {
                    let target = if open_kind.is_empty() {
                        open_dir.clone()
                    } else {
                        open_dir.join(&open_kind)
                    };
                    let _ = std::fs::create_dir_all(&target);
                    cx.open_with_system(&target);
                    cx.notify();
                }))
                .child(Icon::new(IconName::FolderOpen).size(px(size::ICON_SM))),
            );

        let content = if tab == LaunchTab::Saves {
            let worlds: Vec<AnyElement> = self
                .world_entries
                .iter()
                .map(|world| {
                    let leading: AnyElement = match &world.icon {
                        Some(icon) => img(icon.clone())
                            .size(px(36.))
                            .rounded(px(radius::MD))
                            .object_fit(ObjectFit::Cover)
                            .into_any_element(),
                        None => div()
                            .size(px(36.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius::MD))
                            .bg(rgba(self.palette.brand_bg))
                            .child(
                                Icon::new(IconName::Map)
                                    .size(px(size::ICON_MD))
                                    .text_color(rgba(self.palette.brand)),
                            )
                            .into_any_element(),
                    };
                    let row_id = SharedString::from(format!("detail-world-{}", world.name));
                    let preview_root = self
                        .game_dir
                        .join("versions")
                        .join(&version.id)
                        .join("saves")
                        .join(&world.name);
                    let preview = icon_action(
                        self,
                        SharedString::from(format!("detail-world-preview-{}", world.name)),
                        IconName::MapPin,
                        IconActionTone::Brand,
                        size::ICON_BOX_MD,
                        cx_ref,
                    )
                    .tip(t!("worldPreview.open"))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx_ref.listener(move |this, _, _, cx| {
                        this.worldmap_open_root(preview_root.clone(), cx);
                    }));
                    resource_row(
                        self,
                        ResourceRow::new(row_id, leading, world.name.clone())
                            .subtitle(
                                t!(
                                    "launch.version.lastPlayed",
                                    date = fmt_unix(world.last_modified)
                                )
                                .to_string(),
                            )
                            .actions(
                                div()
                                    .flex()
                                    .items_center()
                                    .child(preview)
                                    .into_any_element(),
                            )
                            .tail_width(40.),
                        None,
                        cx_ref,
                    )
                })
                .collect();
            if worlds.is_empty() {
                empty_state(
                    self,
                    EmptyState::page(t!("launch.version.emptyWorlds").to_string())
                        .icon(LaunchTab::Saves.icon())
                        .icon_size(size::ICON_2XL)
                        .grow(),
                )
            } else {
                div()
                    .id("detail-world-list")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .p(px(spacing::N6))
                    .gap(px(spacing::N2))
                    .overflow_y_scrollbar()
                    .children(worlds)
                    .into_any_element()
            }
        } else {
            let kind = tab.dir_name().to_string();
            let details_key = format!("{}/{}", version.id, kind);
            let details_fresh =
                self.instance_file_details_for.as_deref() == Some(details_key.as_str());
            let translated = self.settings.download.translate_mode == "zh";
            let items: Vec<AnyElement> = self
                .detail_items
                .iter()
                .map(|item| {
                    let name = item.name.clone();
                    let detail = details_fresh
                        .then(|| self.instance_file_details.get(&name))
                        .flatten();
                    let title = detail
                        .and_then(|detail| {
                            if translated {
                                detail.title_zh.clone().or_else(|| detail.title.clone())
                            } else {
                                detail.title.clone()
                            }
                        })
                        .unwrap_or_else(|| name.clone());
                    let description = detail.and_then(|detail| {
                        if translated {
                            detail
                                .description_zh
                                .clone()
                                .or_else(|| detail.description.clone())
                        } else {
                            detail.description.clone()
                        }
                    });
                    let mut meta = vec![fmt_size(item.size)];
                    if !item.enabled {
                        meta.push(t!("settings.version.setup.mods.disabledBadge").to_string());
                    }
                    let pending =
                        details_fresh && self.instance_file_identify_pending.contains(&name);
                    let failed =
                        details_fresh && self.instance_file_identify_failed.contains(&name);
                    community_file_row(
                        self,
                        CommunityFileRowSpec {
                            id: SharedString::from(format!("launch-{kind}-{name}")),
                            title,
                            local_name: name,
                            description,
                            meta: meta.join(" · "),
                            icon_url: detail.and_then(|detail| detail.icon_url.clone()),
                            fallback_icon: if item.is_dir {
                                IconName::Folder
                            } else {
                                tab.icon()
                            },
                            selected: false,
                            disabled: !item.enabled,
                            pending,
                            failed,
                        },
                        |_, _, _| {},
                        cx_ref,
                    )
                })
                .collect();
            if self.detail_items.is_empty() {
                if details_fresh && self.instance_file_details_loading {
                    loading_line(
                        self,
                        t!(if tab == LaunchTab::Mods {
                            "launch.version.loadingMods"
                        } else {
                            "launch.version.loading"
                        })
                        .to_string(),
                    )
                } else {
                    let empty_text = if tab == LaunchTab::Mods && version.is_mod_loader() {
                        t!("launch.version.emptyModsLoader").to_string()
                    } else {
                        tab.empty()
                    };
                    empty_state(
                        self,
                        EmptyState::page(empty_text)
                            .icon(tab.icon())
                            .icon_size(size::ICON_2XL)
                            .grow(),
                    )
                }
            } else {
                let mut children: Vec<AnyElement> = Vec::new();
                if details_fresh && self.instance_file_details_network_error {
                    children.push(
                        div()
                            .px(px(spacing::N8))
                            .pb(px(spacing::N6))
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.danger))
                            .child(
                                t!(if tab == LaunchTab::Mods {
                                    "launch.version.modInfoPartial"
                                } else {
                                    "launch.version.resourceInfoPartial"
                                })
                                .to_string(),
                            )
                            .into_any_element(),
                    );
                }
                children.extend(items);
                div()
                    .id("detail-resource-list")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .p(px(spacing::N6))
                    .gap(px(spacing::N2))
                    .overflow_y_scrollbar()
                    .children(children)
                    .into_any_element()
            }
        };

        let folder_dir = version_dir.clone();
        let repair_id = version.id.clone();
        let repair_title = t!(
            "launch.version.repairTaskName",
            version = version.id.clone()
        )
        .to_string();
        let repairing = self.install.tasks.iter().any(|task| {
            task.title == repair_title && !task.done.load(std::sync::atomic::Ordering::Relaxed)
        });
        let footer = div()
            .flex()
            .flex_none()
            .gap(px(spacing::N8))
            .p(px(spacing::N12))
            .border_t_1()
            .border_color(rgba(self.palette.border_default))
            .bg(rgba(elevated))
            .child(
                action_button(
                    self,
                    "detail-folder",
                    Some(IconName::FolderOpen),
                    t!("launch.action.gameFolder").to_string(),
                    ButtonTone::Secondary,
                    ButtonSize::Md,
                    false,
                    cx_ref,
                )
                .flex_1()
                .rounded(px(radius::MD))
                .on_click(cx_ref.listener(move |_this, _, _, cx| {
                    let _ = std::fs::create_dir_all(&folder_dir);
                    cx.open_with_system(&folder_dir);
                    cx.notify();
                })),
            )
            .child(
                action_button(
                    self,
                    "detail-repair",
                    Some(if repairing {
                        IconName::RefreshCw
                    } else {
                        IconName::CloudDownload
                    }),
                    if repairing {
                        t!("launch.action.checking").to_string()
                    } else {
                        t!("launch.action.repair").to_string()
                    },
                    ButtonTone::Secondary,
                    ButtonSize::Md,
                    repairing || self.launch.is_running(),
                    cx_ref,
                )
                .flex_1()
                .rounded(px(radius::MD))
                .on_click(cx_ref.listener(move |this, _, _, cx| {
                    this.repair_version(&repair_id, cx);
                    cx.notify();
                })),
            );

        div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(radius::XL))
            .shadow_md()
            .overflow_hidden()
            .child(header)
            .child(
                div().flex().flex_1().min_h_0().child(rail).child(
                    self.switch_in(
                        SharedString::from(format!("detail-{}", tab as u8)),
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .min_h_0()
                            .child(content),
                    ),
                ),
            )
            .child(self.online_panel(cx))
            .child(footer)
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
                    this.settings_tab = SettingsTab::Online;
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
                                icon_action(
                                    self,
                                    "online-close",
                                    IconName::X,
                                    IconActionTone::Neutral,
                                    size::ICON_BOX_LG,
                                    cx,
                                )
                                .tip(t!("common.tooltip.close"))
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.start_online_close(cx);
                                    },
                                )),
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
                    .child(self.switch_in_horizontal(
                        SharedString::from(format!("online-tab-{host_tab}")),
                        div().w_full().child(if host_tab {
                            host_section.into_any_element()
                        } else {
                            join_section.into_any_element()
                        }),
                        host_tab,
                    )),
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
        icon_action(self, id, icon, IconActionTone::Brand, size::ICON_BOX_MD, cx)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }

    pub(crate) fn launch_area(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.and_then(|index| self.versions.get(index));
        let running = self.launch.is_running();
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
                    .opacity(if running { 0.6 } else { 1.0 })
                    .focusable()
                    .tab_stop(!running)
                    .hover(|style| style.opacity(0.96))
                    .activate(cx, move |this, _, cx| {
                        if !running {
                            this.start_game(cx);
                        }
                    })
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
    let log_text = label.clone();
    action_button(
        shell,
        id,
        Some(icon),
        label,
        if primary {
            ButtonTone::Primary
        } else {
            ButtonTone::Secondary
        },
        ButtonSize::Md,
        false,
        cx,
    )
    .on_click(cx.listener(move |this, _, _, cx| {
        this.push_sys_log(t!("logs.migrating", label = log_text.clone()).to_string());
        cx.notify();
    }))
    .into_any_element()
}
