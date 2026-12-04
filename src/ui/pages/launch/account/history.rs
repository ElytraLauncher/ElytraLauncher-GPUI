use super::*;

impl Shell {
    pub(crate) fn offline_history(&self, cx: &Context<Self>) -> AnyElement {
        let open = self.accounts.offline_open;
        let accounts: Vec<String> = self.accounts.offline.iter().rev().cloned().collect();
        let rows: Vec<AnyElement> = if accounts.is_empty() {
            vec![
                Text::new(t!("launch.auth.noOfflineNames").to_string())
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Sm)
                    .px(px(spacing::N10))
                    .py(px(spacing::N7))
                    .into_any_element(),
            ]
        } else {
            accounts
                .into_iter()
                .take(6)
                .map(|name| {
                    let target = name.clone();
                    let upsert_name = name.clone();
                    let head = self.accounts.offline_heads.get(&name).cloned();
                    hover_row(SharedString::from(format!("hist-{name}")), cx)
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .px(px(spacing::N10))
                        .py(px(spacing::N7))
                        .cursor_pointer()
                        .child(if let Some(head) = head {
                            img(ImageSource::Render(head))
                                .size(px(size::ICON_BOX))
                                .rounded(px(radius::XS))
                                .into_any_element()
                        } else {
                            Surface::muted()
                                .size(px(size::ICON_BOX))
                                .border_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(radius::XS))
                                .child(
                                    Icon::new(IconName::UserRound)
                                        .size(px(size::ICON_SM))
                                        .text_color(rgba(Tone::Neutral.color(cx))),
                                )
                                .into_any_element()
                        })
                        .child(
                            Text::new(name.clone())
                                .tone(TextTone::Primary)
                                .size(TextSize::Base)
                                .flex_1(),
                        )
                        .child(
                            icon_action(
                                self,
                                SharedString::from(format!("hist-del-{name}")),
                                IconName::X,
                                IconActionTone::Danger,
                                size::ICON_BOX,
                                cx,
                            )
                            .tip(t!("launch.auth.removeUsername"))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    let _ = elytra_domain::auth::offline::remove(&target);
                                    this.accounts.offline.retain(|n| n != &target);
                                    cx.notify();
                                },
                            )),
                        )
                        .on_click(cx.listener(move |this, _, window, cx| {
                            let _ = elytra_domain::auth::offline::save(&name);
                            this.accounts.offline_input.update(cx, |state, cx| {
                                state.set_value(name.clone(), window, cx);
                            });
                            this.accounts.offline.retain(|n| n != &upsert_name);
                            this.accounts.offline.push(upsert_name.clone());
                            this.accounts.offline_avatar = this
                                .accounts
                                .offline_heads
                                .get(&upsert_name)
                                .cloned()
                                .or_else(|| offline_head(&upsert_name));
                            this.accounts.offline_avatar_name = upsert_name.clone();
                            this.close_offline(cx);
                            cx.notify();
                        }))
                        .into_any_element()
                })
                .collect()
        };

        let shell = cx.entity();
        let chevron = {
            let chevron = Icon::new(IconName::ChevronDown).size(px(size::ICON_SM));
            let key = self.theme.chevron_key;
            if key == 0 {
                chevron.into_any_element()
            } else {
                let open = self.accounts.offline_open;
                chevron
                    .with_animation(
                        SharedString::from(format!("chevron-{key}")),
                        Animation::new(motion::FAST),
                        move |icon, delta| {
                            let angle = if open {
                                std::f32::consts::PI * delta
                            } else {
                                std::f32::consts::PI * (1.0 - delta)
                            };
                            icon.rotate(radians(angle))
                        },
                    )
                    .into_any_element()
            }
        };
        let trigger = hover::root(
            "offline-history",
            HoverStyle::icon_neutral(self.accounts.offline_open, cx),
            cx,
        )
        .tip(t!("launch.auth.history"))
        .flex()
        .items_center()
        .justify_center()
        .size(px(size::ICON_BOX_MD))
        .flex_none()
        .rounded(px(radius::SM))
        .cursor_pointer()
        .child(
            div()
                .size(px(size::ICON_BOX))
                .flex()
                .items_center()
                .justify_center()
                .child(chevron),
        )
        .into_any_element();
        AnimatedPopover::new(SharedString::from("offline-history-pop"), trigger)
            .anchor(Anchor::TopRight)
            .offset(px(spacing::N4))
            .open(open)
            .on_open_change(move |open, _, cx| {
                shell.update(cx, |this, cx| {
                    if open {
                        this.close_all_transient_popups(cx);
                        this.accounts.offline_open = true;
                        this.theme.chevron_key += 1;
                        this.ensure_offline_heads(cx);
                    } else {
                        this.close_offline(cx);
                    }
                    cx.notify();
                });
            })
            .content(move |_, _cx| {
                PopoverPanel::new("offline-history-panel", PanelSize::Md)
                    .max_height(320.)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N2))
                            .p(px(spacing::N2))
                            .children(rows),
                    )
                    .into_any_element()
            })
            .into_any_element()
    }
}
