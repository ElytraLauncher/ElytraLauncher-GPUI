//! 目标选择器解析/序列化：识别常用条件，未知条件原样保留到 extra。

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NegatableText {
    pub value: String,
    pub negate: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TargetRange {
    pub min: Option<i64>,
    pub max: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetSelector {
    pub base: String,
    pub kind: String,
    pub distance: TargetRange,
    pub limit: i64,
    pub sort: String,
    pub name: NegatableText,
    pub tag: NegatableText,
    pub gamemode: NegatableText,
    pub extra: Vec<String>,
}

impl Default for TargetSelector {
    fn default() -> Self {
        Self {
            base: "@e".to_string(),
            kind: String::new(),
            distance: TargetRange::default(),
            limit: 0,
            sort: String::new(),
            name: NegatableText::default(),
            tag: NegatableText::default(),
            gamemode: NegatableText::default(),
            extra: Vec::new(),
        }
    }
}

fn is_base(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'@' || !matches!(bytes[1], b'e' | b'a' | b'p' | b's' | b'r')
    {
        return false;
    }
    bytes
        .get(2)
        .is_none_or(|next| next.is_ascii_whitespace() || *next == b'[')
}

fn parse_negatable(raw: &str) -> NegatableText {
    if let Some(value) = raw.strip_prefix('!') {
        NegatableText {
            value: value.trim().to_string(),
            negate: true,
        }
    } else {
        NegatableText {
            value: raw.to_string(),
            negate: false,
        }
    }
}

fn parse_range(raw: &str) -> TargetRange {
    let text = raw.trim();
    if let Some(max) = text.strip_prefix("..") {
        return TargetRange {
            min: None,
            max: max.trim().parse().ok(),
        };
    }
    if let Some(min) = text.strip_suffix("..") {
        return TargetRange {
            min: min.trim().parse().ok(),
            max: None,
        };
    }
    if let Some((min, max)) = text.split_once("..") {
        return TargetRange {
            min: min.trim().parse().ok(),
            max: max.trim().parse().ok(),
        };
    }
    TargetRange::default()
}

fn serialize_range(range: &TargetRange) -> String {
    match (range.min, range.max) {
        (Some(min), Some(max)) => format!("{min}..{max}"),
        (Some(min), None) => format!("{min}.."),
        (None, Some(max)) => format!("..{max}"),
        (None, None) => String::new(),
    }
}

fn split_conditions(inner: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut start = 0usize;
    let mut chars = inner.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if let Some(current) = quote {
            if ch == '\\' {
                chars.next();
            } else if ch == current {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                let part = inner[start..index].trim();
                if !part.is_empty() {
                    out.push(part.to_string());
                }
                start = index + ch.len_utf8();
            }
            _ => {}
        }
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        out.push(tail.to_string());
    }
    out
}

pub fn parse(text: &str) -> TargetSelector {
    let text = text.trim();
    let mut out = TargetSelector::default();
    if !is_base(text) {
        if !text.is_empty() {
            out.extra.push(text.to_string());
        }
        return out;
    }
    out.base = text[..2].to_string();
    let Some(open) = text.find('[') else {
        return out;
    };
    let inner = text[open + 1..].trim_end();
    let inner = inner.strip_suffix(']').unwrap_or(inner);
    for pair in split_conditions(inner) {
        let Some((key, raw)) = pair.split_once('=') else {
            out.extra.push(pair);
            continue;
        };
        let key = key.trim();
        let raw = raw.trim();
        match key {
            "type" => out.kind = raw.to_string(),
            "distance" => out.distance = parse_range(raw),
            "limit" => out.limit = raw.parse::<i64>().unwrap_or(0).clamp(0, 2_147_483_647),
            "sort" => out.sort = raw.to_string(),
            "name" => out.name = parse_negatable(raw),
            "tag" => out.tag = parse_negatable(raw),
            "gamemode" => out.gamemode = parse_negatable(raw),
            _ => out.extra.push(format!("{key}={raw}")),
        }
    }
    out
}

pub fn serialize(selector: &TargetSelector) -> String {
    let mut conditions: Vec<String> = Vec::new();
    if !selector.kind.trim().is_empty() {
        conditions.push(format!("type={}", selector.kind.trim()));
    }
    let distance = serialize_range(&selector.distance);
    if !distance.is_empty() {
        conditions.push(format!("distance={distance}"));
    }
    if selector.limit > 0 {
        conditions.push(format!("limit={}", selector.limit));
    }
    if !selector.sort.is_empty() {
        conditions.push(format!("sort={}", selector.sort));
    }
    let neg = |value: &NegatableText| if value.negate { "!" } else { "" };
    if !selector.name.value.trim().is_empty() {
        conditions.push(format!(
            "name={}{}",
            neg(&selector.name),
            selector.name.value.trim()
        ));
    }
    if !selector.tag.value.trim().is_empty() {
        conditions.push(format!(
            "tag={}{}",
            neg(&selector.tag),
            selector.tag.value.trim()
        ));
    }
    if !selector.gamemode.value.is_empty() {
        conditions.push(format!(
            "gamemode={}{}",
            neg(&selector.gamemode),
            selector.gamemode.value
        ));
    }
    conditions.extend(
        selector
            .extra
            .iter()
            .map(|extra| extra.trim())
            .filter(|extra| !extra.is_empty())
            .map(str::to_string),
    );
    let base = if is_base(&selector.base) {
        selector.base.as_str()
    } else {
        "@e"
    };
    if conditions.is_empty() {
        base.to_string()
    } else {
        format!("{base}[{}]", conditions.join(","))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_conditions_and_keeps_unknown() {
        let selector =
            parse("@e[type=zombie,distance=..10,limit=1,sort=nearest,name=!Bob,nbt={A:1b}]");
        assert_eq!(selector.base, "@e");
        assert_eq!(selector.kind, "zombie");
        assert_eq!(
            selector.distance,
            TargetRange {
                min: None,
                max: Some(10)
            }
        );
        assert_eq!(selector.limit, 1);
        assert_eq!(selector.sort, "nearest");
        assert_eq!(selector.name.value, "Bob");
        assert!(selector.name.negate);
        assert_eq!(selector.extra, vec!["nbt={A:1b}"]);
    }

    #[test]
    fn serializes_in_stable_order() {
        let selector = TargetSelector {
            kind: "zombie".into(),
            distance: TargetRange {
                min: Some(2),
                max: Some(10),
            },
            limit: 3,
            sort: "nearest".into(),
            tag: NegatableText {
                value: "boss".into(),
                negate: false,
            },
            extra: vec!["scores={x=1}".into()],
            ..TargetSelector::default()
        };
        assert_eq!(
            serialize(&selector),
            "@e[type=zombie,distance=2..10,limit=3,sort=nearest,tag=boss,scores={x=1}]"
        );
    }

    #[test]
    fn invalid_text_falls_back_to_extra() {
        let selector = parse("hello world");
        assert_eq!(selector.base, "@e");
        assert_eq!(selector.extra, vec!["hello world"]);
        assert_eq!(serialize(&selector), "@e[hello world]");
    }
}
