use super::*;
use crate::ui::ds::hover;

const DIR_INPUT_MAX_W: f32 = 300.0;
const HEADER_ICON_SIZE: f32 = 28.0;

impl Shell {
    pub(crate) fn vanilla_detail(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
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

        let header = Surface::card()
            .flex()
            .items_center()
            .gap(px(spacing::N12))
            .px(px(spacing::N16))
            .py(px(spacing::N10))
            .rounded(px(radius::MD))
            .child(
                IconButton::new("vd-back", IconName::ArrowLeft)
                    .size(32.)
                    .tooltip(t!("common.back"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        hover::reset_all(cx);
                        this.install.vd_selected = None;
                        cx.notify();
                    })),
            )
            .child(
                img(header_icon)
                    .size(px(HEADER_ICON_SIZE))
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
                        Text::new(id.clone())
                            .size(TextSize::Lg)
                            .weight(FontWeight::SEMIBOLD)
                            .tone(TextTone::Primary),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .max_w(px(DIR_INPUT_MAX_W))
                            .child(controls::text_field(self, &self.install.vd_dir_input)),
                    ),
            )
            .child(
                Text::new(t!("download.vanilla.directory", name = resolved_dir).to_string())
                    .size(TextSize::Xs)
                    .tone(TextTone::Tertiary)
                    .flex_none(),
            );

        let mut cards: Vec<AnyElement> = Vec::new();
        for (index, name) in ["Fabric", "Quilt", "Forge", "NeoForge", "OptiFine"]
            .iter()
            .enumerate()
        {
            if !self.install.loader_visible(index, main_loader) {
                continue;
            }
            let name = name.to_string();
            let list = self.install.vd_loaders[index].as_ref();
            let loading = self.install.vd_loader_loading[index];
            let failed = self.install.vd_loader_failed[index];
            let selected = self.install.vd_loader_selected[index]
                .and_then(|version_index| list.and_then(|list| list.get(version_index)).cloned());
            let has_versions = list.is_some_and(|list| !list.is_empty());
            let empty = list.is_some_and(|list| list.is_empty());
            if empty && selected.is_none() {
                continue;
            }
            let expanded = self.install.vd_loader_expanded[index];
            let closing = self.install.vd_loader_closing == Some(index);
            let subtitle = if failed {
                t!("download.vanilla.loaderFailed").to_string()
            } else if let Some(version) = &selected {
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
                .child(Text::new(subtitle).size(TextSize::Sm).tone(if failed {
                    TextTone::Danger
                } else {
                    TextTone::Tertiary
                }))
                .children(if index <= 1 {
                    Some(
                        Text::new(t!("download.vanilla.compatibilityUnconfirmed").to_string())
                            .size(TextSize::Xs)
                            .tone(TextTone::Warning),
                    )
                } else {
                    None
                })
                .children(if index == 4 && main_loader.is_some_and(|main| main <= 1) {
                    Some(
                        Text::new(t!("download.vanilla.optifineFabricWarn").to_string())
                            .size(TextSize::Xs)
                            .tone(TextTone::Warning),
                    )
                } else {
                    None
                })
                .into_any_element();
            let leading = img(LOADER_ICONS[index])
                .size(px(LOADER_ICON_SIZE))
                .rounded(px(radius::XS))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
            let clear = selected.as_ref().map(|_| {
                div()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        IconButton::new(
                            SharedString::from(format!("vd-loader-clear-{index}")),
                            IconName::X,
                        )
                        .size(24.)
                        .tooltip(t!("download.vanilla.remove"))
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.install.vd_loader_selected[index] = None;
                                if index == 0 {
                                    this.install.vd_fabric_api.reset_view();
                                }
                                this.update_vd_dir_name(window, cx);
                            },
                        )),
                    )
                    .into_any_element()
            });
            let refresh = failed.then(|| {
                div()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        IconButton::new(
                            SharedString::from(format!("vd-loader-refresh-{index}")),
                            IconName::RefreshCw,
                        )
                        .size(24.)
                        .tooltip(t!("common.action.refresh"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.fetch_vd_loader(index, cx);
                        })),
                    )
                    .into_any_element()
            });
            let actions = if failed { refresh } else { clear };
            let body: AnyElement = if (expanded || closing) && has_versions {
                let rows = list
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .map(|(version_index, version)| {
                        let version = version.clone();
                        let is_selected =
                            self.install.vd_loader_selected[index] == Some(version_index);
                        let row = selectable_card(
                            SharedString::from(format!("vd-ver-{index}-{version_index}")),
                            is_selected,
                            cx,
                        )
                        .border_0();
                        let row = if is_selected {
                            row
                        } else {
                            row.bg(rgba(color::TRANSPARENT))
                        };
                        row.flex()
                            .items_center()
                            .gap(px(spacing::N12))
                            .py(px(spacing::N8))
                            .px(px(spacing::N16))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.install.vd_loader_selected[index] = Some(version_index);
                                this.install.vd_loader_expanded[index] = false;
                                if index < 4 {
                                    for other in 0..4 {
                                        if other != index {
                                            this.install.vd_loader_selected[other] = None;
                                            this.install.vd_loader_expanded[other] = false;
                                        }
                                    }
                                    if !this.install.loader_visible(4, Some(index)) {
                                        this.install.vd_loader_selected[4] = None;
                                        this.install.vd_loader_expanded[4] = false;
                                    }
                                    if index == 0 {
                                        this.fetch_fabric_api(cx);
                                    } else {
                                        this.install.vd_fabric_api.reset_view();
                                    }
                                }
                                this.update_vd_dir_name(window, cx);
                            }))
                            .child(
                                img(LOADER_ICONS[index])
                                    .size(px(size::ICON_BOX_LG))
                                    .rounded(px(radius::XS))
                                    .object_fit(ObjectFit::Contain),
                            )
                            .child(
                                Text::new(version)
                                    .size(TextSize::Base)
                                    .weight(FontWeight::MEDIUM)
                                    .tone(TextTone::Primary),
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
                    actions,
                    expanded,
                    closing,
                    show_chevron: has_versions,
                    body,
                    body_id: SharedString::from(format!("vd-loader-body-{index}")),
                    max_body_height: Some(320.),
                    body_scrollable: true,
                    outer_scroll: Some(self.download.scroll.clone()),
                },
                move |this, _, cx| {
                    if this.install.vd_loaders[index]
                        .as_ref()
                        .is_some_and(|list| !list.is_empty())
                    {
                        this.install.vd_loader_expanded[index] =
                            !this.install.vd_loader_expanded[index];
                        cx.notify();
                    }
                },
                window,
                cx,
            ));
            if index == 0 && main_loader == Some(0) {
                cards.push(super::fabric_api::fabric_api_card(self, window, cx));
            }
        }
        let no_loaders = cards.is_empty();
        let body: AnyElement = if no_loaders {
            empty_state(
                self,
                EmptyState::page(t!("download.vanilla.noLoaderAvailable").to_string())
                    .icon(IconName::Puzzle)
                    .grow(),
            )
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .children(cards)
                .into_any_element()
        };
        div()
            .w_full()
            .min_w(px(0.))
            .min_h_full()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(header)
            .child(body)
            .into_any_element()
    }
}
