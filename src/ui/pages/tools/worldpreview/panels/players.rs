use super::super::*;

const LIST_MAX_H: f32 = 280.0;

impl Shell {
    pub(crate) fn world_players_panel(&self, open: bool, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.maps.world;
        let header = div()
            .id("world-players-toggle")
            .flex()
            .items_center()
            .gap(px(spacing::N6))
            .px(px(spacing::N10))
            .py(px(spacing::N6))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_players(cx)))
            .child(Icon::new(IconName::Users).size(px(size::ICON_SM)))
            .child(
                Text::new(t!("worldPreview.players").to_string())
                    .size(TextSize::Sm)
                    .weight(FontWeight::SEMIBOLD)
                    .tone(TextTone::Secondary),
            )
            .child(
                Icon::new(if open {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronUp
                })
                .size(px(size::ICON_XS)),
            );
        let query = state
            .player_search
            .read(cx)
            .value()
            .to_string()
            .to_lowercase();
        let filtered: Vec<_> = state
            .players
            .iter()
            .filter(|player| {
                query.is_empty()
                    || player.name.to_lowercase().contains(&query)
                    || player.uuid.to_lowercase().contains(&query)
            })
            .collect();
        let mut body = div()
            .id("world-players-body")
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .pt(px(spacing::N2))
            .w_full()
            .max_h(px(LIST_MAX_H))
            .overflow_y_scroll()
            .child(controls::text_field(self, &state.player_search))
            .child(
                Text::new(format!(
                    "{} / {}",
                    state.selected_players.len(),
                    state.players.len()
                ))
                .size(TextSize::Xxs)
                .tone(TextTone::Tertiary),
            );
        if state.players_loading {
            body = body.child(
                Text::new(t!("worldPreview.playersLoading").to_string())
                    .size(TextSize::Xs)
                    .tone(TextTone::Tertiary),
            );
        } else if state.players.is_empty() {
            body = body.child(
                Text::new(t!("worldPreview.playersEmpty").to_string())
                    .size(TextSize::Xs)
                    .tone(TextTone::Tertiary),
            );
        } else if filtered.is_empty() {
            body = body.child(
                Text::new(t!("worldPreview.playerSearchEmpty").to_string())
                    .size(TextSize::Xs)
                    .tone(TextTone::Tertiary),
            );
        } else {
            let mut list = div().flex().flex_col().gap(px(spacing::N2));
            for player in filtered {
                let checked = state.selected_players.contains(&player.uuid);
                let uuid = player.uuid.clone();
                let label = format!(
                    "{}  ·  {}  ({}, {})",
                    player.name,
                    state.dimension_label(&player.dimension),
                    player.x.round() as i32,
                    player.z.round() as i32
                );
                list = list.child(
                    controls::check_toggle(
                        self,
                        SharedString::from(format!("world-player-{}", player.uuid)),
                        checked,
                        label,
                        cx,
                    )
                    .w_full()
                    .text_size(px(font::XS))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.worldmap_toggle_player(uuid.clone(), cx)
                    })),
                );
            }
            body = body.child(list);
        }

        let card = Surface::card()
            .flex()
            .flex_col()
            .w_full()
            .shadow_md()
            .overflow_hidden()
            .child(header)
            .child(
                Collapsible::new()
                    .open(open)
                    .motion_id("world-players-reveal")
                    .content(body),
            );
        div()
            .absolute()
            .right(px(spacing::N14))
            .bottom(px(spacing::N12))
            .w(relative(if open { 0.3 } else { 0.14 }))
            .min_w(px(if open { 220. } else { 122. }))
            .max_w(px(if open { 300. } else { 140. }))
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(card)
            .into_any_element()
    }
}
