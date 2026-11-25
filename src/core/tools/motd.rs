//! MOTD 格式解析：§ 颜色/样式码 → 片段列表（对齐 Tauri 版 parseMotd）。

#[derive(Clone, Debug, PartialEq)]
pub struct MotdSegment {
    pub text: String,
    pub color: Option<u32>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub obfuscated: bool,
}

/// 16 色表（§0-§f）。
pub const MOTD_COLORS: [u32; 16] = [
    0x000000FF, 0x0000AAFF, 0x00AA00FF, 0x00AAAAFF, 0xAA0000FF, 0xAA00AAFF, 0xFFAA00FF, 0xAAAAAAFF,
    0x555555FF, 0x5555FFFF, 0x55FF55FF, 0x55FFFFFF, 0xFF5555FF, 0xFF55FFFF, 0xFFFF55FF, 0xFFFFFFFF,
];

#[derive(Clone, Copy, Default)]
struct Style {
    color: Option<u32>,
    bold: bool,
    italic: bool,
    underline: bool,
    strikethrough: bool,
    obfuscated: bool,
}

fn flush(segments: &mut Vec<MotdSegment>, buffer: &mut String, style: Style) {
    if !buffer.is_empty() {
        segments.push(MotdSegment {
            text: std::mem::take(buffer),
            color: style.color,
            bold: style.bold,
            italic: style.italic,
            underline: style.underline,
            strikethrough: style.strikethrough,
            obfuscated: style.obfuscated,
        });
    }
}

/// 解析 MOTD：§ 码、§x + 6 段 RGB、未知码原样保留；换行原样进入片段。
pub fn parse_motd(input: &str) -> Vec<MotdSegment> {
    let mut segments = Vec::new();
    let mut style = Style::default();
    let mut buffer = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut index = 0;

    while index < chars.len() {
        let ch = chars[index];
        if ch != '§' || index + 1 >= chars.len() {
            buffer.push(ch);
            index += 1;
            continue;
        }
        let code = chars[index + 1].to_ascii_lowercase();
        if code == 'x' {
            let mut hex = String::new();
            let mut cursor = index + 2;
            while hex.len() < 6 && cursor + 1 < chars.len() {
                if chars[cursor] != '§' {
                    break;
                }
                let Some(hex_char) = chars[cursor + 1].to_digit(16) else {
                    break;
                };
                hex.push(std::char::from_digit(hex_char, 16).unwrap_or('0'));
                cursor += 2;
            }
            if hex.len() == 6 {
                flush(&mut segments, &mut buffer, style);
                style.color = u32::from_str_radix(&hex, 16)
                    .ok()
                    .map(|value| (value << 8) | 0xFF);
                index = cursor;
                continue;
            }
            buffer.push(ch);
            index += 1;
            continue;
        }
        flush(&mut segments, &mut buffer, style);
        match code {
            '0'..='9' => style.color = Some(MOTD_COLORS[code as usize - '0' as usize]),
            'a'..='f' => style.color = Some(MOTD_COLORS[code as usize - 'a' as usize + 10]),
            'l' => style.bold = true,
            'm' => style.strikethrough = true,
            'n' => style.underline = true,
            'o' => style.italic = true,
            'k' => style.obfuscated = true,
            'r' => style = Style::default(),
            _ => {
                buffer.push(ch);
                index += 1;
                continue;
            }
        }
        index += 2;
    }
    flush(&mut segments, &mut buffer, style);
    segments
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_colors_and_styles() {
        let segments = parse_motd("§aHello §lWorld§r!");
        assert_eq!(segments.len(), 3);
        assert_eq!(segments[0].text, "Hello ");
        assert_eq!(segments[0].color, Some(0x55FF55FF));
        assert_eq!(segments[1].text, "World");
        assert!(segments[1].bold);
        assert_eq!(segments[2].text, "!");
        assert_eq!(segments[2].color, None);
        assert!(!segments[2].bold);
    }

    #[test]
    fn keeps_unknown_codes_verbatim() {
        let segments = parse_motd("§zabc");
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].text, "§zabc");
    }

    #[test]
    fn parses_rgb_prefix() {
        let segments = parse_motd("§x§1§2§3§4§5§6Text");
        assert_eq!(segments[0].text, "Text");
        assert_eq!(segments[0].color, Some(0x123456FF));
    }

    #[test]
    fn newline_stays_in_segment() {
        let segments = parse_motd("line1\nline2");
        assert_eq!(segments[0].text, "line1\nline2");
    }
}
