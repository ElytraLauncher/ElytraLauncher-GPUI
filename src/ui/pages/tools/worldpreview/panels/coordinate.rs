use super::super::*;

const CARD_MIN_W: f32 = 280.0;
const CARD_MAX_W: f32 = 600.0;

impl Shell {
    pub(crate) fn world_coordinate_panel(&self, open: bool, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.maps.world;
        let hover = state.hover.as_ref();
        let coords = match hover {
            Some(hover) => format!("X: {}, Z: {}", hover.x, hover.z),
            None => "X: —, Z: —".to_string(),
        };
        let compact = match hover {
            Some(hover) => format!("({}, {})", hover.x, hover.z),
            None => t!("worldPreview.coordinates").to_string(),
        };
        let biome = match hover {
            Some(hover) if hover.pending => t!("worldPreview.loadingBiome").to_string(),
            Some(hover) => hover
                .biome
                .as_deref()
                .map(biome_label)
                .unwrap_or_else(|| t!("worldPreview.unknownBiome").to_string()),
            None => t!("worldPreview.noBiome").to_string(),
        };

        let mut card = Surface::card()
            .flex()
            .flex_col()
            .max_w(px(CARD_MAX_W))
            .shadow_md();
        if open {
            card = card.min_w(px(CARD_MIN_W));
        }

        let main: AnyElement = if !open {
            div()
                .id("world-coord-expand")
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .px(px(spacing::N10))
                .py(px(spacing::N6))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_coord(cx)))
                .child(Icon::new(IconName::MapPin).size(px(size::ICON_SM)))
                .child(
                    Text::new(compact)
                        .size(TextSize::Xs)
                        .tone(TextTone::Secondary),
                )
                .into_any_element()
        } else {
            let copy = icon_action(
                self,
                "world-copy-coords",
                IconName::Copy,
                IconActionTone::Neutral,
                size::ICON_BOX,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.worldmap_copy_coords(cx)));
            let collapse = icon_action(
                self,
                "world-coord-collapse",
                IconName::ChevronDown,
                IconActionTone::Neutral,
                size::ICON_BOX,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_coord(cx)));
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .px(px(spacing::N12))
                .py(px(spacing::N6))
                .child(
                    Text::new(coords)
                        .flex_1()
                        .font_family("Consolas")
                        .size(TextSize::Sm)
                        .tone(TextTone::Primary),
                )
                .child(copy)
                .child(collapse)
                .into_any_element()
        };
        let biome_row = Text::new(biome)
            .px(px(spacing::N12))
            .pb(px(spacing::N6))
            .size(TextSize::Xxs)
            .tone(TextTone::Tertiary);
        let card = card.child(main).child(
            Collapsible::new()
                .open(open)
                .motion_id("world-coord-reveal")
                .content(biome_row),
        );

        div()
            .absolute()
            .bottom(px(spacing::N12))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(
                div()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(card),
            )
            .into_any_element()
    }
}
