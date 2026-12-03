//! 烟花 NBT/组件片段：与物品 NBT 生成器共用，物品决定 `Fireworks` / `Explosion` 内文。

use crate::mc::give::{is_modern, localized};

pub use crate::mc::firework_data::SHAPES;

#[derive(Clone, Debug, Default)]
pub struct FireworkExplosion {
    pub shape: String,
    pub colors: Vec<u32>,
    pub fade_colors: Vec<u32>,
    pub trail: bool,
    pub twinkle: bool,
}

pub fn shape_name(id: &str) -> String {
    SHAPES
        .iter()
        .find(|shape| shape.id == id)
        .map(|shape| localized(shape.name, shape.name_en).to_string())
        .unwrap_or_else(|| id.to_string())
}

fn explosion_legacy(explosion: &FireworkExplosion) -> String {
    let shape = SHAPES
        .iter()
        .find(|shape| shape.id == explosion.shape)
        .map(|shape| shape.num_id)
        .unwrap_or(0);
    let colors = if explosion.colors.is_empty() {
        String::new()
    } else {
        explosion
            .colors
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",")
    };
    let fades = if explosion.fade_colors.is_empty() {
        String::new()
    } else {
        explosion
            .fade_colors
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "{{Colors:[I;{colors}],FadeColors:[I;{fades}],Type:{shape}b,Trail:{}b,Flicker:{}b}}",
        if explosion.trail { 1 } else { 0 },
        if explosion.twinkle { 1 } else { 0 }
    )
}

fn explosion_modern(explosion: &FireworkExplosion) -> String {
    let shape = SHAPES
        .iter()
        .find(|shape| shape.id == explosion.shape)
        .map(|shape| shape.id)
        .unwrap_or("small_ball");
    let colors = explosion
        .colors
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let fades = explosion
        .fade_colors
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{shape:\"{shape}\",colors:[{colors}],fade_colors:[{fades}],has_trail:{},has_twinkle:{}}}",
        explosion.trail, explosion.twinkle
    )
}

fn legacy_inner(is_star: bool, flight: u32, explosions: &[FireworkExplosion]) -> String {
    if is_star {
        return explosions
            .first()
            .map(|explosion| format!("Explosion:{}", explosion_legacy(explosion)))
            .unwrap_or_default();
    }
    let flight = flight.clamp(1, 3);
    let list = explosions
        .iter()
        .map(explosion_legacy)
        .collect::<Vec<_>>()
        .join(",");
    format!("Fireworks:{{Flight:{flight}b,Explosions:[{list}]}}")
}

fn modern_inner(is_star: bool, flight: u32, explosions: &[FireworkExplosion]) -> String {
    if is_star {
        return explosions
            .first()
            .map(|explosion| {
                format!(
                    "\"minecraft:firework_explosion\":{}",
                    explosion_modern(explosion)
                )
            })
            .unwrap_or_default();
    }
    let flight = flight.clamp(1, 3);
    let list = explosions
        .iter()
        .map(explosion_modern)
        .collect::<Vec<_>>()
        .join(",");
    format!("\"minecraft:fireworks\":{{flight_duration:{flight},explosions:[{list}]}}")
}

/// 烟花附加内文：modern 为 `"minecraft:k":v` 组件对，legacy 为标签。
/// 物品必须是 `firework_rocket` / `firework_star`。
pub fn raw_inner(
    item_kind: &str,
    flight: u32,
    explosions: &[FireworkExplosion],
    version: &str,
) -> String {
    let is_star = item_kind == "firework_star";
    if is_modern(version) {
        modern_inner(is_star, flight, explosions)
    } else {
        legacy_inner(is_star, flight, explosions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn explosion() -> FireworkExplosion {
        FireworkExplosion {
            shape: "creeper".into(),
            colors: vec![0xFF5555],
            fade_colors: vec![0x55FF55],
            trail: true,
            twinkle: false,
        }
    }

    #[test]
    fn legacy_rocket_contains_flight_and_explosion() {
        let raw = raw_inner("firework_rocket", 2, &[explosion()], "1.12.2");
        assert_eq!(
            raw,
            "Fireworks:{Flight:2b,Explosions:[{Colors:[I;16733525],FadeColors:[I;5635925],Type:3b,Trail:1b,Flicker:0b}]}"
        );
    }

    #[test]
    fn modern_star_uses_single_explosion_component() {
        let raw = raw_inner("firework_star", 1, &[explosion()], "1.21.4");
        assert_eq!(
            raw,
            r#""minecraft:firework_explosion":{shape:"creeper",colors:[16733525],fade_colors:[5635925],has_trail:true,has_twinkle:false}"#
        );
    }
}
