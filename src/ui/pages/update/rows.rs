use super::*;

const ASSETS_MAX_H: f32 = 264.0;

pub(crate) fn plan_body(
    shell: &Shell,
    plan: &LauncherUpdatePlan,
    state: &UpdateDownloadState,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let visible: Vec<&LauncherUpdateAsset> = if state.show_all_platforms {
        plan.assets.iter().collect()
    } else {
        plan.assets
            .iter()
            .filter(|asset| asset.platform == plan.platform)
            .collect()
    };
    let show_all = state.show_all_platforms;
    let toggle = controls::check_toggle(
        shell,
        SharedString::from("upd-show-all"),
        show_all,
        t!("settings.about.updateDialog.showAll").to_string(),
        cx,
    )
    .on_click(cx.listener(|this, _, _, cx| {
        let value = !this.update.download.show_all_platforms;
        this.set_show_all_update_platforms(value, cx);
    }));

    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(spacing::N10))
        .w_full()
        .min_w(px(0.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(spacing::N8))
                .child(toggle)
                .child(Tag::tone(visible.len().to_string(), TagTone::Neutral).tiny()),
        );

    if visible.is_empty() {
        body = body.child(
            div()
                .py(px(spacing::N18))
                .text_align(TextAlign::Center)
                .child(
                    Text::new(t!("settings.about.updateDialog.noAssets").to_string())
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Sm),
                ),
        );
    } else {
        let rows: Vec<AnyElement> = visible
            .iter()
            .enumerate()
            .map(|(index, asset)| asset_row(shell, plan, state, asset, index, cx))
            .collect();
        body = body.child(
            div()
                .id("upd-assets")
                .flex()
                .flex_col()
                .gap(px(spacing::N6))
                .max_h(px(ASSETS_MAX_H))
                .overflow_y_scrollbar()
                .children(rows),
        );
    }

    body = body.child(download_dir_row(shell, plan, cx));

    if let Some(task) = state.task.as_ref() {
        body = body.child(progress_box(shell, task, cx));
    }
    body.into_any_element()
}

pub(crate) fn asset_row(
    _shell: &Shell,
    plan: &LauncherUpdatePlan,
    state: &UpdateDownloadState,
    asset: &LauncherUpdateAsset,
    index: usize,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let selected = asset.url == state.selected_url;
    let url = asset.url.clone();
    let current_platform = asset.platform == plan.platform;
    let platform_label = if current_platform {
        t!("settings.about.updateDialog.currentPlatform").to_string()
    } else {
        platform_label(&asset.platform)
    };
    let row = selectable_card(format!("upd-asset-{index}"), selected, cx)
        .flex()
        .items_start()
        .gap(px(spacing::N10))
        .p(px(spacing::N10))
        .px(px(spacing::N12))
        .rounded(px(radius::MD))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.select_update_asset(url.clone(), cx);
        }))
        .child(marker(selected, size::ICON_MD, MarkerStyle::Radio, cx))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .gap(px(spacing::N4))
                .child(
                    Text::new(asset.name.clone())
                        .tone(TextTone::Primary)
                        .size(TextSize::Sm)
                        .truncate(),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N6))
                        .child(if current_platform {
                            Tag::brand(platform_label).tiny()
                        } else {
                            Tag::tone(platform_label, TagTone::Neutral).tiny()
                        })
                        .child(
                            Text::new(format!(
                                "{} · {}",
                                arch_label(&asset.arch),
                                kind_label(&asset.kind)
                            ))
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_end()
                .gap(px(spacing::N4))
                .flex_none()
                .child(
                    Text::new(if asset.size > 0 {
                        fmt_size(asset.size)
                    } else {
                        "—".to_string()
                    })
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs),
                )
                .children(asset.recommended.then(|| {
                    Tag::tone(
                        t!("settings.about.updateDialog.recommended").to_string(),
                        TagTone::Success,
                    )
                    .tiny()
                })),
        );
    row.into_any_element()
}

pub(crate) fn download_dir_row(
    _shell: &Shell,
    plan: &LauncherUpdatePlan,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let is_default = plan.download_dir == plan.default_download_dir;
    div()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .w_full()
        .min_w(px(0.))
        .child(
            Icon::new(IconName::FolderOpen)
                .size(px(size::ICON_SM))
                .tone(TextTone::Tertiary),
        )
        .child(
            Text::new(t!("settings.about.updateDialog.downloadDir").to_string())
                .tone(TextTone::Secondary)
                .size(TextSize::Sm)
                .flex_none(),
        )
        .child(
            Text::new(plan.download_dir.clone())
                .tone(TextTone::Primary)
                .size(TextSize::Sm)
                .flex_1()
                .min_w(px(0.))
                .truncate(),
        )
        .children(is_default.then(|| {
            Tag::tone(
                t!("settings.about.updateDialog.defaultDir").to_string(),
                TagTone::Neutral,
            )
            .tiny()
        }))
        .child(
            button_sized(
                "upd-dir-change",
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .child(t!("settings.about.updateDialog.changeDir").to_string())
            .activate(cx, |this, window, cx| {
                this.pick_update_download_dir(window, cx);
            }),
        )
        .children((!is_default).then(|| {
            button_sized(
                "upd-dir-reset",
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .child(t!("settings.about.updateDialog.resetDir").to_string())
            .activate(cx, |this, _, cx| this.reset_update_download_dir(cx))
        }))
        .into_any_element()
}
