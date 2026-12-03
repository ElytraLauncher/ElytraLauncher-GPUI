//! 药水 NBT/组件片段：基础药水、自定义效果与液体颜色，供物品 NBT 生成器引用。

use crate::mc::command_data;
use crate::mc::give::{is_modern, localized, max_version};

pub use crate::mc::potion_data::{BASES, EFFECTS, PotionBase, PotionEffect};

#[derive(Clone, Debug)]
pub struct PotionEffectInput {
    pub id: String,
    pub amplifier: u32,
    /// 时长（tick）。
    pub duration: u32,
}

pub fn base_name(id: &str) -> String {
    BASES
        .iter()
        .find(|base| base.id == id)
        .map(|base| localized(base.name, base.name_en).to_string())
        .unwrap_or_else(|| id.to_string())
}

pub fn effect_name(id: &str) -> String {
    command_data::POTION_EFFECTS
        .iter()
        .find(|effect| effect.id == id)
        .map(|effect| localized(effect.name, effect.name_en).to_string())
        .unwrap_or_else(|| id.to_string())
}

/// `#RRGGBB` / `RRGGBB` → 0xRRGGBB（不透明 RGB）。
pub fn parse_rgb(hex: &str) -> Option<u32> {
    let text = hex.trim().trim_start_matches('#');
    if text.len() != 6 || !text.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(text, 16).ok()
}

pub fn bases_for(version: &str) -> Vec<&'static PotionBase> {
    let max = max_version(version);
    BASES.iter().filter(|base| base.since <= max).collect()
}

pub fn effects_for(version: &str) -> Vec<&'static PotionEffect> {
    let max = max_version(version);
    EFFECTS
        .iter()
        .filter(|effect| effect.since <= max)
        .collect()
}

fn effect_legacy(effect: &PotionEffectInput) -> String {
    let num_id = EFFECTS
        .iter()
        .find(|candidate| candidate.id == effect.id)
        .map(|candidate| candidate.num_id)
        .unwrap_or(0);
    let amplifier = effect.amplifier.min(255);
    let duration = effect.duration.clamp(1, 1_000_000);
    format!("{{Id:{num_id}b,Amplifier:{amplifier}b,Duration:{duration}}}")
}

fn effect_modern(effect: &PotionEffectInput) -> String {
    let amplifier = effect.amplifier.min(255);
    let duration = effect.duration.clamp(1, 1_000_000);
    format!(
        "{{id:\"minecraft:{}\",amplifier:{amplifier},duration:{duration}}}",
        effect.id
    )
}

/// 药水附加内文；1.9 以前返回空（药水类型由 Damage 决定，当前不生成该组合）。
pub fn raw_inner(
    base: &str,
    effects: &[PotionEffectInput],
    custom_color: Option<u32>,
    version: &str,
) -> String {
    let max = max_version(version);
    if max < 9.0 {
        return String::new();
    }
    let base = BASES
        .iter()
        .find(|candidate| candidate.id == base && candidate.since <= max)
        .map(|candidate| candidate.id)
        .unwrap_or("");
    let effects: Vec<&PotionEffectInput> = effects
        .iter()
        .filter(|effect| {
            EFFECTS
                .iter()
                .any(|candidate| candidate.id == effect.id && candidate.since <= max)
        })
        .collect();
    if is_modern(version) {
        let mut parts: Vec<String> = Vec::new();
        if !base.is_empty() {
            parts.push(format!("potion:\"minecraft:{base}\""));
        }
        if let Some(color) = custom_color {
            parts.push(format!("custom_color:{color}"));
        }
        if !effects.is_empty() {
            let list = effects
                .iter()
                .map(|effect| effect_modern(effect))
                .collect::<Vec<_>>()
                .join(",");
            parts.push(format!("custom_effects:[{list}]"));
        }
        if parts.is_empty() {
            return String::new();
        }
        return format!("\"minecraft:potion_contents\":{{{}}}", parts.join(","));
    }
    let mut tags: Vec<String> = Vec::new();
    if !base.is_empty() {
        tags.push(format!("Potion:\"minecraft:{base}\""));
    }
    if !effects.is_empty() {
        let list = effects
            .iter()
            .map(|effect| effect_legacy(effect))
            .collect::<Vec<_>>()
            .join(",");
        tags.push(format!("CustomPotionEffects:[{list}]"));
    }
    if let Some(color) = custom_color {
        tags.push(format!("CustomPotionColor:{color}"));
    }
    tags.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_potion_uses_numeric_effect_ids() {
        let raw = raw_inner(
            "swiftness",
            &[PotionEffectInput {
                id: "speed".into(),
                amplifier: 1,
                duration: 400,
            }],
            Some(0x123456),
            "1.12.2",
        );
        assert_eq!(
            raw,
            "Potion:\"minecraft:swiftness\",CustomPotionEffects:[{Id:0b,Amplifier:1b,Duration:400}],CustomPotionColor:1193046"
        );
    }

    #[test]
    fn modern_potion_uses_potion_contents_component() {
        let raw = raw_inner(
            "healing",
            &[PotionEffectInput {
                id: "regeneration".into(),
                amplifier: 0,
                duration: 100,
            }],
            None,
            "1.21.4",
        );
        assert_eq!(
            raw,
            r#""minecraft:potion_contents":{potion:"minecraft:healing",custom_effects:[{id:"minecraft:regeneration",amplifier:0,duration:100}]}"#
        );
    }
}
