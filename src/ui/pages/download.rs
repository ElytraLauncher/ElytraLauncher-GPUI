use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::button::Button;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::controls;
use crate::ui::format::fmt_count;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::{color, *};

impl Shell {
    pub(crate) fn download_page(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let nav = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .w(px(size::DOWNLOAD_NAV_W))
            .min_w(px(size::DOWNLOAD_NAV_MIN_W))
            .h_full()
            .bg(rgba(self.palette.surface_card))
            .border_r_1()
            .border_color(rgba(self.palette.border_default))
            .px(px(spacing::N12))
            .py(px(spacing::N16))
            .child(self.download_tab(0, t!("download.tabs.vanilla").to_string(), cx))
            .child(
                div()
                    .mt(px(spacing::N10))
                    .mb(px(spacing::N4))
                    .px(px(spacing::N10))
                    .text_size(px(font::XS))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("download.tabs.community").to_string()),
            )
            .child(self.download_tab(1, t!("download.tabs.mod").to_string(), cx));
        let content: AnyElement = match self.dl_tab {
            0 => {
                if self.install.vd_selected.is_some() {
                    self.vanilla_detail(window, cx)
                } else {
                    self.vanilla_list(window, cx)
                }
            }
            _ => self.mod_content(cx),
        };
        div()
            .flex()
            .flex_1()
            .h_full()
            .bg(rgba(self.palette.surface_page))
            .child(nav)
            .child(
                div()
                    .id("download-body")
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N16))
                    .flex_1()
                    .min_w(px(0.))
                    .min_h_0()
                    .p(px(spacing::N24))
                    .overflow_y_scroll()
                    .child(self.section_title(match self.dl_tab {
                        0 => t!("download.tabs.vanilla").to_string(),
                        _ => t!("download.tabs.mod").to_string(),
                    }))
                    .child(content),
            )
            .into_any_element()
    }

    fn mod_content(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.searching {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(font::BASE))
                .text_color(rgba(self.palette.text_tertiary))
                .child(t!("community.loading").to_string())
                .into_any_element();
        }
        if let Some(error) = &self.search_error {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(font::SM))
                .text_color(rgba(self.palette.danger))
                .child(error.clone())
                .into_any_element();
        }
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .flex_1()
            .min_h(px(0.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.search_input)),
                    )
                    .child(
                        Button::new("community-search")
                            .label(t!("common.action.search").to_string())
                            .on_click(cx.listener(|this, _, _, cx| this.start_search(cx))),
                    ),
            );
        if self.search_results.is_empty() {
            body = body.child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(spacing::N8))
                    .child(
                        Icon::new(IconName::Search)
                            .size(px(44.))
                            .text_color(rgba(self.palette.text_tertiary)),
                    )
                    .child(
                        div()
                            .text_size(px(font::BASE))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("community.empty").to_string()),
                    ),
            );
        } else {
            let rows: Vec<AnyElement> = self
                .search_results
                .iter()
                .take(20)
                .map(|project| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N12))
                        .p(px(spacing::N8))
                        .rounded(px(radius::MD))
                        .bg(rgba(self.palette.surface_card))
                        .border_1()
                        .border_color(rgba(self.palette.border_default))
                        .child(if let Some(url) = &project.icon_url {
                            img(url.clone())
                                .size(px(size::ICON_LG))
                                .rounded(px(radius::SM))
                                .object_fit(ObjectFit::Contain)
                                .into_any_element()
                        } else {
                            div()
                                .size(px(size::ICON_LG))
                                .rounded(px(radius::SM))
                                .bg(rgba(self.palette.border_default))
                                .into_any_element()
                        })
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .child(
                                    div()
                                        .text_size(px(font::MD))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba(self.palette.text_primary))
                                        .child(project.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(font::SM))
                                        .text_color(rgba(self.palette.text_tertiary))
                                        .child(project.description.clone()),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_end()
                                .gap(px(spacing::N2))
                                .child(
                                    div()
                                        .text_size(px(font::XS))
                                        .text_color(rgba(self.palette.text_tertiary))
                                        .child(
                                            t!(
                                                "community.downloads",
                                                count = fmt_count(project.downloads)
                                            )
                                            .to_string(),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(font::XS))
                                        .text_color(rgba(self.palette.brand))
                                        .child(project.category.clone().unwrap_or_default()),
                                ),
                        )
                        .into_any_element()
                })
                .collect();
            body = body.child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .children(rows),
            );
        }
        body.into_any_element()
    }

    fn download_tab(&self, index: usize, label: String, cx: &mut Context<Self>) -> AnyElement {
        let active = self.dl_tab == index;
        div()
            .id(SharedString::from(format!("dl-tab-{index}")))
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .h(px(32.))
            .px(px(spacing::N10))
            .rounded(px(radius::SM))
            .cursor_pointer()
            .text_size(px(font::SM))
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
            .bg(rgba(if active {
                self.palette.brand_bg
            } else {
                color::TRANSPARENT
            }))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.dl_tab = index;
                if index == 0
                    && this.install.vanilla_versions.is_empty()
                    && !this.install.vanilla_loading
                {
                    this.load_vanilla_list(cx);
                }
                cx.notify();
            }))
            .child(label)
            .into_any_element()
    }

    fn vanilla_list(&self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.install.vanilla_loading {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(font::BASE))
                .text_color(rgba(self.palette.text_tertiary))
                .child(t!("community.loading").to_string())
                .into_any_element();
        }
        if let Some(error) = self.install.vanilla_error.clone() {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(font::SM))
                .text_color(rgba(self.palette.danger))
                .child(error)
                .into_any_element();
        }
        let rows: Vec<AnyElement> = self
            .install
            .vanilla_versions
            .iter()
            .map(|entry| {
                let id = entry.id.clone();
                let entry_id = id.clone();
                let kind = if entry.r#type == "release" {
                    t!("download.vanilla.release").to_string()
                } else {
                    t!("download.vanilla.snapshot").to_string()
                };
                self.hoverable(
                    SharedString::from(format!("vanilla-row-{id}")),
                    HoverConfig::new()
                        .bg(color::TRANSPARENT, self.palette.surface_hover)
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_center()
                .gap(px(spacing::N12))
                .h(px(40.))
                .px(px(spacing::N12))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_vanilla_detail(entry_id.clone(), window, cx);
                }))
                .child(
                    div()
                        .text_size(px(font::MD))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgba(self.palette.text_primary))
                        .child(id),
                )
                .child(
                    div()
                        .px(px(spacing::N6))
                        .py(px(spacing::N2))
                        .rounded(px(radius::XS))
                        .bg(rgba(self.palette.surface_hover))
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(kind),
                )
                .into_any_element()
            })
            .collect();
        div()
            .flex_1()
            .min_h(px(0.))
            .overflow_hidden()
            .flex()
            .flex_col()
            .children(rows)
            .into_any_element()
    }

    fn vanilla_detail(&self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(id) = self.install.vd_selected.clone() else {
            return div().into_any_element();
        };
        let names = ["Fabric", "Quilt", "Forge", "NeoForge", "OptiFine"];
        let mut cards: Vec<AnyElement> = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let name = name.to_string();
            let selected = self.install.vd_loader_selected[index]
                .and_then(|version_index| {
                    self.install.vd_loaders[index]
                        .as_ref()
                        .and_then(|list| list.get(version_index))
                        .cloned()
                })
                .unwrap_or_else(|| t!("download.vanilla.none").to_string());
            let expanded = self.install.vd_loader_expanded[index];
            let header = self
                .hoverable(
                    SharedString::from(format!("vd-loader-{index}")),
                    HoverConfig::new()
                        .bg(color::TRANSPARENT, self.palette.surface_hover)
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .h(px(size::ONLINE_HEADER_H))
                .px(px(spacing::N10))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.install.vd_loaders[index].is_none() {
                        this.fetch_vd_loader(index, cx);
                    } else {
                        this.install.vd_loader_expanded[index] =
                            !this.install.vd_loader_expanded[index];
                        cx.notify();
                    }
                }))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(font::SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgba(self.palette.text_primary))
                        .child(name.clone()),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(selected.clone()),
                )
                .child(
                    Icon::new(if expanded {
                        IconName::ChevronUp
                    } else {
                        IconName::ChevronDown
                    })
                    .size(px(size::ICON_SM))
                    .text_color(rgba(self.palette.text_tertiary)),
                );
            let mut card = div()
                .flex()
                .flex_col()
                .rounded(px(radius::SM))
                .border_1()
                .border_color(rgba(self.palette.border_default))
                .child(header);
            if expanded {
                let versions: Vec<AnyElement> = self.install.vd_loaders[index]
                    .as_ref()
                    .map(|list| {
                        list.iter()
                            .take(30)
                            .enumerate()
                            .map(|(version_index, version)| {
                                let version = version.clone();
                                self.hoverable(
                                    SharedString::from(format!("vd-ver-{index}-{version_index}")),
                                    HoverConfig::new()
                                        .bg(color::TRANSPARENT, self.palette.brand_bg)
                                        .radius(radius::SM),
                                    cx,
                                )
                                .flex()
                                .items_center()
                                .h(px(size::INPUT_H))
                                .px(px(spacing::N12))
                                .cursor_pointer()
                                .text_size(px(font::SM))
                                .text_color(rgba(self.palette.text_secondary))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.install.vd_loader_selected[index] = Some(version_index);
                                    cx.notify();
                                }))
                                .child(version)
                                .into_any_element()
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                card = card.child(
                    div()
                        .flex()
                        .flex_col()
                        .border_t_1()
                        .border_color(rgba(self.palette.border_default))
                        .children(versions),
                );
            }
            cards.push(card.into_any_element());
        }
        div()
            .flex_1()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        self.hoverable(
                            "vd-back",
                            HoverConfig::new()
                                .bg(color::TRANSPARENT, self.palette.surface_hover)
                                .radius(radius::SM),
                            cx,
                        )
                        .size(px(size::SMALL_BUTTON))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::SM))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.install.vd_selected = None;
                            cx.notify();
                        }))
                        .child(
                            Icon::new(IconName::ArrowLeft)
                                .size(px(size::ICON_SM))
                                .text_color(rgba(self.palette.text_secondary)),
                        ),
                    )
                    .child(
                        div()
                            .text_size(px(font::XL))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(self.palette.text_primary))
                            .child(id.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .max_w(px(300.))
                            .child(controls::text_field(self, &self.install.vd_dir_input)),
                    ),
            )
            .child(div().flex().flex_col().gap(px(spacing::N6)).children(cards))
            .child(
                div().flex().items_center().gap(px(spacing::N8)).child(
                    div()
                        .id("vd-install")
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(px(32.))
                        .px(px(spacing::N16))
                        .rounded(px(radius::MD))
                        .bg(rgba(if self.install.vd_install_busy {
                            self.palette.text_tertiary
                        } else {
                            self.palette.brand
                        }))
                        .cursor_pointer()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgba(self.palette.text_inverse))
                        .on_click(cx.listener(|this, _, _, cx| this.install_vanilla(cx)))
                        .child(if self.install.vd_install_busy {
                            t!("settings.loader.installingShort").to_string()
                        } else {
                            t!("settings.loader.install").to_string()
                        }),
                ),
            )
            .into_any_element()
    }

    pub(crate) fn start_search(&mut self, cx: &mut Context<Self>) {
        let query = self.search_input.read(cx).value().to_string();
        if query.trim().is_empty() || self.searching {
            return;
        }
        self.searching = true;
        self.search_error = None;
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = elytra_domain::util::block_on(async {
                let q = elytra_domain::game::community::SearchQuery {
                    query,
                    game_version: None,
                    loader: None,
                    category: Some("mod".into()),
                    tag: None,
                    sort: None,
                    offset: 0,
                    page_size: 20,
                };
                elytra_domain::game::community::search_community("modrinth", &q, false)
                    .await
                    .map(|page| page.items)
                    .map_err(|error| error.to_string())
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await;
            this.update(cx, |this, cx| {
                this.searching = false;
                match result {
                    Ok(Ok(items)) => this.search_results = items,
                    Ok(Err(error)) => this.search_error = Some(error),
                    Err(_) => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
