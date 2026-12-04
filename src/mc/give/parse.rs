use rust_i18n::t;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_strips_only_balanced_outer_braces() {
        assert_eq!(normalize_fragment(" {a:{b:1}} "), "a:{b:1}");
        assert_eq!(normalize_fragment("{a} extra"), "{a} extra");
        assert_eq!(normalize_fragment("{a}{b}"), "{a}{b}");
    }

    #[test]
    fn check_fragment_rejects_unbalanced_input() {
        assert!(check_fragment("{a:[1,2]}").is_none());
        assert!(check_fragment("{a:[1,2}").is_some());
        assert!(check_fragment("{a:\"unterminated}").is_some());
        assert!(check_fragment("[]").is_none());
    }

    #[test]
    fn components_convert_named_keys_and_keep_nested_values() {
        assert_eq!(
            components_to_command(r#"{"minecraft:custom_model_data":7,foo:[1,2]}"#),
            "minecraft:custom_model_data=7,foo=[1,2]"
        );
    }

    #[test]
    fn parses_legacy_stack_fields() {
        let stack = parse_item_stack(
            r#"{id:"minecraft:stone",Count:3b,Damage:2s,tag:{display:{Name:"x"}}}"#,
        )
        .expect("legacy stack");
        assert_eq!(stack.id, "stone");
        assert_eq!(stack.count, Some(3));
        assert_eq!(stack.damage, Some(2));
        assert_eq!(stack.legacy_tags.as_deref(), Some(r#"display:{Name:"x"}"#));
    }

    #[test]
    fn missing_id_is_not_a_stack() {
        assert!(parse_item_stack("{Count:1b}").is_none());
        assert!(parse_item_stack("   ").is_none());
    }
}
