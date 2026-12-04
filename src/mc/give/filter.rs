use crate::mc::give_data::{ATTRIBUTES, ENCHANTMENTS, GiveAttribute, GiveEnchant, VERSION_OPTIONS};

pub fn max_version(version: &str) -> f32 {
    VERSION_OPTIONS
        .iter()
        .find(|option| option.value == version)
        .map(|option| option.max)
        .unwrap_or(f32::INFINITY)
}

/// 1.20.5 起为组件语法。
pub fn is_modern(version: &str) -> bool {
    max_version(version) >= 20.5
}

pub fn filtered_enchantments(version: &str) -> Vec<&'static GiveEnchant> {
    let max = max_version(version);
    ENCHANTMENTS
        .iter()
        .filter(|enchant| enchant.since <= max)
        .collect()
}

pub fn filtered_attributes(version: &str) -> Vec<&'static GiveAttribute> {
    let max = max_version(version);
    ATTRIBUTES
        .iter()
        .filter(|attribute| attribute.since <= max)
        .collect()
}

pub fn enchant_name(id: &str) -> String {
    ENCHANTMENTS
        .iter()
        .find(|enchant| enchant.id == id)
        .map(|enchant| localized(enchant.name, enchant.name_en).to_string())
        .unwrap_or_else(|| id.to_string())
}

pub fn attribute_name(id: &str) -> String {
    ATTRIBUTES
        .iter()
        .find(|attribute| attribute.id == id)
        .map(|attribute| localized(attribute.name, attribute.name_en).to_string())
        .unwrap_or_else(|| id.to_string())
}

pub fn localized<'a>(cn: &'a str, en: &'a str) -> &'a str {
    if rust_i18n::locale().to_string() == "en-US" {
        en
    } else {
        cn
    }
}
