use super::*;

impl Shell {
    pub(crate) fn vanilla_list(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.install.vanilla_loading {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .child(loading_line(self, t!("community.loading").to_string()))
                .into_any_element();
        }
        if let Some(error) = self.install.vanilla_error.clone() {
            return error_state(self, format_error_full(&error));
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

        let latest_card = Surface::card()
            .flex()
            .flex_col()
            .w_full()
            .rounded(px(radius::LG))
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
            let expanded = self.download.expanded[index];
            let closing = self.download.closing == Some(index);
            let body: AnyElement = if expanded || closing {
                if versions.is_empty() {
                    div()
                        .px(px(spacing::N16))
                        .py(px(spacing::N12))
                        .child(empty_hint(self, t!("download.vanilla.empty").to_string()))
                        .into_any_element()
                } else {
                    let total = versions.len();
                    let visible_height = (total as f32 * 54.0).min(360.0);
                    let limit = self.download.visible[index].min(total);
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
                            if this.download.visible[index] < total {
                                this.download.visible[index] =
                                    (this.download.visible[index] + 80).min(total);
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
                    outer_scroll: None,
                },
                move |this, _, cx| {
                    if this.download.expanded[index] {
                        this.download.expanded[index] = false;
                        this.download.closing = Some(index);
                        cx.spawn(async move |this, cx| {
                            cx.background_executor()
                                .timer(std::time::Duration::from_millis(160))
                                .await;
                            this.update(cx, |this, cx| {
                                if this.download.closing == Some(index) {
                                    this.download.closing = None;
                                    cx.notify();
                                }
                            })
                            .ok();
                        })
                        .detach();
                    } else {
                        this.download.expanded[index] = true;
                        this.download.closing = None;
                    }
                    cx.notify();
                },
                window,
                cx,
            ));
        }
        cards.into_any_element()
    }
}
