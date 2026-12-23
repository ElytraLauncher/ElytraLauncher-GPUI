use std::path::{Path, PathBuf};

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::surface::{hover_row, page_container};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::model::versions::{VersionEntry, loader_title};
use crate::app::settings::{DEFAULT_DIR_SENTINEL, GameDir};
use crate::app::{Nav, PopupId, Shell};
use crate::ui::components::controls;
use crate::ui::components::game_dir_row::{GameDirRowSpec, game_dir_row};
use crate::ui::components::list_row::{ResourceRow, resource_row};
use crate::ui::components::nav::{NavColumn, nav_column};
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::ds::expander::{ExpandableCard, expandable_card};
use crate::ui::ds::menu::MenuItem;
use crate::ui::ds::state::{EmptyState, empty_state};
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::format::format_error_text;
use crate::ui::theme::*;

mod online;
mod version;

pub(crate) use version::{DetailTab, LaunchTab, loader_icon_path, version_icon_source};

impl Shell {
    fn instance_detail_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        self.instance_settings_shell(cx)
    }

    pub(crate) fn instance_page(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.instance.detail {
            return self.instance_detail_panel(cx);
        }
        div()
            .flex()
            .flex_1()
            .w_full()
            .min_w(px(0.))
            .min_h_0()
            .child(self.instance_sidebar(cx))
            .child(self.instance_version_list(window, cx))
            .into_any_element()
    }

    fn instance_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut children: Vec<AnyElement> = vec![group_label(
            t!("settings.version.select.gameList").to_string(),
        )];
        if self.settings.game_dirs.is_empty() {
            children.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .px(px(spacing::N10))
                    .py(px(spacing::N8))
                    .child(
                        Text::new(t!("settings.version.select.emptyTitle").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .line_height(font::LH_LOOSE),
                    )
                    .child(
                        Text::new(t!("settings.version.select.emptyHint").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs),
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
            let menu_open = self.instance.dir_menu_open
                && self.instance.dir_menu_target.as_deref() == Some(path.as_str());
            let menu_items = self.dir_menu_items(cx, &path, &name);
            let shell = cx.entity();
            let menu_path = path.clone();
            let on_menu_open_change =
                std::rc::Rc::new(move |open: bool, _window: &mut Window, cx: &mut App| {
                    let menu_path = menu_path.clone();
                    shell.update(cx, |this, cx| {
                        if open {
                            this.close_other_transient_popups(cx);
                            this.instance.dir_menu_target = Some(menu_path.clone());
                            this.instance.dir_menu_open = true;
                        } else if this.instance.dir_menu_target.as_deref()
                            == Some(menu_path.as_str())
                        {
                            this.instance.dir_menu_open = false;
                            this.instance.dir_menu_target = None;
                        }
                        cx.notify();
                    });
                });
            let row_id = SharedString::from(format!("instance-dir-{index}"));
            let select_path = path.clone();
            let menu_path_context = path.clone();
            let row = game_dir_row(
                self,
                GameDirRowSpec {
                    id: row_id,
                    name,
                    path: path.clone(),
                    active,
                    menu_open,
                    menu_items,
                    on_menu_open_change: Some(on_menu_open_change),
                },
                cx.listener(move |this, _, _, cx| {
                    if this.instance.dir_menu_open
                        && this.instance.dir_menu_target.as_deref() == Some(select_path.as_str())
                    {
                        return;
                    }
                    this.instance.dir_error = None;
                    if !active {
                        this.set_game_dir(std::path::PathBuf::from(select_path.clone()));
                        this.instance.detail = false;
                    }
                    this.close_dir_menu(cx);
                    cx.notify();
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
        ));
        children.push(
            hover_row("dir-add", cx)
                .flex()
                .items_center()
                .gap(px(spacing::N10))
                .px(px(spacing::N10))
                .py(px(spacing::N9))
                .rounded(px(radius::SM))
                .cursor_pointer()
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
                                    this.instance.add_path = path.display().to_string();
                                    this.instance.add_error = None;
                                    this.instance.dir_error = None;
                                    this.instance
                                        .add_state
                                        .update(cx, |state, cx| state.set_value(name, window, cx));
                                    this.instance.add_open = true;
                                }
                                Ok(Ok(None)) => {}
                                Ok(Err(error)) => this.instance.dir_error = Some(error.to_string()),
                                Err(error) => this.instance.dir_error = Some(error.to_string()),
                            }
                            cx.notify();
                        })
                        .ok();
                    })
                    .detach();
                }))
                .child(Icon::new(IconName::FolderPlus).size(px(size::ICON_SM)))
                .child(
                    Text::new(t!("settings.version.select.addExistingDir").to_string())
                        .tone(TextTone::Secondary)
                        .size(TextSize::Base),
                )
                .into_any_element(),
        );
        if let Some(error) = self.instance.dir_error.clone() {
            children.push(
                Text::new(format_error_text(&error))
                    .tone(TextTone::Danger)
                    .size(TextSize::Sm)
                    .px(px(spacing::N8))
                    .py(px(spacing::N6))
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

    fn instance_version_list(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let query = self.instance.search.read(cx).value().trim().to_lowercase();
        let filtered: Vec<(usize, VersionEntry)> = self
            .versions
            .iter()
            .enumerate()
            .filter(|(_, version)| query.is_empty() || version.id.to_lowercase().contains(&query))
            .map(|(index, version)| (index, version.clone()))
            .collect();
        let mut page = page_container("instance-version-scroll", cx)
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .flex_1()
            .min_w(px(0.))
            .min_h_0()
            .rounded_br(self.theme.window_corners.bottom_right)
            .pl(px(spacing::N24))
            .pr(px(spacing::N32))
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
                            .text_color(rgba(Tone::Neutral.color(cx))),
                    )
                    .child(
                        Text::new(t!("settings.version.select.noVersions").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Md),
                    )
                    .child(
                        action_button(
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
                .child(controls::text_field(self, &self.instance.search)),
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
                                query = self.instance.search.read(cx).value().trim()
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
        let expanded = self.instance.expanded;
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
                closing: self.instance.closing,
                show_chevron: true,
                body: div().flex().flex_col().children(rows).into_any_element(),
                body_id: SharedString::from("instance-card-body"),
                max_body_height: None,
                body_scrollable: false,
                outer_scroll: None,
            },
            |this, _, cx| {
                if this.instance.expanded {
                    this.close_instance_list(cx);
                } else if this.open_popup(PopupId::InstanceList, cx) {
                    this.instance.expanded = true;
                    this.instance.closing = false;
                    cx.notify();
                }
            },
            window,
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
            this.instance.detail_tab = DetailTab::Mods;
            this.refresh_detail_items();
            this.load_instance_file_details(&setup_version_id, "mods", false, cx);
            this.instance.detail = true;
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
            this.instance.version_delete_target = Some(delete_id.clone());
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
                this.instance.detail = false;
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
                self.instance.game_dir_name.clear();
                self.versions.clear();
                self.selected = None;
                self.instance.detail_items.clear();
                self.instance.world_entries.clear();
            }
        }
        self.close_dir_menu(cx);
        self.instance.dir_error = None;
        self.show_toast(
            t!("settings.version.select.deleted", name = path).to_string(),
            cx,
        );
        cx.notify();
    }

    fn toggle_dir_menu(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.instance.dir_menu_open && self.instance.dir_menu_target.as_deref() == Some(path) {
            self.close_dir_menu(cx);
            return;
        }
        self.close_all_transient_popups(cx);
        self.instance.dir_menu_target = Some(path.to_string());
        self.instance.dir_menu_open = true;
        self.instance.dir_error = None;
        cx.notify();
    }

    fn dir_menu_items(&self, cx: &Context<Self>, path: &str, name: &str) -> Vec<MenuItem> {
        let shell = cx.entity();
        let rename_path = path.to_string();
        let rename_name = name.to_string();
        let rename_shell = shell.clone();
        let rename =
            MenuItem::new(t!("settings.version.select.rename")).on_click(move |window, cx| {
                rename_shell.update(cx, |this, cx| {
                    this.instance.rename_target = Some(rename_path.clone());
                    this.close_all_transient_popups(cx);
                    this.instance.rename_open = true;
                    this.instance.rename_error = None;
                    this.close_dir_menu(cx);
                    this.instance.rename_state.update(cx, |state, cx| {
                        state.set_value(rename_name.clone(), window, cx);
                    });
                    cx.notify();
                });
            });

        let open_path = path.to_string();
        let open_shell = shell.clone();
        let open = MenuItem::new(t!("settings.version.select.open")).on_click(move |_, cx| {
            open_shell.update(cx, |_, cx| {
                cx.stop_propagation();
                cx.open_with_system(Path::new(&open_path));
                cx.notify();
            });
        });

        let delete_path = path.to_string();
        let delete_shell = shell.clone();
        let delete = MenuItem::new(t!("settings.version.select.delete")).on_click(move |_, cx| {
            delete_shell.update(cx, |this, cx| {
                this.delete_game_dir(&delete_path, cx);
                this.close_dir_menu(cx);
                cx.notify();
            });
        });

        let refresh_path = path.to_string();
        let refresh_shell = shell.clone();
        let refresh =
            MenuItem::new(t!("settings.version.select.refresh")).on_click(move |_, cx| {
                refresh_shell.update(cx, |this, cx| {
                    this.set_game_dir(PathBuf::from(refresh_path.clone()));
                    this.instance.dir_error = None;
                    cx.notify();
                });
            });

        let import_path = path.to_string();
        let import_shell = shell.clone();
        let import = MenuItem::new(t!("settings.version.select.importModpack")).on_click(
            move |window, cx| {
                import_shell.update(cx, |this, cx| {
                    this.import_modpack(PathBuf::from(import_path.clone()), window, cx);
                    cx.notify();
                });
            },
        );

        vec![rename, open, delete, refresh, import]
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

fn group_label(text: String) -> AnyElement {
    Text::new(text)
        .tone(TextTone::Tertiary)
        .size(TextSize::Xs)
        .px(px(spacing::N8))
        .pt(px(spacing::N8))
        .pb(px(spacing::N6))
        .into_any_element()
}
