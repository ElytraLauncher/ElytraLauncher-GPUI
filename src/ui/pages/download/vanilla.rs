use super::*;
use crate::ui::components::controls;
use crate::ui::components::expander::{ExpandableCard, expandable_card};
use crate::ui::format::{fmt_datetime, format_error_text};
use elytra_domain::game::version::model::VersionMeta;
use std::path::Path;

fn is_april_fools(version: &VersionMeta) -> bool {
    version.release_time.get(5..10) == Some("04-01")
}

const LOADER_ICONS: [&str; 5] = [
    "assets/loader/fabric.png",
    "assets/loader/quilt.png",
    "assets/loader/forge.png",
    "assets/loader/neoforge.png",
    "assets/loader/optifine.png",
];

fn version_icon(version: Option<&VersionMeta>) -> &'static str {
    match version.map(|v| v.r#type.as_str()) {
        Some("release") => "assets/vanilla/grass.png",
        Some("snapshot") => "assets/vanilla/command.png",
        Some(t) if t.starts_with("old_") => "assets/vanilla/cobble.png",
        _ => "assets/vanilla/grass.png",
    }
}

impl Shell {
    pub(crate) fn download_vanilla_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.install.vd_selected.is_some() {
            self.vanilla_detail(window, cx)
        } else {
            self.vanilla_list(window, cx)
        }
    }

    fn vanilla_list(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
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
                .child(format_error_text(&error))
                .into_any_element();
        }

        let latest_release = self
            .install
            .vanilla_latest_release
            .as_ref()
            .and_then(|id| self.install.vanilla_versions.iter().find(|v| &v.id == id));
        let latest_snapshot = self
            .install
            .vanilla_latest_snapshot
            .as_ref()
            .and_then(|id| self.install.vanilla_versions.iter().find(|v| &v.id == id));

        let releases: Vec<&VersionMeta> = self
            .install
            .vanilla_versions
            .iter()
            .filter(|v| v.r#type == "release")
            .collect();
        let snapshots: Vec<&VersionMeta> = self
            .install
            .vanilla_versions
            .iter()
            .filter(|v| v.r#type == "snapshot" && !is_april_fools(v))
            .collect();
        let old_versions: Vec<&VersionMeta> = self
            .install
            .vanilla_versions
            .iter()
            .filter(|v| v.r#type.starts_with("old_"))
            .collect();
        let april_fools: Vec<&VersionMeta> = self
            .install
            .vanilla_versions
            .iter()
            .filter(|v| v.r#type == "snapshot" && is_april_fools(v))
            .collect();

        let latest_card = div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(px(radius::LG))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .overflow_hidden()
            .child(self.vanilla_card_title(t!("download.vanilla.latestTitle").to_string()))
            .children(latest_release.map(|version| {
                self.vanilla_row(
                    version,
                    t!(
                        "download.vanilla.latestRelease",
                        date = fmt_datetime(&version.release_time)
                    )
                    .to_string(),
                    "assets/vanilla/grass.png",
                    "latest-release",
                    cx,
                )
            }))
            .children(latest_snapshot.map(|version| {
                self.vanilla_row(
                    version,
                    t!(
                        "download.vanilla.latestSnapshot",
                        date = fmt_datetime(&version.release_time)
                    )
                    .to_string(),
                    "assets/vanilla/command.png",
                    "latest-snapshot",
                    cx,
                )
            }));

        let groups = [
            (
                t!("download.vanilla.release").to_string(),
                "assets/vanilla/grass.png",
                releases,
                0,
            ),
            (
                t!("download.vanilla.snapshot").to_string(),
                "assets/vanilla/command.png",
                snapshots,
                1,
            ),
            (
                t!("download.vanilla.old").to_string(),
                "assets/vanilla/cobble.png",
                old_versions,
                2,
            ),
            (
                t!("download.vanilla.aprilFools").to_string(),
                "assets/vanilla/emerald.png",
                april_fools,
                3,
            ),
        ];

        let mut cards = div().flex().flex_col().gap(px(spacing::N16)).w_full();
        cards = cards.child(latest_card);
        for (label, icon, versions, index) in groups {
            let expanded = self.dl_expanded[index];
            let closing = self.dl_closing == Some(index);
            let body: AnyElement = if expanded || closing {
                if versions.is_empty() {
                    div()
                        .px(px(spacing::N16))
                        .py(px(spacing::N12))
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("download.vanilla.empty").to_string())
                        .into_any_element()
                } else {
                    let total = versions.len();
                    let visible_height = (total as f32 * 54.0).min(360.0);
                    let limit = self.dl_visible[index].min(total);
                    let rows: Vec<AnyElement> = versions
                        .iter()
                        .take(limit)
                        .map(|version| {
                            self.vanilla_row(
                                version,
                                fmt_datetime(&version.release_time),
                                icon,
                                &format!("group-{index}-{}", version.id),
                                cx,
                            )
                        })
                        .collect();
                    let scroll_id = SharedString::from(format!("vanilla-scroll-{index}"));
                    let inner_handle = window
                        .use_keyed_state(scroll_id.clone(), cx, |_, _| ScrollHandle::default())
                        .read(cx)
                        .clone();
                    let outer_handle = window
                        .use_keyed_state(SharedString::from("download-body-scroll"), cx, |_, _| {
                            ScrollHandle::default()
                        })
                        .read(cx)
                        .clone();
                    div()
                        .flex()
                        .flex_col()
                        .h(px(visible_height))
                        .w_full()
                        .children(rows)
                        .overflow_y_scrollbar()
                        .id(scroll_id)
                        .on_scroll(cx.listener(move |this, event: &ScrollEvent, _, cx| {
                            let dy = match event.delta {
                                ScrollDelta::Pixels(delta) => f32::from(delta.y),
                                ScrollDelta::Lines(delta) => delta.y * 24.0,
                            };
                            if this.dl_visible[index] < total {
                                this.dl_visible[index] = (this.dl_visible[index] + 80).min(total);
                                cx.notify();
                                return;
                            }
                            let offset = inner_handle.offset().y;
                            let max = inner_handle.max_offset().y;
                            let at_top = offset >= px(-0.5);
                            let at_bottom = offset <= max + px(1.0);
                            if (dy < 0.0 && at_bottom) || (dy > 0.0 && at_top) {
                                let current = outer_handle.offset().y;
                                let outer_max = outer_handle.max_offset().y;
                                outer_handle.set_offset(point(
                                    px(0.),
                                    (current + px(dy)).clamp(outer_max, px(0.)),
                                ));
                            }
                            cx.notify();
                        }))
                        .into_any_element()
                }
            } else {
                div().into_any_element()
            };
            cards = cards.child(expandable_card(
                self,
                ExpandableCard {
                    id: SharedString::from(format!("vanilla-group-{index}")),
                    title: label,
                    title_size: font::MD,
                    subtitle: None,
                    count: Some(versions.len().to_string()),
                    leading: None,
                    actions: None,
                    expanded,
                    closing,
                    show_chevron: true,
                    body,
                    body_id: SharedString::from(format!("vanilla-group-body-{index}")),
                    max_body_height: None,
                    body_scrollable: false,
                },
                move |this, _, cx| {
                    if this.dl_expanded[index] {
                        this.dl_expanded[index] = false;
                        this.dl_closing = Some(index);
                        cx.spawn(async move |this, cx| {
                            cx.background_executor()
                                .timer(std::time::Duration::from_millis(160))
                                .await;
                            this.update(cx, |this, cx| {
                                if this.dl_closing == Some(index) {
                                    this.dl_closing = None;
                                    cx.notify();
                                }
                            })
                            .ok();
                        })
                        .detach();
                    } else {
                        this.dl_expanded[index] = true;
                        this.dl_closing = None;
                    }
                    cx.notify();
                },
                cx,
            ));
        }
        cards.into_any_element()
    }

    fn vanilla_card_title(&self, title: String) -> AnyElement {
        div()
            .flex()
            .items_center()
            .px(px(spacing::N16))
            .py(px(spacing::N12))
            .text_size(px(font::MD))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgba(self.palette.text_primary))
            .child(title)
            .into_any_element()
    }

    fn vanilla_row(
        &self,
        version: &VersionMeta,
        subtitle: String,
        icon: &'static str,
        row_key: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = version.id.clone();
        let click_id = id.clone();
        self.hoverable(
            SharedString::from(format!("vanilla-row-{row_key}-{id}")),
            HoverConfig::new()
                .bg(color::TRANSPARENT, self.palette.surface_hover)
                .radius(radius::SM),
            cx,
        )
        .flex()
        .w_full()
        .h(px(52.))
        .mb(px(spacing::N2))
        .items_center()
        .gap(px(spacing::N12))
        .px(px(spacing::N16))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.open_vanilla_detail(click_id.clone(), window, cx);
        }))
        .child(
            img(Path::new(icon))
                .size(px(36.))
                .rounded(px(radius::XS))
                .object_fit(ObjectFit::Contain),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(font::LG))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(self.palette.text_primary))
                        .child(id),
                )
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(subtitle),
                ),
        )
        .into_any_element()
    }

    fn vanilla_detail(&self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(id) = self.install.vd_selected.clone() else {
            return div().into_any_element();
        };
        let version = self.install.vanilla_versions.iter().find(|v| v.id == id);
        let main_loader = (0..4).find(|index| self.install.vd_loader_selected[*index].is_some());
        let header_icon = main_loader
            .map(|index| LOADER_ICONS[index])
            .unwrap_or_else(|| version_icon(version));
        let dir_value = self
            .install
            .vd_dir_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let resolved_dir = if dir_value.is_empty() {
            id.clone()
        } else {
            dir_value
        };

        let header = div()
            .flex()
            .items_center()
            .gap(px(spacing::N12))
            .px(px(spacing::N16))
            .py(px(spacing::N10))
            .rounded(px(radius::MD))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .child(
                self.hoverable(
                    "vd-back",
                    HoverConfig::new()
                        .bg(color::TRANSPARENT, self.palette.surface_hover)
                        .radius(radius::SM),
                    cx,
                )
                .size(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.install.vd_selected = None;
                    this.hover_states.clear();
                    cx.notify();
                }))
                .child(
                    Icon::new(IconName::ArrowLeft)
                        .size(px(size::ICON_SM))
                        .text_color(rgba(self.palette.text_secondary)),
                ),
            )
            .child(
                img(Path::new(header_icon))
                    .size(px(28.))
                    .rounded(px(radius::XS))
                    .object_fit(ObjectFit::Contain),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .text_size(px(font::LG))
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
            .child(
                div()
                    .flex_none()
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("download.vanilla.directory", name = resolved_dir).to_string()),
            );

        let mut cards: Vec<AnyElement> = Vec::new();
        for (index, name) in ["Fabric", "Quilt", "Forge", "NeoForge", "OptiFine"]
            .iter()
            .enumerate()
        {
            let name = name.to_string();
            let list = self.install.vd_loaders[index].as_ref();
            let loading = self.install.vd_loader_loading[index];
            let selected = self.install.vd_loader_selected[index]
                .and_then(|version_index| list.and_then(|list| list.get(version_index)).cloned());
            let has_versions = list.is_some_and(|list| !list.is_empty());
            let expanded = self.install.vd_loader_expanded[index];
            let closing = self.install.vd_loader_closing == Some(index);
            let subtitle = if let Some(version) = &selected {
                format!("{name} {version}")
            } else if loading {
                t!("download.vanilla.loaderLoading").to_string()
            } else if has_versions {
                t!("download.vanilla.loaderAvailable").to_string()
            } else {
                t!("download.vanilla.loaderUnavailable").to_string()
            };
            let subtitle_row = div()
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(subtitle),
                )
                .children(if index <= 1 {
                    Some(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.warning))
                            .child(t!("download.vanilla.compatibilityUnconfirmed").to_string()),
                    )
                } else {
                    None
                })
                .children(if index == 4 && main_loader.is_some_and(|main| main <= 1) {
                    Some(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.warning))
                            .child(t!("download.vanilla.optifineFabricWarn").to_string()),
                    )
                } else {
                    None
                })
                .into_any_element();
            let leading = img(Path::new(LOADER_ICONS[index]))
                .size(px(32.))
                .rounded(px(radius::XS))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
            let clear = selected.as_ref().map(|_| {
                div()
                    .id(SharedString::from(format!("vd-loader-clear-{index}")))
                    .size(px(24.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgba(self.palette.danger_bg)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.install.vd_loader_selected[index] = None;
                        cx.notify();
                    }))
                    .child(
                        Icon::new(IconName::X)
                            .size(px(12.))
                            .text_color(rgba(self.palette.text_tertiary)),
                    )
                    .into_any_element()
            });
            let body: AnyElement = if (expanded || closing) && has_versions {
                let rows = list
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .map(|(version_index, version)| {
                        let version = version.clone();
                        let is_selected =
                            self.install.vd_loader_selected[index] == Some(version_index);
                        self.hoverable(
                            SharedString::from(format!("vd-ver-{index}-{version_index}")),
                            HoverConfig::new()
                                .bg(
                                    if is_selected {
                                        self.palette.brand_bg
                                    } else {
                                        color::TRANSPARENT
                                    },
                                    self.palette.surface_hover,
                                )
                                .radius(radius::SM),
                            cx,
                        )
                        .flex()
                        .items_center()
                        .gap(px(spacing::N12))
                        .py(px(spacing::N8))
                        .px(px(spacing::N16))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.install.vd_loader_selected[index] = Some(version_index);
                            if index < 4 {
                                for other in 0..4 {
                                    if other != index {
                                        this.install.vd_loader_selected[other] = None;
                                    }
                                }
                            }
                            cx.notify();
                        }))
                        .child(
                            img(Path::new(LOADER_ICONS[index]))
                                .size(px(24.))
                                .rounded(px(radius::XS))
                                .object_fit(ObjectFit::Contain),
                        )
                        .child(
                            div()
                                .text_size(px(font::BASE))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgba(self.palette.text_primary))
                                .child(version),
                        )
                        .into_any_element()
                    })
                    .collect::<Vec<_>>();
                div().flex().flex_col().children(rows).into_any_element()
            } else {
                div().into_any_element()
            };
            cards.push(expandable_card(
                self,
                ExpandableCard {
                    id: SharedString::from(format!("vd-loader-{index}")),
                    title: name,
                    title_size: font::BASE,
                    subtitle: Some(subtitle_row),
                    count: None,
                    leading: Some(leading),
                    actions: clear,
                    expanded,
                    closing,
                    show_chevron: has_versions,
                    body,
                    body_id: SharedString::from(format!("vd-loader-body-{index}")),
                    max_body_height: Some(320.),
                    body_scrollable: true,
                },
                move |this, _, cx| {
                    if this.install.vd_loaders[index].is_none()
                        && !this.install.vd_loader_loading[index]
                    {
                        this.fetch_vd_loader(index, cx);
                    } else if this.install.vd_loaders[index]
                        .as_ref()
                        .is_some_and(|list| !list.is_empty())
                    {
                        this.install.vd_loader_expanded[index] =
                            !this.install.vd_loader_expanded[index];
                        cx.notify();
                    }
                },
                cx,
            ));
        }

        let error = self.install.vd_error.clone();
        let mut content = div()
            .w_full()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(header)
            .children(error.map(|error| {
                div()
                    .px(px(spacing::N12))
                    .py(px(spacing::N8))
                    .rounded(px(radius::SM))
                    .bg(rgba(self.palette.danger_bg))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.danger))
                    .child(format_error_text(&error))
            }))
            .child(div().flex().flex_col().gap(px(spacing::N8)).children(cards))
            .child(
                div().flex().justify_center().pt(px(spacing::N4)).child(
                    div()
                        .id("vd-install")
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(px(40.))
                        .px(px(40.))
                        .rounded(px(radius::LG))
                        .bg(rgba(self.palette.brand))
                        .opacity(if self.install.vd_install_busy {
                            0.6
                        } else {
                            1.0
                        })
                        .cursor_pointer()
                        .text_size(px(font::MD))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(self.palette.text_inverse))
                        .hover(|style| style.opacity(0.92))
                        .on_click(cx.listener(|this, _, _, cx| this.install_vanilla(cx)))
                        .child(if self.install.vd_install_busy {
                            t!("settings.loader.installingShort").to_string()
                        } else {
                            t!("download.vanilla.startDownload").to_string()
                        }),
                ),
            );
        let _ = &mut content;
        content.into_any_element()
    }
}
