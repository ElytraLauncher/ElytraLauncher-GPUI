use super::*;

pub(super) fn fabric_api_card(
    shell: &Shell,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let state = &shell.install.vd_fabric_api;
    let versions = state.versions.as_deref().unwrap_or_default();
    let selected = state.selected.and_then(|index| versions.get(index));
    let has_versions = !versions.is_empty();
    let failed = state.failed;
    let loading = state.loading;
    let expanded = state.expanded;
    let subtitle = if failed {
        t!("download.vanilla.loaderFailed").to_string()
    } else if let Some(api) = selected {
        format!("{} {}", t!("download.vanilla.fabricApi"), api.version)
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
        .into_any_element();
    let leading = img(LOADER_ICONS[0])
        .size(px(LOADER_ICON_SIZE))
        .rounded(px(radius::XS))
        .object_fit(ObjectFit::Contain)
        .into_any_element();

    let actions = if failed {
        Some(
            div()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    IconButton::new("vd-fabric-api-refresh", IconName::RefreshCw)
                        .size(24.)
                        .tooltip(t!("common.action.refresh"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.fetch_fabric_api(cx);
                        })),
                )
                .into_any_element(),
        )
    } else {
        selected.map(|_| {
            div()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    IconButton::new("vd-fabric-api-clear", IconName::X)
                        .size(24.)
                        .tooltip(t!("download.vanilla.remove"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.clear_fabric_api(cx);
                        })),
                )
                .into_any_element()
        })
    };

    let body: AnyElement = if expanded && has_versions {
        let rows = versions
            .iter()
            .enumerate()
            .map(|(index, api)| {
                let is_selected = state.selected == Some(index);
                let row = selectable_card(
                    SharedString::from(format!("vd-fabric-api-{index}")),
                    is_selected,
                    cx,
                )
                .border_0()
                .flex()
                .items_center()
                .gap(px(spacing::N12))
                .py(px(spacing::N8))
                .px(px(spacing::N16))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_fabric_api(index, cx);
                }))
                .child(
                    img(LOADER_ICONS[0])
                        .size(px(size::ICON_BOX_LG))
                        .rounded(px(radius::XS))
                        .object_fit(ObjectFit::Contain),
                )
                .child(
                    Text::new(api.version.clone())
                        .size(TextSize::Base)
                        .weight(FontWeight::MEDIUM)
                        .tone(TextTone::Primary),
                );
                row.into_any_element()
            })
            .collect::<Vec<_>>();
        div().flex().flex_col().children(rows).into_any_element()
    } else {
        div().into_any_element()
    };

    expandable_card(
        shell,
        ExpandableCard {
            id: SharedString::from("vd-fabric-api"),
            title: t!("download.vanilla.fabricApi").to_string(),
            title_size: font::BASE,
            subtitle: Some(subtitle_row),
            count: None,
            leading: Some(leading),
            actions,
            expanded,
            closing: false,
            show_chevron: has_versions,
            body,
            body_id: SharedString::from("vd-fabric-api-body"),
            max_body_height: Some(240.),
            body_scrollable: true,
            outer_scroll: Some(shell.download.scroll.clone()),
        },
        move |this, _, cx| {
            if has_versions {
                this.toggle_fabric_api(cx);
            } else if !loading && !failed {
                this.fetch_fabric_api(cx);
            }
        },
        window,
        cx,
    )
}
