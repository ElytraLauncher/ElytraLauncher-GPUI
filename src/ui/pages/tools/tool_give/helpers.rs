use super::*;

impl Shell {
    pub(super) fn give_mods(&self, cx: &Context<Self>) -> ItemMods {
        let version = VERSION_OPTIONS[self.tools.give_version].value;
        let max = max_version(version);
        let editor_inner = self
            .tools
            .give_item
            .and_then(|index| GIVE_ITEMS.get(index))
            .map(|item| self.give_editor_inner(item.id, version, cx))
            .unwrap_or_default();
        let raw_modern = if is_modern(version) {
            self.tools.give_raw_modern.read(cx).value().to_string()
        } else {
            String::new()
        };
        let raw_legacy = if is_modern(version) {
            String::new()
        } else {
            self.tools.give_raw_legacy.read(cx).value().to_string()
        };
        ItemMods {
            color_code: self.tools.give_color.clone(),
            custom_name: self.tools.give_name.read(cx).value().to_string(),
            lore: self
                .tools
                .give_lore
                .read(cx)
                .value()
                .lines()
                .map(|line| line.to_string())
                .collect(),
            unbreakable: self.tools.give_unbreakable && max >= 8.0,
            hide_tooltip: self.tools.give_hide_tooltip && max >= 8.0,
            enchantments: self
                .tools
                .give_enchantments
                .iter()
                .map(|(id, level)| EnchantInput {
                    id: id.clone(),
                    level: *level,
                })
                .collect(),
            attributes: self
                .tools
                .give_attributes
                .iter()
                .map(|(id, amount)| AttributeInput {
                    id: id.clone(),
                    amount: *amount,
                })
                .collect(),
            raw_modern: if is_modern(version) {
                merge_fragments(editor_inner.clone(), raw_modern)
            } else {
                String::new()
            },
            raw_legacy: if is_modern(version) {
                String::new()
            } else {
                merge_fragments(editor_inner, raw_legacy)
            },
        }
    }
}

pub(super) fn toggle_color(colors: &mut Vec<u32>, color: u32) {
    if let Some(index) = colors.iter().position(|candidate| *candidate == color) {
        colors.remove(index);
    } else {
        colors.push(color);
    }
}

pub(super) fn merge_fragments(editor: String, raw: String) -> String {
    match (editor.trim(), raw.trim()) {
        ("", "") => String::new(),
        ("", raw) => raw.to_string(),
        (editor, "") => editor.to_string(),
        (editor, raw) => format!("{editor},{raw}"),
    }
}

pub(super) fn section_color(code: &str) -> Option<u32> {
    if let Some(rest) = code.strip_prefix("§x") {
        let hex: String = rest.chars().filter(|ch| *ch != '§').collect();
        if hex.len() == 6 {
            return u32::from_str_radix(&hex, 16)
                .ok()
                .map(|rgb| (rgb << 8) | 0xFF);
        }
    }
    let key = code.strip_prefix('§')?;
    MC_COLORS
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, color)| *color)
}
