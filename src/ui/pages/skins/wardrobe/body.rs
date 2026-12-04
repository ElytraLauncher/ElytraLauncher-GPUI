use super::super::*;

const LOADING_MIN_H: f32 = 160.0;
const EMPTY_MIN_H: f32 = 120.0;
const ADD_SKIN_SIZE: f32 = 44.0;

impl Shell {
    pub(crate) fn studio_wardrobe_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let studio = &self.skin.studio;
        let premium = self.studio_premium();
        let mut seen = std::collections::HashSet::new();
        if !studio.official_skin.is_empty() {
            seen.insert(studio.official_skin.clone());
        }
        let local_entries: Vec<&elytra_domain::auth::skins::LocalSkinView> = studio
            .local
            .iter()
            .filter(|item| item.skin.is_empty() || seen.insert(item.skin.clone()))
            .collect();
        if studio.phase == StudioPhase::Loading && (studio.tab == 0 || premium) {
            let loading_label = if studio.tab == 0 {
                t!("skin.studio.loadingSkins").to_string()
            } else {
                t!("skin.studio.loadingCapes").to_string()
            };
            div()
                .flex_1()
                .w_full()
                .min_h(px(LOADING_MIN_H))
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
                            .size(px(ADD_SKIN_SIZE))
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
                    studio
                        .local_error
                        .clone()
                        .map(|error| Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)),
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
                    .min_h(px(EMPTY_MIN_H))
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
                    .children(
                        studio.capes_error.clone().map(|error| {
                            Text::new(error).tone(TextTone::Danger).size(TextSize::Sm)
                        }),
                    )
                    .into_any_element()
            }
        } else {
            div()
                .flex_1()
                .min_h(px(EMPTY_MIN_H))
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
        }
    }
}
