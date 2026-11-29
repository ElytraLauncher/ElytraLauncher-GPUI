//! 实例设置页各 tab：Mods / 存档 / 资源包 / 图标 / 服务器 / 日志。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::model::resources::ResourceItem;
use crate::app::model::versions::{VersionEntry, version_icon};
use crate::ui::components::batch_action_bar::{BatchActionBarSpec, batch_action_bar};
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, icon_action,
};
use crate::ui::components::community_file_row::{CommunityFileRowSpec, community_file_row};
use crate::ui::components::controls;
use crate::ui::components::empty::{EmptyState, empty_state};
use crate::ui::components::list_row::{ResourceRow, resource_row};
use crate::ui::components::setup_card::{SetupCardSpec, setup_card};
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::format::{fmt_size, fmt_unix};
use crate::ui::theme::*;

use super::DetailTab;

mod auto_tasks;
mod launch_options;
mod upgrade;

fn page_container() -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::N12))
        .flex_1()
        .w_full()
        .min_w(px(0.))
        .min_h_0()
        .overflow_x_hidden()
        .p(px(spacing::N20))
}

fn head_card(
    shell: &Shell,
    icon: IconName,
    title: String,
    actions: Option<AnyElement>,
) -> AnyElement {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .px(px(spacing::N14))
        .py(px(spacing::N12))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .rounded(px(radius::MD))
        .child(
            Icon::new(icon)
                .size(px(size::ICON_MD))
                .text_color(rgba(shell.palette.brand)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .text_size(px(font::BASE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(shell.palette.text_primary))
                .child(title),
        )
        .children(actions)
        .into_any_element()
}

fn setup_action(
    shell: &Shell,
    id: &'static str,
    icon: IconName,
    label: String,
    disabled: bool,
    cx: &mut Context<Shell>,
) -> Stateful<Div> {
    action_button(
        shell,
        id,
        Some(icon),
        label,
        ButtonTone::Secondary,
        ButtonSize::Sm,
        disabled,
        cx,
    )
}

fn list_card(body: AnyElement, footer: Option<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .min_w(px(0.))
        .min_h_0()
        .overflow_hidden()
        .child(body)
        .children(footer)
        .into_any_element()
}

fn list_scroll(id: &'static str, children: Vec<AnyElement>) -> AnyElement {
    div()
        .id(id)
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .min_w(px(0.))
        .min_h_0()
        .gap(px(spacing::N8))
        .p(px(spacing::N10))
        .overflow_x_hidden()
        .overflow_y_scrollbar()
        .children(children)
        .into_any_element()
}

impl Shell {
    pub(crate) fn settings_mods_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let query = self.detail_search.read(cx).value().trim().to_lowercase();
        let updatable = self.instance_mod_tab == 1;
        let updates_fresh = self.instance_updates_for.as_deref() == Some(version.id.as_str());
        let updates: Vec<&elytra_domain::game::updates::ModUpdate> = if updates_fresh {
            self.instance_updates.iter().collect()
        } else {
            Vec::new()
        };
        let updates_checked = updates_fresh && self.instance_updates_checked;
        let updates_count = updates.len();
        let details_key = format!("{}/mods", version.id);
        let details_fresh = self.instance_file_details_for.as_deref() == Some(details_key.as_str());
        let items: Vec<ResourceItem> = self
            .detail_items
            .iter()
            .filter(|item| {
                (query.is_empty() || item.name.to_lowercase().contains(&query))
                    && (!updatable || updates.iter().any(|update| update.file_name == item.name))
            })
            .cloned()
            .collect();
        let all_names: Vec<String> = items.iter().map(|item| item.name.clone()).collect();
        let all_selected = !all_names.is_empty()
            && all_names
                .iter()
                .all(|name| self.instance_selected.contains(name));

        let search_card = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .px(px(spacing::N14))
            .py(px(spacing::N10))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(radius::MD))
            .child(
                Icon::new(IconName::Search)
                    .size(px(14.))
                    .text_color(rgba(self.palette.text_tertiary)),
            )
            .child(
                div()
                    .flex_1()
                    .child(Input::new(&self.detail_search).h(px(24.))),
            );

        let tab = |index: usize, label: String, cx: &mut Context<Self>| {
            let active = self.instance_mod_tab == index;
            div()
                .id(SharedString::from(format!("mods-tab-{index}")))
                .relative()
                .px(px(spacing::N12))
                .py(px(spacing::N10))
                .cursor_pointer()
                .text_size(px(font::BASE))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(rgba(if active {
                    self.palette.brand
                } else {
                    self.palette.text_secondary
                }))
                .hover(|style| style.text_color(rgba(self.palette.text_primary)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.instance_mod_tab = index;
                    this.instance_selected.clear();
                    cx.notify();
                }))
                .child(label)
                .children(active.then(|| {
                    div()
                        .absolute()
                        .left(px(spacing::N12))
                        .right(px(spacing::N12))
                        .bottom_0()
                        .h(px(2.))
                        .rounded(px(1.))
                        .bg(rgba(self.palette.brand))
                }))
        };

        let check_label = if self.instance_updates_checking {
            t!("settings.version.setup.mods.checking").to_string()
        } else {
            t!("settings.version.setup.mods.checkUpdates").to_string()
        };
        let check = setup_action(
            self,
            "mods-check-updates",
            IconName::RefreshCw,
            check_label,
            self.instance_updates_checking || self.detail_items.is_empty(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(version) = this
                .selected
                .and_then(|index| this.versions.get(index))
                .cloned()
            {
                this.check_instance_mod_updates(&version, cx);
            }
        }));
        let open_folder = setup_action(
            self,
            "mods-open-folder",
            IconName::FolderOpen,
            t!("settings.version.setup.common.openFolder").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(id) = this.current_version_id() {
                this.open_instance_folder(&id, "mods", cx);
            }
        }));

        let rows: Vec<AnyElement> = items
            .iter()
            .map(|item| {
                let name = item.name.clone();
                let selected = self.instance_selected.contains(&name);
                let detail = details_fresh
                    .then(|| self.instance_file_details.get(&name))
                    .flatten();
                let update = updates
                    .iter()
                    .find(|update| update.file_name == name)
                    .copied();
                let updating = self.instance_updating.contains(&name);
                let translated = self.settings.download.translate_mode == "zh";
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
                let mut meta: Vec<String> = vec![fmt_size(item.size)];
                if !item.enabled {
                    meta.push(t!("settings.version.setup.mods.disabledBadge").to_string());
                }
                if updating {
                    meta.push(t!("settings.version.setup.mods.updating").to_string());
                } else if let Some(update) = update {
                    meta.push(format!("→ v{}", update.latest_version));
                }
                let pending = details_fresh && self.instance_file_identify_pending.contains(&name);
                let failed = details_fresh && self.instance_file_identify_failed.contains(&name);
                let click_name = name.clone();
                community_file_row(
                    self,
                    CommunityFileRowSpec {
                        id: SharedString::from(format!("settings-mod-{name}")),
                        title,
                        local_name: name,
                        description,
                        meta: meta.join(" · "),
                        icon_url: detail.and_then(|detail| detail.icon_url.clone()),
                        fallback_icon: if item.is_dir {
                            IconName::Folder
                        } else {
                            IconName::Puzzle
                        },
                        selected,
                        disabled: !item.enabled,
                        pending,
                        failed,
                    },
                    cx.listener(move |this, _, _, cx| {
                        this.toggle_instance_selection(&click_name);
                        cx.notify();
                    }),
                    cx,
                )
            })
            .collect();

        let body = if self.detail_items.is_empty() {
            empty_state(
                self,
                EmptyState::page(t!("settings.version.setup.mods.empty").to_string())
                    .icon(IconName::Puzzle)
                    .icon_size(size::ICON_2XL)
                    .grow(),
            )
        } else if rows.is_empty() {
            empty_state(
                self,
                EmptyState::page(if updatable {
                    if updates_checked {
                        t!("settings.version.setup.mods.noUpdate").to_string()
                    } else {
                        t!("settings.version.setup.mods.clickCheck").to_string()
                    }
                } else {
                    t!("settings.version.setup.mods.noMatch", query = query).to_string()
                })
                .icon(IconName::Puzzle)
                .icon_size(size::ICON_2XL)
                .grow(),
            )
        } else {
            let mut list_children: Vec<AnyElement> = Vec::new();
            if details_fresh && self.instance_file_details_network_error {
                list_children.push(
                    div()
                        .pb(px(spacing::N6))
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.danger))
                        .child(t!("settings.version.setup.mods.networkWarn").to_string())
                        .into_any_element(),
                );
            }
            list_children.extend(rows);
            list_scroll("settings-mods-list", list_children)
        };
        let body = self
            .switch_in(
                SharedString::from(format!("mods-tab-{}", updatable as u8)),
                div().flex().flex_col().flex_1().min_h_0().child(body),
            )
            .into_any_element();

        let footer = if self.instance_selected.is_empty() {
            None
        } else {
            let names: Vec<String> = self.instance_selected.iter().cloned().collect();
            let update_names: Vec<String> = self
                .instance_updates
                .iter()
                .filter(|update| self.instance_selected.contains(&update.file_name))
                .map(|update| update.file_name.clone())
                .collect();
            let selected_enabled = self
                .detail_items
                .iter()
                .filter(|item| self.instance_selected.contains(&item.name) && item.enabled)
                .count();
            let enable_label = if selected_enabled == 0 {
                t!("settings.version.setup.mods.enable").to_string()
            } else {
                t!("settings.version.setup.mods.disable").to_string()
            };
            let mut actions = vec![
                div()
                    .id("mods-batch-toggle")
                    .px(px(spacing::N14))
                    .py(px(spacing::N6))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_strong))
                    .cursor_pointer()
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_secondary))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_selected_mods(cx);
                    }))
                    .child(enable_label)
                    .into_any_element(),
            ];
            if !update_names.is_empty() {
                actions.push(
                    div()
                        .id("mods-batch-update")
                        .px(px(spacing::N14))
                        .py(px(spacing::N6))
                        .rounded(px(radius::SM))
                        .border_1()
                        .border_color(rgba(self.palette.brand))
                        .bg(rgba(self.palette.brand_bg))
                        .cursor_pointer()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.brand))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.update_selected_mods(cx);
                        }))
                        .child(
                            t!(
                                "settings.version.setup.mods.updateCount",
                                count = update_names.len()
                            )
                            .to_string(),
                        )
                        .into_any_element(),
                );
            }
            actions.push(
                div()
                    .id("mods-batch-delete")
                    .px(px(spacing::N14))
                    .py(px(spacing::N6))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.danger))
                    .cursor_pointer()
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.danger))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.request_instance_delete("mods", names.clone(), cx);
                    }))
                    .child(
                        t!(
                            "settings.version.setup.common.deleteCount",
                            count = self.instance_selected.len()
                        )
                        .to_string(),
                    )
                    .into_any_element(),
            );
            Some(batch_action_bar(
                self,
                BatchActionBarSpec {
                    all_selected,
                    count: self.instance_selected.len(),
                    actions,
                    boxed: false,
                },
                cx.listener(move |this, _, _, cx| {
                    if all_selected {
                        for name in &all_names {
                            this.instance_selected.remove(name);
                        }
                    } else {
                        for name in &all_names {
                            this.instance_selected.insert(name.clone());
                        }
                    }
                    cx.notify();
                }),
                cx.listener(|this, _, _, cx| {
                    this.instance_selected.clear();
                    cx.notify();
                }),
                cx,
            ))
        };

        page_container()
            .child(search_card)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .w_full()
                    .min_w(px(0.))
                    .min_h_0()
                    .overflow_hidden()
                    .bg(rgba(self.palette.surface_card))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .rounded(px(radius::MD))
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(spacing::N8))
                            .px(px(spacing::N14))
                            .border_b_1()
                            .border_color(rgba(self.palette.border_default))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .child(tab(
                                        0,
                                        t!(
                                            "settings.version.setup.mods.tabAll",
                                            count = self.detail_items.len()
                                        )
                                        .to_string(),
                                        cx,
                                    ))
                                    .child(tab(
                                        1,
                                        t!(
                                            "settings.version.setup.mods.tabUpdatable",
                                            count = updates_count
                                        )
                                        .to_string(),
                                        cx,
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N8))
                                    .child(check)
                                    .child(open_folder),
                            ),
                    )
                    .child(list_card(body, footer)),
            )
            .into_any_element()
    }

    pub(crate) fn settings_saves_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let version_id = version.id.clone();
        let open = setup_action(
            self,
            "saves-open-folder",
            IconName::FolderOpen,
            t!("settings.version.setup.saves.openFolder").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_instance_folder(&version_id, "saves", cx);
        }));
        let names: Vec<String> = self
            .world_entries
            .iter()
            .map(|world| world.name.clone())
            .collect();
        let all_selected = !names.is_empty()
            && names
                .iter()
                .all(|name| self.instance_selected.contains(name));
        let rows: Vec<AnyElement> = self
            .world_entries
            .iter()
            .map(|world| {
                let name = world.name.clone();
                let selected = self.instance_selected.contains(&name);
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
                let click_name = name.clone();
                let preview_name = name.clone();
                let preview_root = self
                    .game_dir
                    .join("versions")
                    .join(&version.id)
                    .join("saves")
                    .join(&preview_name);
                let preview = icon_action(
                    self,
                    SharedString::from(format!("settings-save-preview-{name}")),
                    IconName::MapPin,
                    IconActionTone::Brand,
                    size::ICON_BOX_MD,
                    cx,
                )
                .tip(t!("worldPreview.open"))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.worldmap_open_root(preview_root.clone(), cx);
                }));
                resource_row(
                    self,
                    ResourceRow::new(
                        SharedString::from(format!("settings-save-{name}")),
                        leading,
                        name,
                    )
                    .subtitle(
                        t!(
                            "settings.version.setup.saves.lastPlayed",
                            date = fmt_unix(world.last_modified)
                        )
                        .to_string(),
                    )
                    .selected(selected)
                    .actions(
                        div()
                            .flex()
                            .items_center()
                            .child(preview)
                            .into_any_element(),
                    )
                    .tail_width(40.),
                    Some(Box::new(cx.listener(move |this, _, _, cx| {
                        this.toggle_instance_selection(&click_name);
                        cx.notify();
                    }))),
                    cx,
                )
            })
            .collect();
        let body = if rows.is_empty() {
            empty_state(
                self,
                EmptyState::page(t!("settings.version.setup.saves.empty").to_string())
                    .icon(IconName::Map)
                    .icon_size(size::ICON_2XL)
                    .grow(),
            )
        } else {
            list_scroll("settings-saves-list", rows)
        };
        let footer = if self.instance_selected.is_empty() {
            None
        } else {
            let selected: Vec<String> = self.instance_selected.iter().cloned().collect();
            Some(batch_action_bar(
                self,
                BatchActionBarSpec {
                    all_selected,
                    count: selected.len(),
                    actions: vec![
                        div()
                            .id("saves-batch-delete")
                            .px(px(spacing::N14))
                            .py(px(spacing::N6))
                            .rounded(px(radius::SM))
                            .border_1()
                            .border_color(rgba(self.palette.danger))
                            .cursor_pointer()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.danger))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.request_instance_delete("saves", selected.clone(), cx);
                            }))
                            .child(
                                t!(
                                    "settings.version.setup.common.deleteCount",
                                    count = self.instance_selected.len()
                                )
                                .to_string(),
                            )
                            .into_any_element(),
                    ],
                    boxed: true,
                },
                cx.listener(move |this, _, _, cx| {
                    if all_selected {
                        for name in &names {
                            this.instance_selected.remove(name);
                        }
                    } else {
                        for name in &names {
                            this.instance_selected.insert(name.clone());
                        }
                    }
                    cx.notify();
                }),
                cx.listener(|this, _, _, cx| {
                    this.instance_selected.clear();
                    cx.notify();
                }),
                cx,
            ))
        };
        page_container()
            .child(head_card(
                self,
                IconName::Map,
                t!("settings.version.setup.saves.title").to_string(),
                Some(open.into_any_element()),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .w_full()
                    .min_w(px(0.))
                    .min_h_0()
                    .overflow_hidden()
                    .bg(rgba(self.palette.surface_card))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .rounded(px(radius::MD))
                    .child(body)
                    .children(footer),
            )
            .into_any_element()
    }

    pub(crate) fn settings_resource_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (icon, title_key, kind) = match self.detail_tab {
            DetailTab::Resourcepacks => (
                IconName::Palette,
                "settings.version.setup.resource.kindResourcepacks",
                "resourcepacks",
            ),
            DetailTab::Shaderpacks => (
                IconName::Sun,
                "settings.version.setup.resource.kindShaderpacks",
                "shaderpacks",
            ),
            _ => (
                IconName::Database,
                "settings.version.setup.resource.kindDatapacks",
                "datapacks",
            ),
        };
        let kind_label = t!(title_key).to_string();
        let kind_owned = kind.to_string();
        let version_id = version.id.clone();
        let details_key = format!("{}/{}", version.id, kind);
        let details_fresh = self.instance_file_details_for.as_deref() == Some(details_key.as_str());
        let translated = self.settings.download.translate_mode == "zh";
        let open = setup_action(
            self,
            "resource-open-folder",
            IconName::FolderOpen,
            t!("settings.version.setup.common.openFolder").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_instance_folder(&version_id, &kind_owned, cx);
        }));
        let names: Vec<String> = self
            .detail_items
            .iter()
            .map(|item| item.name.clone())
            .collect();
        let all_selected = !names.is_empty()
            && names
                .iter()
                .all(|name| self.instance_selected.contains(name));
        let rows: Vec<AnyElement> = self
            .detail_items
            .iter()
            .map(|item| {
                let name = item.name.clone();
                let selected = self.instance_selected.contains(&name);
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
                let mut meta: Vec<String> = vec![fmt_size(item.size)];
                if !item.enabled {
                    meta.push(t!("settings.version.setup.mods.disabledBadge").to_string());
                }
                let pending = details_fresh && self.instance_file_identify_pending.contains(&name);
                let failed = details_fresh && self.instance_file_identify_failed.contains(&name);
                let click_name = name.clone();
                community_file_row(
                    self,
                    CommunityFileRowSpec {
                        id: SharedString::from(format!("settings-res-{kind}-{name}")),
                        title,
                        local_name: name,
                        description,
                        meta: meta.join(" · "),
                        icon_url: detail.and_then(|detail| detail.icon_url.clone()),
                        fallback_icon: if item.is_dir { IconName::Folder } else { icon },
                        selected,
                        disabled: !item.enabled,
                        pending,
                        failed,
                    },
                    cx.listener(move |this, _, _, cx| {
                        this.toggle_instance_selection(&click_name);
                        cx.notify();
                    }),
                    cx,
                )
            })
            .collect();
        let body = if rows.is_empty() {
            empty_state(
                self,
                EmptyState::page(
                    t!(
                        "settings.version.setup.resource.empty",
                        kind = kind_label.clone()
                    )
                    .to_string(),
                )
                .icon(icon)
                .icon_size(size::ICON_2XL)
                .grow(),
            )
        } else {
            let mut list_children: Vec<AnyElement> = Vec::new();
            if details_fresh && self.instance_file_details_network_error {
                list_children.push(
                    div()
                        .pb(px(spacing::N6))
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.danger))
                        .child(t!("settings.version.setup.resource.networkWarn").to_string())
                        .into_any_element(),
                );
            }
            list_children.extend(rows);
            list_scroll("settings-resource-list", list_children)
        };
        let footer = if self.instance_selected.is_empty() {
            None
        } else {
            let selected: Vec<String> = self.instance_selected.iter().cloned().collect();
            let delete_kind = kind.to_string();
            Some(batch_action_bar(
                self,
                BatchActionBarSpec {
                    all_selected,
                    count: selected.len(),
                    actions: vec![
                        div()
                            .id("resource-batch-delete")
                            .px(px(spacing::N14))
                            .py(px(spacing::N6))
                            .rounded(px(radius::SM))
                            .border_1()
                            .border_color(rgba(self.palette.danger))
                            .cursor_pointer()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.danger))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.request_instance_delete(&delete_kind, selected.clone(), cx);
                            }))
                            .child(
                                t!(
                                    "settings.version.setup.common.deleteCount",
                                    count = self.instance_selected.len()
                                )
                                .to_string(),
                            )
                            .into_any_element(),
                    ],
                    boxed: false,
                },
                cx.listener(move |this, _, _, cx| {
                    if all_selected {
                        for name in &names {
                            this.instance_selected.remove(name);
                        }
                    } else {
                        for name in &names {
                            this.instance_selected.insert(name.clone());
                        }
                    }
                    cx.notify();
                }),
                cx.listener(|this, _, _, cx| {
                    this.instance_selected.clear();
                    cx.notify();
                }),
                cx,
            ))
        };
        page_container()
            .child(head_card(
                self,
                icon,
                t!("settings.version.setup.resource.title", kind = kind_label).to_string(),
                Some(open.into_any_element()),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .w_full()
                    .min_w(px(0.))
                    .min_h_0()
                    .overflow_hidden()
                    .bg(rgba(self.palette.surface_card))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .rounded(px(radius::MD))
                    .child(body)
                    .children(footer),
            )
            .into_any_element()
    }

    pub(crate) fn settings_misc_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let version_dir = self.game_dir.join("versions").join(&version.id);
        let icon = version_icon(&version_dir);
        let source = self.version_icon_source(&version.id);
        let source_label = match source {
            "custom" => t!("settings.version.setup.misc.sourceCustom").to_string(),
            "pack" => t!("settings.version.setup.misc.sourcePack").to_string(),
            _ => t!("settings.version.setup.misc.sourceDefault").to_string(),
        };
        let preview: AnyElement = match icon {
            Some(path) => img(path)
                .size(px(48.))
                .rounded(px(radius::SM))
                .border_1()
                .border_color(rgba(self.palette.border_default))
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None => div()
                .size(px(48.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .border_1()
                .border_color(rgba(self.palette.border_default))
                .bg(rgba(self.palette.surface_page))
                .text_size(px(font::XS))
                .text_color(rgba(self.palette.text_tertiary))
                .child(t!("settings.version.setup.misc.none").to_string())
                .into_any_element(),
        };
        let pick = setup_action(
            self,
            "misc-pick-icon",
            IconName::ImagePlus,
            t!("settings.version.setup.misc.pickImage").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(|this, _, window, cx| {
            if let Some(id) = this.current_version_id() {
                this.pick_version_icon(id, window, cx);
            }
        }));
        let reset = setup_action(
            self,
            "misc-reset-icon",
            IconName::RefreshCw,
            t!("settings.version.setup.misc.resetButton").to_string(),
            source != "custom",
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(id) = this.current_version_id() {
                this.reset_version_icon(&id, cx);
            }
        }));
        let button_row = |button: Stateful<Div>| {
            div()
                .flex()
                .justify_end()
                .px(px(spacing::N16))
                .pb(px(spacing::N14))
                .child(button)
        };
        page_container()
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.misc.title").to_string(),
                    desc: None,
                    actions: None,
                    flush: true,
                    fill: false,
                    body: div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N14))
                        .px(px(spacing::N16))
                        .py(px(spacing::N10))
                        .child(preview)
                        .child(
                            div()
                                .text_size(px(font::SM))
                                .text_color(rgba(self.palette.text_tertiary))
                                .child(source_label),
                        )
                        .into_any_element(),
                },
            ))
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.misc.customTitle").to_string(),
                    desc: Some(t!("settings.version.setup.misc.customDesc").to_string()),
                    actions: None,
                    flush: true,
                    fill: false,
                    body: button_row(pick).into_any_element(),
                },
            ))
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.misc.resetTitle").to_string(),
                    desc: Some(t!("settings.version.setup.misc.resetDesc").to_string()),
                    actions: None,
                    flush: true,
                    fill: false,
                    body: button_row(reset).into_any_element(),
                },
            ))
            .id("instance-misc-scroll")
            .overflow_y_scrollbar()
            .into_any_element()
    }

    pub(crate) fn settings_server_page(
        &self,
        _version: &VersionEntry,
        _cx: &mut Context<Self>,
    ) -> AnyElement {
        let row = |label: String, input: AnyElement, trailing: Option<AnyElement>| {
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N12))
                .child(
                    div()
                        .w(px(72.))
                        .flex_none()
                        .text_size(px(font::BASE))
                        .text_color(rgba(self.palette.text_secondary))
                        .child(label),
                )
                .child(div().flex_1().min_w(px(0.)).child(input))
                .children(trailing)
        };
        let saved = self.instance_server_saved.then(|| {
            div()
                .flex_none()
                .text_size(px(font::SM))
                .text_color(rgba(self.palette.brand))
                .child(t!("settings.version.setup.server.saved").to_string())
                .into_any_element()
        });
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N14))
            .child(row(
                t!("settings.version.setup.server.address").to_string(),
                controls::text_field(self, &self.instance_server_input),
                None,
            ))
            .child(row(
                t!("settings.version.setup.server.port").to_string(),
                controls::text_field(self, &self.instance_port_input),
                saved,
            ))
            .child(
                div()
                    .text_size(px(font::SM))
                    .line_height(relative(font::LH_RELAXED))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.version.setup.server.note").to_string()),
            )
            .into_any_element();
        page_container()
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.server.title").to_string(),
                    desc: Some(t!("settings.version.setup.server.subtitle").to_string()),
                    actions: None,
                    flush: false,
                    fill: false,
                    body,
                },
            ))
            .id("instance-server-scroll")
            .overflow_y_scrollbar()
            .into_any_element()
    }

    pub(crate) fn settings_logs_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let version_id = version.id.clone();
        let open = setup_action(
            self,
            "logs-open-folder",
            IconName::FolderOpen,
            t!("settings.version.setup.logs.openDir").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_instance_log_dir(&version_id, cx);
        }));
        let refresh_id = version.id.clone();
        let refresh = setup_action(
            self,
            "logs-refresh",
            IconName::RefreshCw,
            t!("settings.version.setup.logs.refresh").to_string(),
            self.instance_log_loading,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.load_instance_log(&refresh_id, cx);
        }));
        let actions = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .child(open)
            .child(refresh)
            .into_any_element();
        let log_text = if self.instance_log_loading {
            t!("settings.version.setup.logs.loading").to_string()
        } else {
            self.instance_log
                .clone()
                .unwrap_or_else(|| t!("settings.version.setup.logs.empty").to_string())
        };
        let log = div()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .px(px(spacing::N16))
            .pb(px(spacing::N16))
            .child(
                div()
                    .id("instance-log-view")
                    .flex_1()
                    .min_h(px(0.))
                    .min_w(px(0.))
                    .p(px(spacing::N12))
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .bg(rgba(self.palette.surface_page))
                    .overflow_x_hidden()
                    .overflow_y_scrollbar()
                    .whitespace_normal()
                    .font_family("Consolas")
                    .text_size(px(font::SM))
                    .line_height(relative(font::LH_CODE))
                    .text_color(rgba(self.palette.text_secondary))
                    .child(log_text),
            )
            .into_any_element();
        page_container()
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.logs.title").to_string(),
                    desc: Some(t!("settings.version.setup.logs.subtitle").to_string()),
                    actions: Some(actions),
                    flush: true,
                    fill: true,
                    body: log,
                },
            ))
            .into_any_element()
    }
}

impl Shell {
    pub(crate) fn settings_export_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let script_id = version.id.clone();
        let script = setup_action(
            self,
            "export-launch-script",
            IconName::FileText,
            t!("settings.version.setup.export.scriptButton").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.export_launch_script(&script_id, cx);
        }));
        let mrpack_id = version.id.clone();
        let mrpack = setup_action(
            self,
            "export-mrpack",
            IconName::Upload,
            t!("settings.version.setup.export.modpackButton").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.export_modpack(
                &mrpack_id,
                elytra_domain::task::ModpackExportFormat::Mrpack,
                cx,
            );
        }));
        let curseforge_id = version.id.clone();
        let curseforge = setup_action(
            self,
            "export-curseforge",
            IconName::Upload,
            t!("settings.version.setup.export.modpackCurseforgeButton").to_string(),
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.export_modpack(
                &curseforge_id,
                elytra_domain::task::ModpackExportFormat::Curseforge,
                cx,
            );
        }));
        let ext = if cfg!(windows) { "BAT" } else { "SH" };
        page_container()
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.export.scriptTitle").to_string(),
                    desc: Some(
                        t!("settings.version.setup.export.scriptDesc", ext = ext).to_string(),
                    ),
                    actions: None,
                    flush: true,
                    fill: false,
                    body: div()
                        .flex()
                        .justify_end()
                        .px(px(spacing::N16))
                        .pb(px(spacing::N14))
                        .child(script)
                        .into_any_element(),
                },
            ))
            .child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.export.modpackTitle").to_string(),
                    desc: Some(t!("settings.version.setup.export.modpackDesc").to_string()),
                    actions: None,
                    flush: true,
                    fill: false,
                    body: div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N4))
                        .px(px(spacing::N16))
                        .child(
                            div()
                                .text_size(px(font::SM))
                                .line_height(relative(font::LH_RELAXED))
                                .text_color(rgba(self.palette.text_tertiary))
                                .child(
                                    t!("settings.version.setup.export.curseforgeHint").to_string(),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(font::SM))
                                .line_height(relative(font::LH_RELAXED))
                                .text_color(rgba(self.palette.text_tertiary))
                                .child(
                                    t!("settings.version.setup.export.modpackTaskHint").to_string(),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap(px(spacing::N8))
                                .pt(px(spacing::N10))
                                .pb(px(spacing::N14))
                                .child(mrpack)
                                .child(curseforge),
                        )
                        .into_any_element(),
                },
            ))
            .id("instance-export-scroll")
            .overflow_y_scrollbar()
            .into_any_element()
    }
}
