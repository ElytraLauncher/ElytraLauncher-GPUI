use super::*;

impl Shell {
    pub(super) fn entity_entry(&self) -> Option<&'static NamedEntry> {
        self.tools
            .entity_id
            .and_then(|index| SUMMON_ENTITIES.get(index))
    }

    pub(super) fn entity_flag_values(&self) -> EntityFlags {
        EntityFlags {
            no_ai: self.tools.entity_flags[0],
            invulnerable: self.tools.entity_flags[1],
            silent: self.tools.entity_flags[2],
            persist: self.tools.entity_flags[3],
            glowing: self.tools.entity_flags[4],
            no_gravity: self.tools.entity_flags[5],
        }
    }

    pub(super) fn entity_villager_options(&self, cx: &Context<Self>) -> Option<VillagerOptions> {
        if self.entity_entry()?.id != "villager" {
            return None;
        }
        let profession = self
            .tools
            .entity_profession
            .and_then(|index| VILLAGER_PROFESSIONS.get(index))
            .map(|entry| entry.id.to_string())
            .unwrap_or_else(|| "none".to_string());
        let villager_type = self
            .tools
            .entity_vtype
            .and_then(|index| VILLAGER_TYPES.get(index))
            .map(|entry| entry.id.to_string())
            .unwrap_or_else(|| "plains".to_string());
        let level = self
            .tools
            .entity_level
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(2);
        Some(VillagerOptions {
            era_modern: self.tools.entity_era_modern,
            profession,
            villager_type,
            level,
            trades: self.tools.entity_trades.clone(),
        })
    }
}
