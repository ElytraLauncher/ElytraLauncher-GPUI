//! /give 与交易物品槽生成逻辑（对照 Tauri 版 give.ts 移植）。

use std::sync::atomic::{AtomicU64, Ordering};

use rust_i18n::t;

use crate::tools::give_data::{
    ATTRIBUTES, ENCHANTMENTS, GiveAttribute, GiveEnchant, LEGACY_ITEM_REFS, VERSION_OPTIONS,
};

#[derive(Clone, Debug)]
pub struct EnchantInput {
    pub id: String,
    pub level: u32,
}

#[derive(Clone, Debug)]
pub struct AttributeInput {
    pub id: String,
    pub amount: f32,
}

#[derive(Clone, Default)]
pub struct ItemMods {
    pub color_code: String,
    pub custom_name: String,
    pub lore: Vec<String>,
    pub unbreakable: bool,
    pub hide_tooltip: bool,
    pub enchantments: Vec<EnchantInput>,
    pub attributes: Vec<AttributeInput>,
    pub raw_modern: String,
    pub raw_legacy: String,
}

/// 版本区间的上限（小数表示小版本，如 20.4 = 1.20.4）。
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

fn clamp_level(level: u32) -> u32 {
    level.clamp(1, 255)
}

fn json_str(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// 每 16 字节 UUID：时间 + 计数器打散的 xorshift，足够保证命令里的唯一性。
fn random_uuid() -> [u8; 16] {
    static COUNTER: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);
    let seed = COUNTER.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed)
        ^ std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos() as u64)
            .unwrap_or(0);
    let mut x = seed;
    let mut bytes = [0u8; 16];
    for byte in &mut bytes {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *byte = (x >> 24) as u8;
    }
    bytes
}

fn uuid_int_array(bytes: &[u8; 16]) -> String {
    let mut parts = Vec::with_capacity(4);
    for chunk in bytes.chunks(4) {
        let value = i32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        parts.push(value.to_string());
    }
    parts.join(",")
}

fn uuid_long_pair(bytes: &[u8; 16]) -> (i64, i64) {
    let mut most = [0u8; 8];
    let mut least = [0u8; 8];
    most.copy_from_slice(&bytes[..8]);
    least.copy_from_slice(&bytes[8..]);
    (i64::from_be_bytes(most), i64::from_be_bytes(least))
}

fn modern_attribute_modifier(attribute: &AttributeInput, version: &str) -> String {
    let id = if max_version(version) >= 21.2 {
        attribute
            .id
            .trim_start_matches("generic.")
            .trim_start_matches("zombie.")
            .trim_start_matches("horse.")
            .to_string()
    } else {
        attribute.id.clone()
    };
    let bytes = random_uuid();
    if version == "1.20.5-1.20.6" {
        format!(
            "{{type:\"minecraft:{id}\",uuid:[I;{}],name:\"{}\",amount:{},operation:\"add_value\"}}",
            uuid_int_array(&bytes),
            attribute.id,
            attribute.amount
        )
    } else {
        format!(
            "{{type:\"minecraft:{id}\",id:\"minecraft:{}\",amount:{},operation:\"add_value\"}}",
            uuid_string(&bytes),
            attribute.amount
        )
    }
}

fn uuid_string(bytes: &[u8; 16]) -> String {
    let mut hex = String::with_capacity(32);
    for byte in bytes {
        hex.push_str(&format!("{byte:02x}"));
    }
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

fn modern_components(mods: &ItemMods, version: &str, for_book: bool) -> Vec<(String, String)> {
    let mut parts = Vec::new();
    let max = max_version(version);
    let enchants: Vec<&EnchantInput> = mods
        .enchantments
        .iter()
        .filter(|input| {
            ENCHANTMENTS
                .iter()
                .find(|enchant| enchant.id == input.id)
                .map(|enchant| enchant.since)
                .unwrap_or(7.0)
                <= max
        })
        .collect();
    if !enchants.is_empty() {
        let levels = enchants
            .iter()
            .map(|input| format!("\"minecraft:{}\":{}", input.id, clamp_level(input.level)))
            .collect::<Vec<_>>()
            .join(",");
        let value = if max >= 21.5 {
            format!("{{{levels}}}")
        } else {
            format!("{{levels:{{{levels}}}}}")
        };
        parts.push((
            if for_book {
                "stored_enchantments".to_string()
            } else {
                "enchantments".to_string()
            },
            value,
        ));
    }
    if mods.unbreakable {
        parts.push(("unbreakable".to_string(), "{}".to_string()));
    }
    let name = mods.custom_name.trim();
    if !name.is_empty() || !mods.color_code.is_empty() {
        let text = format!("{}{}", mods.color_code, name);
        // 1.21.5 起文本组件直接用 SNBT，不再包一层 JSON 字符串。
        let value = if max >= 21.5 {
            format!("{{text:\"{}\"}}", json_str(&text))
        } else {
            format!("'\"{}\"'", json_str(&text))
        };
        parts.push(("custom_name".to_string(), value));
    }
    let lore: Vec<&str> = mods
        .lore
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    if !lore.is_empty() {
        let items = lore
            .iter()
            .map(|line| {
                if max >= 21.5 {
                    format!("{{text:\"{}\"}}", json_str(line))
                } else {
                    format!("'\"{}\"'", json_str(line))
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        parts.push(("lore".to_string(), format!("[{items}]")));
    }
    if mods.hide_tooltip {
        parts.push(if max >= 21.5 {
            (
                "tooltip_display".to_string(),
                "{hide_tooltip:true,hidden_components:[]}".to_string(),
            )
        } else {
            ("hide_additional_tooltip".to_string(), "{}".to_string())
        });
    }
    let attributes: Vec<&AttributeInput> = mods
        .attributes
        .iter()
        .filter(|input| {
            ATTRIBUTES
                .iter()
                .find(|attribute| attribute.id == input.id)
                .map(|attribute| attribute.since)
                .unwrap_or(7.0)
                <= max
        })
        .collect();
    if !attributes.is_empty() {
        let list = attributes
            .iter()
            .map(|attribute| modern_attribute_modifier(attribute, version))
            .collect::<Vec<_>>()
            .join(",");
        parts.push(("attribute_modifiers".to_string(), format!("[{list}]")));
    }
    parts
}

fn legacy_tags(mods: &ItemMods, version: &str, for_book: bool) -> Vec<String> {
    let mut tags = Vec::new();
    let max = max_version(version);
    let enchants: Vec<&EnchantInput> = mods
        .enchantments
        .iter()
        .filter(|input| {
            ENCHANTMENTS
                .iter()
                .find(|enchant| enchant.id == input.id)
                .map(|enchant| enchant.since)
                .unwrap_or(7.0)
                <= max
        })
        .collect();
    if !enchants.is_empty() {
        let numeric = max < 13.0;
        let list = enchants
            .iter()
            .map(|input| {
                if numeric {
                    let num = ENCHANTMENTS
                        .iter()
                        .find(|enchant| enchant.id == input.id)
                        .and_then(|enchant| enchant.num_id)
                        .unwrap_or(0);
                    format!("{{id:{num}s,lvl:{}s}}", clamp_level(input.level))
                } else {
                    let id = if input.id == "sweeping_edge" && max < 20.5 {
                        "sweeping"
                    } else {
                        input.id.as_str()
                    };
                    format!("{{id:\"minecraft:{id}\",lvl:{}}}", clamp_level(input.level))
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        let tag = if for_book {
            "StoredEnchantments"
        } else if numeric {
            "ench"
        } else {
            "Enchantments"
        };
        tags.push(format!("{tag}:[{list}]"));
    }
    if mods.unbreakable && max >= 8.0 {
        tags.push("Unbreakable:1b".to_string());
    }
    let name = mods.custom_name.trim();
    let lore: Vec<&str> = mods
        .lore
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect();
    if !name.is_empty() || !mods.color_code.is_empty() || !lore.is_empty() {
        let mut display_parts = Vec::new();
        if !name.is_empty() || !mods.color_code.is_empty() {
            display_parts.push(format!(
                "Name:'{{\"text\":\"{}\"}}'",
                json_str(&format!("{}{}", mods.color_code, name))
            ));
        }
        if !lore.is_empty() {
            let items = lore
                .iter()
                .map(|line| format!("'{{\"text\":\"{}\"}}'", json_str(line)))
                .collect::<Vec<_>>()
                .join(",");
            display_parts.push(format!("Lore:[{items}]"));
        }
        tags.push(format!("display:{{{}}}", display_parts.join(",")));
    }
    if mods.hide_tooltip && max >= 8.0 {
        tags.push("HideFlags:32".to_string());
    }
    let attributes: Vec<&AttributeInput> = mods
        .attributes
        .iter()
        .filter(|input| {
            ATTRIBUTES
                .iter()
                .find(|attribute| attribute.id == input.id)
                .map(|attribute| attribute.since)
                .unwrap_or(7.0)
                <= max
        })
        .collect();
    if !attributes.is_empty() {
        let long_uuid = max < 16.0;
        let slot = if max >= 9.0 { ",Slot:\"mainhand\"" } else { "" };
        let list = attributes
            .iter()
            .map(|attribute| {
                let name = if long_uuid {
                    to_camel_case(&attribute.id)
                } else {
                    attribute.id.clone()
                };
                let bytes = random_uuid();
                if long_uuid {
                    let (most, least) = uuid_long_pair(&bytes);
                    format!(
                        "{{AttributeName:\"{}\",Name:\"{}\",Amount:{},Operation:0{slot},UUIDMost:{most}L,UUIDLeast:{least}L}}",
                        name, name, attribute.amount
                    )
                } else {
                    format!(
                        "{{AttributeName:\"{}\",Name:\"{}\",Amount:{},Operation:0{slot},UUID:[I;{}]}}",
                        name,
                        name,
                        attribute.amount,
                        uuid_int_array(&bytes)
                    )
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        tags.push(format!("AttributeModifiers:[{list}]"));
    }
    tags
}

fn to_camel_case(id: &str) -> String {
    id.split('.')
        .map(|segment| {
            let mut out = String::with_capacity(segment.len());
            let mut upper = false;
            for ch in segment.chars() {
                if ch == '_' {
                    upper = true;
                } else if upper {
                    out.extend(ch.to_uppercase());
                    upper = false;
                } else {
                    out.push(ch);
                }
            }
            out
        })
        .collect::<Vec<_>>()
        .join(".")
}

/// 1.13 起沿用扁平化 ID；更早版本用扁平化前 ID/Damage。
pub fn legacy_item_ref(id: &str, version: &str) -> (String, u16) {
    let max = max_version(version);
    if max >= 13.0 {
        return (id.to_string(), 0);
    }
    if max < 9.0 && id == "splash_potion" {
        return ("potion".to_string(), 16384);
    }
    LEGACY_ITEM_REFS
        .iter()
        .find(|(key, _, _)| *key == id)
        .map(|(_, mapped, damage)| ((*mapped).to_string(), *damage))
        .unwrap_or_else(|| (id.to_string(), 0))
}

/// 去除外层成对的 `{}`（用于自由附加内容）。
pub fn normalize_fragment(raw: &str) -> String {
    let mut text = raw.trim().to_string();
    while text.starts_with('{') && text.ends_with('}') && outer_braces_match(&text) {
        text = text[1..text.len() - 1].trim().to_string();
    }
    text
}

fn outer_braces_match(text: &str) -> bool {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if let Some(q) = quote {
            if ch == '\\' {
                i += 1;
            } else if ch == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return i == chars.len() - 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// 括号/引号配平检查；返回错误文案（None 表示正常）。
pub fn check_fragment(raw: &str) -> Option<String> {
    let mut stack: Vec<char> = Vec::new();
    let mut quote: Option<char> = None;
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if let Some(q) = quote {
            if ch == '\\' {
                i += 1;
            } else if ch == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' | '[' => stack.push(ch),
            '}' | ']' => {
                let open = stack.pop();
                let want = if ch == '}' { '{' } else { '[' };
                if open != Some(want) {
                    return Some(
                        t!(
                            "errors.nbt.bracket",
                            pos = (i + 1).to_string(),
                            want = want.to_string(),
                            seen = ch.to_string()
                        )
                        .to_string(),
                    );
                }
            }
            _ => {}
        }
        i += 1;
    }
    if let Some(q) = quote {
        return Some(t!("errors.nbt.quote", quote = q.to_string()).to_string());
    }
    if !stack.is_empty() {
        let missing: String = stack
            .iter()
            .rev()
            .map(|ch| if *ch == '{' { '}' } else { ']' })
            .collect();
        return Some(t!("errors.nbt.missing", missing = missing).to_string());
    }
    None
}

/// 顶层字符位置（跳过引号与括号内部）；`last` 取最后一个匹配。
fn find_top_level(text: &str, needle: char, last: bool) -> Option<usize> {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut found = None;
    for (index, ch) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if let Some(q) = quote {
            if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            _ if ch == needle && depth == 0 => {
                if !last {
                    return Some(index);
                }
                found = Some(index);
            }
            _ => {}
        }
    }
    found
}

/// 按顶层逗号切分（忽略引号与括号内部的逗号）。
fn split_top_level(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut start = 0;
    for (index, ch) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if let Some(q) = quote {
            if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&text[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

fn unquote(text: &str) -> &str {
    let text = text.trim();
    let bytes = text.as_bytes();
    if bytes.len() >= 2 {
        let quote = bytes[0];
        if (quote == b'"' || quote == b'\'') && bytes[bytes.len() - 1] == quote {
            return &text[1..text.len() - 1];
        }
    }
    text
}

/// 拆出 `键=值` / `键:值`；命名空间 ID 的冒号留在键里，取最后一个顶层冒号。
fn split_entry(text: &str) -> Option<(&str, &str)> {
    let text = text.trim();
    if let Some(index) = find_top_level(text, '=', false) {
        return Some((&text[..index], &text[index + 1..]));
    }
    let index = find_top_level(text, ':', true)?;
    Some((&text[..index], &text[index + 1..]))
}

fn braced_body(text: &str) -> Option<&str> {
    let text = text.trim();
    text.strip_prefix('{')?.strip_suffix('}')
}

fn numeric_prefix(text: &str) -> &str {
    let text = text.trim();
    let end = text
        .char_indices()
        .find(|(_, ch)| !(ch.is_ascii_digit() || *ch == '-'))
        .map(|(index, _)| index)
        .unwrap_or(text.len());
    &text[..end]
}

/// 组件/NBT 映射内文 → `/give` 组件列表（去键引号，`:` 改 `=`）。
pub fn components_to_command(raw: &str) -> String {
    let body = normalize_fragment(raw);
    if body.is_empty() {
        return String::new();
    }
    split_top_level(&body)
        .into_iter()
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| match split_entry(entry) {
            Some((key, value)) => format!("{}={}", unquote(key), value.trim()),
            None => entry.to_string(),
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// 完整物品栈片段（`{id,count,components}` / `{id,Count,tag}`）的浅解析结果。
#[derive(Clone, Debug, Default)]
pub struct ParsedItemStack {
    pub id: String,
    pub count: Option<u32>,
    /// 已转换为 `/give` 组件列表语法的内文。
    pub components: Option<String>,
    pub legacy_tags: Option<String>,
    pub damage: Option<i32>,
}

pub fn parse_item_stack(raw: &str) -> Option<ParsedItemStack> {
    let body = normalize_fragment(raw);
    if body.is_empty() {
        return None;
    }
    let mut stack = ParsedItemStack::default();
    for entry in split_top_level(&body) {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let Some((key, value)) = split_entry(entry) else {
            continue;
        };
        let key = unquote(key);
        let value = value.trim();
        match key {
            "id" => {
                let id = unquote(value);
                stack.id = id.strip_prefix("minecraft:").unwrap_or(id).to_string();
            }
            "count" | "Count" => {
                stack.count = numeric_prefix(value).parse::<u32>().ok();
            }
            "components" => {
                if let Some(inner) = braced_body(value) {
                    let components = components_to_command(inner);
                    if !components.is_empty() {
                        stack.components = Some(components);
                    }
                }
            }
            "tag" => {
                if let Some(inner) = braced_body(value) {
                    let tags = inner.trim();
                    if !tags.is_empty() {
                        stack.legacy_tags = Some(tags.to_string());
                    }
                }
            }
            "Damage" => {
                stack.damage = numeric_prefix(value).parse::<i32>().ok();
            }
            _ => {}
        }
    }
    (!stack.id.is_empty()).then_some(stack)
}

/// 交易物品槽：modern `{id,count,components:{...}}` / legacy `{id,Count,Damage,tag:{...}}`。
pub fn build_trade_item(id: &str, count: u32, mods: &ItemMods, version: &str, raw: &str) -> String {
    let count = count.clamp(1, 64);
    let raw_trimmed = raw.trim();
    if raw_trimmed.starts_with('{') {
        return raw_trimmed.to_string();
    }
    let extra = normalize_fragment(raw_trimmed);
    let for_book = id == "enchanted_book";
    if is_modern(version) {
        let mut components: Vec<String> = modern_components(mods, version, for_book)
            .into_iter()
            .map(|(key, value)| format!("\"minecraft:{key}\":{value}"))
            .collect();
        let raw_self = normalize_fragment(&mods.raw_modern);
        if !raw_self.is_empty() {
            components.push(raw_self);
        }
        if !extra.is_empty() {
            components.push(extra);
        }
        let components_str = if components.is_empty() {
            String::new()
        } else {
            format!(",components:{{{}}}", components.join(","))
        };
        format!("{{id:\"minecraft:{id}\",count:{count}{components_str}}}")
    } else {
        let mut tags = legacy_tags(mods, version, for_book);
        let raw_self = normalize_fragment(&mods.raw_legacy);
        if !raw_self.is_empty() {
            tags.push(raw_self);
        }
        if !extra.is_empty() {
            tags.push(extra);
        }
        let (legacy_id, damage) = legacy_item_ref(id, version);
        let damage_str = if damage != 0 {
            format!(",Damage:{damage}s")
        } else {
            String::new()
        };
        let tags_str = if tags.is_empty() {
            String::new()
        } else {
            format!(",tag:{{{}}}", tags.join(","))
        };
        format!("{{id:\"minecraft:{legacy_id}\",Count:{count}b{damage_str}{tags_str}}}")
    }
}

/// 完整指令：modern 用 `/give @p id[components]`；旧版用 `/give @p id count damage {tag}`；
/// 1.13–1.20.4 的 /give 不支持 NBT，改用掉落物形式。
pub fn build_give_command(id: &str, count: u32, mods: &ItemMods, version: &str) -> String {
    let count = count.clamp(1, 64);
    let for_book = id == "enchanted_book";
    if is_modern(version) {
        let mut components = modern_components(mods, version, for_book)
            .into_iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>();
        let raw = components_to_command(&mods.raw_modern);
        if !raw.is_empty() {
            components.push(raw);
        }
        let list = if components.is_empty() {
            String::new()
        } else {
            format!("[{}]", components.join(","))
        };
        let count = if count == 1 {
            String::new()
        } else {
            format!(" {count}")
        };
        return format!("/give @p minecraft:{id}{list}{count}");
    }
    if max_version(version) <= 12.2 {
        let (legacy_id, damage) = legacy_item_ref(id, version);
        let mut tags = legacy_tags(mods, version, for_book);
        let raw = normalize_fragment(&mods.raw_legacy);
        if !raw.is_empty() {
            tags.push(raw);
        }
        let tag = if tags.is_empty() {
            String::new()
        } else {
            format!(" {{{}}}", tags.join(","))
        };
        return format!("/give @p minecraft:{legacy_id} {count} {damage}{tag}");
    }
    let fragment = build_trade_item(id, count, mods, version, "");
    format!("/summon item ~ ~ ~ {{Item:{fragment}}}")
}

/// `#RRGGBB` → `§x§R§R§G§G§B§B`；非法时返回 None。
pub fn hex_to_section_x(hex: &str) -> Option<String> {
    let text = hex.trim().trim_start_matches('#');
    if text.len() != 6 || !text.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = String::from("§x");
    for ch in text.chars() {
        out.push('§');
        out.push(ch.to_ascii_lowercase());
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mods() -> ItemMods {
        ItemMods {
            custom_name: "Test".to_string(),
            enchantments: vec![EnchantInput {
                id: "sharpness".to_string(),
                level: 5,
            }],
            unbreakable: true,
            ..ItemMods::default()
        }
    }

    #[test]
    fn modern_command_uses_component_list_without_extra_brace() {
        let command = build_give_command("diamond_sword", 1, &mods(), "1.21.2-1.21.4");
        assert_eq!(
            command,
            r#"/give @p minecraft:diamond_sword[enchantments={levels:{"minecraft:sharpness":5}},unbreakable={},custom_name='"Test"']"#
        );
    }

    #[test]
    fn modern_command_uses_snbt_text_components_since_1_21_5() {
        let mods = ItemMods {
            custom_name: "Test".to_string(),
            lore: vec!["Line".to_string()],
            ..ItemMods::default()
        };
        let command = build_give_command("stick", 1, &mods, "1.21.5+");
        assert_eq!(
            command,
            r#"/give @p minecraft:stick[custom_name={text:"Test"},lore=[{text:"Line"}]]"#
        );
    }

    #[test]
    fn modern_command_accepts_legacy_nbt_style_raw_components() {
        let mods = ItemMods {
            raw_modern: r#""minecraft:custom_model_data":7"#.to_string(),
            ..ItemMods::default()
        };
        let command = build_give_command("stick", 1, &mods, "1.21.2-1.21.4");
        assert_eq!(
            command,
            r#"/give @p minecraft:stick[minecraft:custom_model_data=7]"#
        );
    }

    #[test]
    fn legacy_command_has_one_tag_pair() {
        let command = build_give_command("diamond_sword", 1, &mods(), "1.12.2");
        assert_eq!(
            command,
            r#"/give @p minecraft:diamond_sword 1 0 {ench:[{id:16s,lvl:5s}],Unbreakable:1b,display:{Name:'{"text":"Test"}'}}"#
        );
    }

    #[test]
    fn stack_parser_reads_modern_and_legacy_fragments() {
        let modern = build_trade_item("diamond_sword", 1, &mods(), "1.21.2-1.21.4", "");
        let parsed = parse_item_stack(&modern).expect("modern stack");
        assert_eq!(parsed.id, "diamond_sword");
        assert_eq!(parsed.count, Some(1));
        assert_eq!(
            parsed.components.as_deref(),
            Some(
                r#"minecraft:enchantments={levels:{"minecraft:sharpness":5}},minecraft:unbreakable={},minecraft:custom_name='"Test"'"#
            )
        );

        let legacy = build_trade_item("diamond_sword", 1, &mods(), "1.19-1.20.4", "");
        let parsed = parse_item_stack(&legacy).expect("legacy stack");
        assert_eq!(parsed.id, "diamond_sword");
        assert_eq!(parsed.count, Some(1));
        assert_eq!(
            parsed.legacy_tags.as_deref(),
            Some(
                r#"Enchantments:[{id:"minecraft:sharpness",lvl:5}],Unbreakable:1b,display:{Name:'{"text":"Test"}'}"#
            )
        );
    }
}
