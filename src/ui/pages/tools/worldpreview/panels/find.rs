use super::super::widgets::*;
use super::super::*;

impl Shell {
    pub(crate) fn world_find_panel(&self, open: bool, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.maps.world;
        let header = div()
            .id("world-find-toggle")
            .flex()
            .items_center()
            .gap(px(spacing::N6))
            .px(px(spacing::N10))
            .py(px(spacing::N6))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_find(cx)))
            .child(Icon::new(IconName::Search).size(px(size::ICON_SM)))
            .child(
                Text::new(t!("worldPreview.find").to_string())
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

        let overworld = state.dimension.is_empty();
        let mode_label = if state.find_mode == 1 {
            t!("worldPreview.findSlime").to_string()
        } else {
            t!("worldPreview.findBiome").to_string()
        };
        let mut mode_options = vec![(
            "biome".to_string(),
            t!("worldPreview.findBiome").to_string(),
        )];
        if overworld {
            mode_options.push((
                "slime".to_string(),
                t!("worldPreview.findSlime").to_string(),
            ));
        }
        let mode_select = controls::select_field(
            self,
            "world-find-mode",
            mode_label,
            mode_options,
            Rc::new(|index, this, cx| this.worldmap_set_find_mode(index, cx)),
            cx,
        );

        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N10))
            .p(px(spacing::N10))
            .pt(px(spacing::N2))
            .w_full()
            .child(field_labeled(
                t!("worldPreview.findType").to_string(),
                mode_select,
            ));
        if state.find_mode == 0 {
            let biome_options: Vec<(String, String)> = state
                .biomes
                .iter()
                .map(|biome| (biome.biome.clone(), biome_label(&biome.biome)))
                .collect();
            let biome_text = if state.biomes_loading {
                t!("worldPreview.scanning").to_string()
            } else {
                state
                    .biome_index
                    .and_then(|index| state.biomes.get(index))
                    .map(|biome| biome_label(&biome.biome))
                    .unwrap_or_else(|| t!("worldPreview.findBiome").to_string())
            };
            let biome_select = controls::select_field(
                self,
                "world-biome",
                biome_text,
                biome_options,
                Rc::new(|index, this, cx| this.worldmap_set_biome(index, cx)),
                cx,
            );
            body = body.child(field_labeled(
                t!("worldPreview.findBiome").to_string(),
                biome_select,
            ));
        }
        body = body.child(
            action_button(
                "world-find",
                Some(IconName::Search),
                if state.find_busy {
                    t!("worldPreview.finding").to_string()
                } else {
                    t!("worldPreview.findAction").to_string()
                },
                ButtonTone::Secondary,
                ButtonSize::Sm,
                state.root_path().is_none() || state.find_busy,
                cx,
            )
            .w_full()
            .on_click(cx.listener(|this, _, _, cx| this.worldmap_find(cx))),
        );
        if let Some(status) = &state.find_status {
            body = body.child(
                Text::new(status.clone())
                    .size(TextSize::Xxs)
                    .tone(TextTone::Warning),
            );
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
                    .motion_id("world-find-reveal")
                    .content(body),
            );
        div()
            .absolute()
            .left(px(spacing::N14))
            .bottom(px(spacing::N12))
            .w(relative(if open { 0.3 } else { 0.12 }))
            .min_w(px(if open { 220. } else { 90. }))
            .max_w(px(if open { 300. } else { 110. }))
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(card)
            .into_any_element()
    }
}
