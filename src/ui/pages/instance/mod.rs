use std::path::Path;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::model::versions::{VersionEntry, loader_title};
use crate::app::settings::{DEFAULT_DIR_SENTINEL, GameDir};
use crate::app::{Nav, PopupId, Shell};
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, icon_action,
};
use crate::ui::components::controls;
use crate::ui::components::empty::{EmptyState, empty_state};
use crate::ui::components::expander::{ExpandableCard, expandable_card};
use crate::ui::components::game_dir_row::{GameDirRowSpec, game_dir_row};
use crate::ui::components::list_row::{ResourceRow, resource_row};
use crate::ui::components::nav::{NavColumn, nav_column};
use crate::ui::components::popover::{AnchoredPanel, PANEL_PRIORITY, PanelAlign, anchored_panel};
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::format::format_error_text;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

mod version;

pub(crate) use version::{DetailTab, LaunchTab, loader_icon_path, version_icon_source};

impl Shell {
    fn instance_detail_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        self.instance_settings_shell(cx)
    }

    pub(crate) fn instance_page(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.instance_detail {
            return self.instance_detail_panel(cx);
        }
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(self.instance_sidebar(cx))
            .child(self.instance_version_list(cx))
            .into_any_element()
    }

    fn instance_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut children: Vec<AnyElement> = vec![group_label(
            t!("settings.version.select.gameList").to_string(),
            self.palette.text_tertiary,
        )];
        if self.settings.game_dirs.is_empty() {
            children.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .px(px(spacing::N10))
                    .py(px(spacing::N8))
                    .text_size(px(font::SM))
                    .line_height(relative(font::LH_LOOSE))
                    .text_color(rgba(self.palette.text_secondary))
                    .child(t!("settings.version.select.emptyTitle").to_string())
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("settings.version.select.emptyHint").to_string()),
                    )
                    .into_any_element(),
            );
        }
        let active_path = self.game_dir.display().to_string();
        let dirs: Vec<GameDir> = self.settings.game_dirs.clone();
        let active_index = dirs
            .iter()
            .position(|dir| dir.path == active_path)
            .or_else(|| {
                self.settings
                    .active_dir
                    .as_ref()
                    .and_then(|active| dirs.iter().position(|dir| &dir.path == active))
            });
        for (index, dir) in dirs.into_iter().enumerate() {
            let path = dir.path.clone();
            let name = dir_display_name(&dir);
            let active = active_index == Some(index);
            let menu_open =
                self.dir_menu_open && self.dir_menu_target.as_deref() == Some(path.as_str());
            let menu = ((self.dir_menu_open || self.dir_menu_closing)
                && self.dir_menu_target.as_deref() == Some(path.as_str()))
            .then(|| self.dir_menu_entry(cx, &path, &name));
            let menu_anchor = SharedString::from(format!("dir-menu-{path}"));
            let row_id = SharedString::from(format!("instance-dir-{index}"));
            let select_path = path.clone();
            let menu_path_click = path.clone();
            let menu_path_context = path.clone();
            let row = game_dir_row(
                self,
                GameDirRowSpec {
                    id: row_id,
                    name,
                    path: path.clone(),
                    active,
                    menu_open,
                    menu_anchor: Some(menu_anchor),
                    menu,
                },
                cx.listener(move |this, _, _, cx| {
                    this.dir_error = None;
                    if !active {
                        this.set_game_dir(std::path::PathBuf::from(select_path.clone()));
                        this.instance_detail = false;
                    }
                    this.close_dir_menu(cx);
                    cx.notify();
                }),
                cx.listener(move |this, _, _, cx| {
                    this.toggle_dir_menu(&menu_path_click, cx);
                }),
                cx.listener(move |this, _, _, cx| {
                    this.toggle_dir_menu(&menu_path_context, cx);
                }),
                cx,
            );
            children.push(row);
        }
        children.push(group_label(
            t!("settings.version.select.addOrImport").to_string(),
            self.palette.text_tertiary,
        ));
        children.push(
            self.hoverable(
                "dir-add",
                HoverConfig::new()
                    .bg(color::TRANSPARENT, self.palette.surface_hover)
                    .fg(self.palette.text_secondary, self.palette.brand)
                    .radius(radius::SM),
                cx,
            )
            .flex()
            .items_center()
            .gap(px(spacing::N10))
            .px(px(spacing::N10))
            .py(px(spacing::N9))
            .rounded(px(radius::SM))
            .cursor_pointer()
            .text_size(px(font::BASE))
            .text_color(rgba(self.palette.text_secondary))
            .on_click(cx.listener(|_this, _, window, cx| {
                let rx = cx.prompt_for_paths(PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: false,
                    prompt: None,
                });
                cx.spawn_in(window, async move |this, cx| {
                    let result = rx.await;
                    this.update_in(cx, |this, window, cx| {
                        match result {
                            Ok(Ok(Some(paths))) => {
                                let Some(path) = paths.first() else {
                                    return;
                                };
                                let path = path.clone();
                                let name = path
                                    .file_name()
                                    .map(|name| name.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| path.display().to_string());
                                this.add_path = path.display().to_string();
                                this.add_error = None;
                                this.dir_error = None;
                                this.add_state
                                    .update(cx, |state, cx| state.set_value(name, window, cx));
                                this.add_open = true;
                            }
                            Ok(Ok(None)) => {}
                            Ok(Err(error)) => this.dir_error = Some(error.to_string()),
                            Err(error) => this.dir_error = Some(error.to_string()),
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }))
            .child(Icon::new(IconName::FolderPlus).size(px(size::ICON_SM)))
            .child(t!("settings.version.select.addExistingDir").to_string())
            .into_any_element(),
        );
        if let Some(error) = self.dir_error.clone() {
            children.push(
                div()
                    .px(px(spacing::N8))
                    .py(px(spacing::N6))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.danger))
                    .child(format_error_text(&error))
                    .into_any_element(),
            );
        }
        nav_column(
            self,
            NavColumn {
                width: 240.,
                min_width: Some(220.),
                padding_x: spacing::N12,
                padding_y: spacing::N16,
                scroll: true,
                children,
            },
        )
    }

    fn instance_version_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let query = self.instance_search.read(cx).value().trim().to_lowercase();
        let filtered: Vec<(usize, VersionEntry)> = self
            .versions
            .iter()
            .enumerate()
            .filter(|(_, version)| query.is_empty() || version.id.to_lowercase().contains(&query))
            .map(|(index, version)| (index, version.clone()))
            .collect();
        let mut page = div()
            .id("instance-version-scroll")
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .flex_1()
            .min_w(px(0.))
            .min_h_0()
            .bg(rgba(self.palette.surface_page))
            .px(px(spacing::N24))
            .py(px(spacing::N20))
            .overflow_y_scrollbar();

        if self.versions.is_empty() {
            page = page.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(spacing::N8))
                    .flex_1()
                    .child(
                        Icon::new(IconName::FileText)
                            .size(px(size::ICON_2XL))
                            .text_color(rgba(self.palette.text_tertiary)),
                    )
                    .child(
                        div()
                            .text_size(px(font::MD))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("settings.version.select.noVersions").to_string()),
                    )
                    .child(
                        action_button(
                            self,
                            "instance-empty-download",
                            Some(IconName::Download),
                            t!("launch.action.downloadGame").to_string(),
                            ButtonTone::Primary,
                            ButtonSize::Md,
                            false,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.active = Nav::Download;
                            cx.notify();
                        })),
                    ),
            );
            return page.into_any_element();
        }

        page = page.child(
            div()
                .w_full()
                .child(controls::text_field(self, &self.instance_search)),
        );
        if filtered.is_empty() {
            page = page.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(empty_state(
                        self,
                        EmptyState::text(
                            t!(
                                "settings.version.select.noMatch",
                                query = self.instance_search.read(cx).value().trim()
                            )
                            .to_string(),
                        )
                        .grow(),
                    )),
            );
            return page.into_any_element();
        }

        let rows: Vec<AnyElement> = filtered
            .into_iter()
            .map(|(index, version)| self.instance_version_row(index, &version, cx))
            .collect();
        let count = rows.len();
        let expanded = self.instance_expanded;
        page.child(expandable_card(
            self,
            ExpandableCard {
                id: SharedString::from("instance-card-all"),
                title: t!("settings.version.select.allVersions").to_string(),
                title_size: font::MD,
                subtitle: None,
                count: Some(count.to_string()),
                leading: None,
                actions: None,
                expanded,
                closing: self.instance_closing,
                show_chevron: true,
                body: div().flex().flex_col().children(rows).into_any_element(),
                body_id: SharedString::from("instance-card-body"),
                max_body_height: None,
                body_scrollable: false,
            },
            |this, _, cx| {
                if this.instance_expanded {
                    this.close_instance_list(cx);
                } else if this.open_popup(PopupId::InstanceList, cx) {
                    this.instance_expanded = true;
                    this.instance_closing = false;
                    cx.notify();
                }
            },
            cx,
        ))
        .into_any_element()
    }

    fn instance_version_row(
        &self,
        index: usize,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let row_id = SharedString::from(format!("instance-row-{index}"));
        let version_dir = self.game_dir.join("versions").join(&version.id);
        let icon_source = version_icon_source(&version_dir, &version.loader);
        let subtitle = version_subtitle(version);
        let setup_index = index;
        let setup_version_id = version.id.clone();
        let delete_id = version.id.clone();
        let setup = icon_action(
            self,
            SharedString::from(format!("instance-row-settings-{index}")),
            IconName::Settings2,
            IconActionTone::Brand,
            size::ICON_BOX_MD,
            &*cx,
        )
        .tip(t!("launch.action.setup"))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _, _, cx| {
            this.selected = Some(setup_index);
            this.detail_tab = DetailTab::Mods;
            this.refresh_detail_items();
            this.load_instance_file_details(&setup_version_id, "mods", false, cx);
            this.instance_detail = true;
            this.hover_states.clear();
            cx.notify();
        }));
        let delete = icon_action(
            self,
            SharedString::from(format!("instance-row-delete-{index}")),
            IconName::Trash,
            IconActionTone::Danger,
            size::ICON_BOX_MD,
            &*cx,
        )
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _, _, cx| {
            this.version_delete_target = Some(delete_id.clone());
            cx.notify();
        }));
        let actions = div()
            .flex()
            .items_center()
            .gap(px(spacing::N4))
            .child(setup)
            .child(delete)
            .into_any_element();
        let select_index = index;
        resource_row(
            self,
            ResourceRow::new(
                row_id,
                img(icon_source)
                    .size(px(size::CREDIT_ICON_BOX))
                    .rounded(px(radius::XXS))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element(),
                version.id.clone(),
            )
            .subtitle(subtitle)
            .tail_width(60.)
            .trailing(div().into_any_element())
            .actions(actions),
            Some(Box::new(cx.listener(move |this, _, _, cx| {
                this.selected = Some(select_index);
                this.ensure_launch_tab_for_selection();
                this.refresh_launch_items();
                this.active = Nav::Launch;
                this.instance_detail = false;
                this.hover_states.clear();
                cx.notify();
            }))),
            cx,
        )
        .into_any_element()
    }

    fn delete_game_dir(&mut self, path: &str, cx: &mut Context<Self>) {
        self.settings.remove_dir(path);
        self.settings.save();
        if self.game_dir.display().to_string() == path {
            if let Some(next) = self.settings.game_dirs.first().cloned() {
                self.set_game_dir(std::path::PathBuf::from(next.path));
            } else {
                self.game_dir = std::path::PathBuf::new();
                self.game_dir_name.clear();
                self.versions.clear();
                self.selected = None;
                self.detail_items.clear();
                self.world_entries.clear();
            }
        }
        self.close_dir_menu(cx);
        self.dir_error = None;
        self.show_toast(
            t!("settings.version.select.deleted", name = path).to_string(),
            cx,
        );
        cx.notify();
    }

    fn toggle_dir_menu(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.dir_menu_open {
            if self.dir_menu_target.as_deref() == Some(path) {
                self.close_dir_menu(cx);
            } else {
                self.dir_menu_target = Some(path.to_string());
                self.dir_menu_closing = false;
                self.dir_error = None;
                cx.notify();
            }
            return;
        }
        if self.open_popup(PopupId::DirMenu, cx) {
            self.dir_menu_target = Some(path.to_string());
            self.dir_menu_closing = false;
            self.dir_menu_open = true;
            self.dir_error = None;
            cx.notify();
        }
    }

    fn dir_menu_entry(&self, cx: &mut Context<Self>, path: &str, name: &str) -> AnyElement {
        let menu_open = self.dir_menu_open;
        let item = |label: String, cx: &Context<Shell>| {
            let id = SharedString::from(format!("dir-menu-{path}-{label}"));
            self.hoverable(
                id,
                HoverConfig::new()
                    .bg(color::TRANSPARENT, self.palette.brand_bg)
                    .fg(self.palette.text_primary, self.palette.brand)
                    .radius(radius::SM),
                cx,
            )
            .px(px(spacing::N8))
            .py(px(spacing::N6))
            .rounded(px(radius::SM))
            .text_size(px(font::SM))
            .cursor_pointer()
            .child(label)
        };
        let rename_path = path.to_string();
        let rename_name = name.to_string();
        let open_path = path.to_string();
        let delete_path = path.to_string();
        let refresh_path = path.to_string();
        let import_path = path.to_string();
        let key = SharedString::from(format!("dir-menu-{path}"));
        if !crate::ui::components::popover::popup_anchor_visible(self, &key) {
            return div().into_any_element();
        }
        let anchor = self.popup_anchor.get(&key).copied().unwrap_or_default();
        let menu = div()
            .id(key)
            .w(px(170.))
            .max_h(px(240.))
            .overflow_y_scroll()
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .p(px(spacing::N4))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(radius::MD))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .with_animation(
                SharedString::from(if menu_open {
                    "dir-menu"
                } else {
                    "dir-menu-out"
                }),
                Animation::new(motion::FAST).with_easing(motion::ease),
                move |el, delta| {
                    if menu_open {
                        el.opacity(delta)
                    } else {
                        el.opacity(1.0 - delta)
                    }
                },
            )
            .child(
                item(t!("settings.version.select.rename").to_string(), cx).on_click(cx.listener(
                    move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.rename_target = Some(rename_path.clone());
                        this.close_all_transient_popups(cx);
                        this.rename_open = true;
                        this.rename_error = None;
                        this.close_dir_menu(cx);
                        this.rename_state.update(cx, |state, cx| {
                            state.set_value(rename_name.clone(), window, cx);
                        });
                        cx.notify();
                    },
                )),
            )
            .child(
                item(t!("settings.version.select.open").to_string(), cx).on_click(cx.listener(
                    move |this, _, _, cx| {
                        cx.stop_propagation();
                        cx.open_with_system(Path::new(&open_path));
                        this.close_dir_menu(cx);
                        cx.notify();
                    },
                )),
            )
            .child(
                item(t!("settings.version.select.delete").to_string(), cx).on_click(cx.listener(
                    move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.delete_game_dir(&delete_path, cx);
                    },
                )),
            )
            .child(
                item(t!("settings.version.select.refresh").to_string(), cx).on_click(cx.listener(
                    move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.set_game_dir(std::path::PathBuf::from(refresh_path.clone()));
                        this.close_dir_menu(cx);
                        this.dir_error = None;
                        cx.notify();
                    },
                )),
            )
            .child(
                item(t!("settings.version.select.importModpack").to_string(), cx).on_click(
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if this.game_dir.display().to_string() != import_path {
                            this.set_game_dir(std::path::PathBuf::from(import_path.clone()));
                        }
                        this.push_sys_log(t!("logs.modpackPending").to_string());
                        this.last_action = t!("settings.version.select.importModpack").to_string();
                        this.close_dir_menu(cx);
                        cx.notify();
                    }),
                ),
            );
        anchored_panel(AnchoredPanel {
            anchor,
            align: PanelAlign::End,
            body: menu.into_any_element(),
            priority: PANEL_PRIORITY,
        })
    }
}

fn dir_display_name(dir: &GameDir) -> String {
    // 旧版持久化哨兵值；展示层按语言映射。
    if dir.name == DEFAULT_DIR_SENTINEL {
        t!("settings.version.select.defaultDirName").to_string()
    } else {
        dir.name.clone()
    }
}

pub(crate) fn version_subtitle(version: &VersionEntry) -> String {
    if version.loader == "vanilla" {
        t!("launch.version.vanilla").to_string()
    } else if version.loader == version.dir_loader && !version.loader_version.is_empty() {
        version.loader_version.clone()
    } else {
        loader_title(&version.loader).to_string()
    }
}

fn group_label(text: String, color: u32) -> AnyElement {
    div()
        .px(px(spacing::N8))
        .pt(px(spacing::N8))
        .pb(px(spacing::N6))
        .text_size(px(font::XS))
        .text_color(rgba(color))
        .child(text)
        .into_any_element()
}
