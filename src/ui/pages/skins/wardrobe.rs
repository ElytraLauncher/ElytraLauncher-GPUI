use super::*;

impl Shell {
    pub(crate) fn studio_wardrobe(&self, cx: &mut Context<Self>) -> AnyElement {
        let studio = &self.skin.studio;
        let premium = self.studio_premium();

        let tab =
            |index: usize, icon: IconName, label: String, active: bool, cx: &mut Context<Self>| {
                selectable_card(format!("studio-tab-{index}"), active, cx)
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .px(px(spacing::N12))
                    .py(px(spacing::N5))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.skin.studio.tab = index;
                        cx.notify();
                    }))
                    .child(
                        Icon::new(icon)
                            .size(px(size::ICON_SM))
                            .text_color(rgba(if active {
                                Tone::Brand.color(cx)
                            } else {
                                Tone::Neutral.color(cx)
                            })),
                    )
                    .child(
                        Text::new(label)
                            .tone(if active {
                                TextTone::Brand
                            } else {
                                TextTone::Secondary
                            })
                            .size(TextSize::Base)
                            .weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            }),
                    )
            };
        let tabs = Surface::muted()
            .flex()
            .items_center()
            .gap(px(spacing::N2))
            .p(px(spacing::N2))
            .rounded(px(radius::SM))
            .child(tab(
                0,
                IconName::Shirt,
                t!("skin.studio.tabSkins").to_string(),
                studio.tab == 0,
                cx,
            ))
            .child(tab(
                1,
                IconName::Wind,
                t!("skin.studio.tabCapes").to_string(),
                studio.tab == 1,
                cx,
            ));

        let mut seen = std::collections::HashSet::new();
        if !studio.official_skin.is_empty() {
            seen.insert(studio.official_skin.clone());
        }
        let local_entries: Vec<&elytra_domain::auth::skins::LocalSkinView> = studio
            .local
            .iter()
            .filter(|item| item.skin.is_empty() || seen.insert(item.skin.clone()))
            .collect();
        let count = local_entries.len();
        let right_label = if studio.tab == 0 {
            (count > 0).then(|| t!("skin.studio.favorites", count = count.to_string()).to_string())
        } else if premium && !studio.capes.is_empty() {
            Some(
                if studio.capes.iter().any(|cape| cape.active) {
                    t!("skin.studio.equipped")
                } else {
                    t!("skin.studio.notEquipped")
                }
                .to_string(),
            )
        } else {
            None
        };
        let header =
            div()
                .flex_none()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(spacing::N12))
                        .px(px(spacing::N16))
                        .py(px(spacing::N9))
                        .child(tabs)
                        .children(right_label.map(|label| {
                            Text::new(label).tone(TextTone::Tertiary).size(TextSize::Sm)
                        })),
                )
                .child(Divider::horizontal());

        let body: AnyElement =
            if studio.phase == StudioPhase::Loading && (studio.tab == 0 || premium) {
                let loading_label = if studio.tab == 0 {
                    t!("skin.studio.loadingSkins").to_string()
                } else {
                    t!("skin.studio.loadingCapes").to_string()
                };
                div()
                    .flex_1()
                    .w_full()
                    .min_h(px(160.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(loading_line(self, loading_label))
                    .into_any_element()
            } else if studio.tab == 0 {
                let mut cards: Vec<AnyElement> = Vec::new();
                let selected_key = match &studio.selected {
                    StudioSelection::Official => "official".to_string(),
                    StudioSelection::Local(id) => {
                        if local_entries.iter().any(|item| &item.id == id) {
                            id.clone()
                        } else {
                            "official".to_string()
                        }
                    }
                };
                if !studio.official_skin.is_empty() {
                    cards.push(self.studio_skin_card(
                        "official",
                        &studio.official_skin,
                        studio.official_model.eq_ignore_ascii_case("slim"),
                        None,
                        selected_key == "official",
                        cx,
                    ));
                }
                for item in &local_entries {
                    let slim = item.variant.eq_ignore_ascii_case("SLIM");
                    cards.push(self.studio_skin_card(
                        &item.id,
                        &item.skin,
                        slim,
                        Some(item.id.clone()),
                        selected_key == item.id,
                        cx,
                    ));
                }
                cards.push(
                    interactive_card("studio-upload-card", cx)
                        .w_full()
                        .h(px(STUDIO_CARD_H))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(spacing::N8))
                        .rounded(px(radius::MD))
                        .border_dashed()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.studio_pick_skin(cx)))
                        .child(
                            Surface::outline()
                                .size(px(44.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(radius::FULL))
                                .border_dashed()
                                .child(Icon::new(IconName::Plus).size(px(size::ICON_BOX))),
                        )
                        .child(
                            Text::new(t!("skin.studio.uploadLocal").to_string())
                                .tone(TextTone::Secondary)
                                .size(TextSize::Sm),
                        )
                        .into_any_element(),
                );
                let grid = div()
                    .id("studio-skin-grid")
                    .grid()
                    .grid_cols(3)
                    .gap(px(spacing::N12))
                    .max_h(px(STUDIO_CARD_H * 2.0 + spacing::N12))
                    .overflow_y_scrollbar()
                    .children(cards);
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .p(px(spacing::N16))
                    .pt(px(spacing::N14))
                    .pb(px(spacing::N18))
                    .child(grid)
                    .children(
                        studio.local_error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        }),
                    )
                    .into_any_element()
            } else if premium {
                let cape_label = |cape: &StudioCape| {
                    if cape.alias.is_empty() {
                        cape.id.chars().take(8).collect::<String>()
                    } else {
                        cape.alias.clone()
                    }
                };
                let mut cards: Vec<AnyElement> = Vec::new();
                cards.push(self.studio_cape_card(
                    "",
                    t!("skin.studio.noCape").to_string(),
                    None,
                    studio.selected_cape.is_empty(),
                    cx,
                ));
                for cape in &studio.capes {
                    cards.push(self.studio_cape_card(
                        &cape.id,
                        cape_label(cape),
                        cape.thumb.clone(),
                        studio.selected_cape == cape.id,
                        cx,
                    ));
                }
                if studio.capes.is_empty() {
                    div()
                        .flex_1()
                        .min_h(px(120.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .p(px(spacing::N20))
                        .child(empty_state(
                            self,
                            EmptyState::panel(t!("skin.studio.noCapes").to_string(), 120.0)
                                .icon(IconName::Wind)
                                .hint(t!("skin.studio.capePremiumHint").to_string()),
                        ))
                        .into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N8))
                        .p(px(spacing::N16))
                        .pt(px(spacing::N14))
                        .pb(px(spacing::N18))
                        .child(
                            div()
                                .grid()
                                .grid_cols(4)
                                .gap(px(spacing::N12))
                                .children(cards),
                        )
                        .children(studio.capes_error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        }))
                        .into_any_element()
                }
            } else {
                div()
                    .flex_1()
                    .min_h(px(120.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(spacing::N20))
                    .child(empty_state(
                        self,
                        EmptyState::panel(t!("skin.studio.capePremiumRequired").to_string(), 120.0)
                            .icon(IconName::Wind)
                            .hint(t!("skin.studio.capePremiumHint").to_string()),
                    ))
                    .into_any_element()
            };

        let footer = (!premium
            || studio.official_error.is_some()
            || studio.error.is_some()
            || studio.capes_error.is_some()
            || studio.local_error.is_some())
        .then(|| {
            div()
                .flex_none()
                .flex()
                .flex_col()
                .child(Divider::horizontal())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N6))
                        .px(px(spacing::N16))
                        .pt(px(spacing::N10))
                        .pb(px(spacing::N12))
                        .children((!premium).then(|| {
                            Text::new(t!("skin.studio.footerHint").to_string())
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Sm)
                        }))
                        .children(studio.official_error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        }))
                        .children(studio.capes_error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        }))
                        .children(studio.local_error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        }))
                        .children(studio.error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        })),
                )
        });

        div()
            .flex_1()
            .min_w(px(0.0))
            .h_full()
            .min_h_0()
            .flex()
            .flex_col()
            .child(header)
            .child(transition::switch_in(
                SharedString::from(format!("skin-studio-tab-{}", studio.tab)),
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .child(body),
            ))
            .children(footer)
            .into_any_element()
    }

    fn studio_skin_card(
        &self,
        key: &str,
        skin: &str,
        slim: bool,
        local_id: Option<String>,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let hover_id = SharedString::from(format!("studio-card-{key}"));
        let (hovered, _) = hover::status(hover_id.clone(), cx);
        let thumb_key = self.skin.studio.thumb_key(skin, slim);
        let thumb = self.skin.studio.thumbnails.get(&thumb_key).cloned();
        let fallback = (!skin.is_empty()).then(|| head_from_base64(skin)).flatten();
        let mut visual = if selected {
            Surface::featured_card()
        } else {
            Surface::card()
        };
        visual = visual
            .w_full()
            .h(px(STUDIO_CARD_H))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(spacing::N7))
            .p(px(spacing::N10))
            .rounded(px(radius::MD))
            .overflow_hidden();
        let thumb_area = div()
            .flex_1()
            .w_full()
            .min_h(px(120.0))
            .flex()
            .items_center()
            .justify_center()
            .child(if let Some(thumb) = thumb {
                img(ImageSource::Render(thumb))
                    .max_w_full()
                    .max_h_full()
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else if let Some(fallback) = fallback {
                img(ImageSource::Render(fallback))
                    .size(px(96.0))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else {
                Icon::new(IconName::Shirt)
                    .size(px(size::ICON_2XL))
                    .text_color(rgba(Tone::Neutral.color(cx)))
                    .into_any_element()
            });
        let model_label = t!(if slim {
            "skin.studio.model.slim"
        } else {
            "skin.studio.model.classic"
        })
        .to_string();
        visual = visual.child(thumb_area).child(
            div()
                .absolute()
                .top(px(spacing::N5))
                .left(px(spacing::N5))
                .child(if slim {
                    Tag::brand(model_label)
                } else {
                    Tag::tone(model_label, TagTone::Neutral)
                }),
        );
        let mut card = hover::root(hover_id, HoverStyle::row(cx), cx)
            .w_full()
            .h(px(STUDIO_CARD_H))
            .cursor_pointer()
            .child(visual);
        if let Some(id) = &local_id
            && hovered
        {
            let id = id.clone();
            card = card.child(
                div()
                    .absolute()
                    .top(px(spacing::N4))
                    .right(px(spacing::N4))
                    .child(
                        icon_action(
                            self,
                            SharedString::from(format!("studio-card-del-{id}")),
                            IconName::X,
                            IconActionTone::Danger,
                            20.0,
                            cx,
                        )
                        .tip(t!("skin.studio.deleteTooltip"))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.studio_delete_local(id.clone(), cx);
                        })),
                    ),
            );
        }
        let selection = match &local_id {
            Some(id) => StudioSelection::Local(id.clone()),
            None => StudioSelection::Official,
        };
        card.on_click(cx.listener(move |this, _, _, cx| {
            this.select_studio_skin(selection.clone(), cx);
        }))
        .into_any_element()
    }

    fn studio_cape_card(
        &self,
        id: &str,
        label: String,
        thumb: Option<Arc<RenderImage>>,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let card_id = SharedString::from(format!("studio-cape-{id}"));
        let id_owned = id.to_string();
        let card = selectable_card(card_id, selected, cx)
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(spacing::N7))
            .p(px(spacing::N10))
            .rounded(px(radius::MD))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.studio_use_cape(id_owned.clone(), cx);
            }))
            .child(
                div()
                    .h(px(64.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(if let Some(thumb) = thumb {
                        img(ImageSource::Render(thumb))
                            .h(px(64.0))
                            .w(px(40.0))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    } else if id.is_empty() {
                        Icon::new(IconName::X)
                            .size(px(18.0))
                            .text_color(rgba(Tone::Neutral.color(cx)))
                            .into_any_element()
                    } else {
                        Icon::new(IconName::Wind)
                            .size(px(size::ICON_XL))
                            .text_color(rgba(Tone::Neutral.color(cx)))
                            .into_any_element()
                    }),
            )
            .child(
                Text::new(label)
                    .tone(if selected {
                        TextTone::Brand
                    } else {
                        TextTone::Secondary
                    })
                    .size(TextSize::Sm)
                    .weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .max_w_full()
                    .truncate(),
            );
        card.into_any_element()
    }
}
