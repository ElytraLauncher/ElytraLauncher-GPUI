use super::*;

impl Shell {
    pub(super) fn give_editor_inner(
        &self,
        item_id: &str,
        version: &str,
        cx: &Context<Self>,
    ) -> String {
        if item_id == "firework_rocket" || item_id == "firework_star" {
            let flight = self
                .tools
                .give_firework_flight
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(2);
            return firework::raw_inner(
                item_id,
                flight,
                &self.tools.give_firework_explosions,
                version,
            );
        }
        if matches!(
            item_id,
            "potion" | "splash_potion" | "lingering_potion" | "tipped_arrow"
        ) {
            let custom_color = if self.tools.give_potion_custom {
                let hex = self.tools.give_potion_color.read(cx).value().to_string();
                potion::parse_rgb(&hex)
            } else {
                None
            };
            return potion::raw_inner(
                &self.tools.give_potion_base,
                &self.tools.give_potion_effects,
                custom_color,
                version,
            );
        }
        String::new()
    }

    pub(super) fn give_editor_section(
        &self,
        item_id: &str,
        version: &str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if item_id == "firework_rocket" || item_id == "firework_star" {
            Some(self.give_firework_editor(item_id, cx))
        } else if matches!(
            item_id,
            "potion" | "splash_potion" | "lingering_potion" | "tipped_arrow"
        ) {
            Some(self.give_potion_editor(version, cx))
        } else {
            None
        }
    }
}
