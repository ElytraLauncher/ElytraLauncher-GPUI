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
    #[test]
    fn strips_and_counts_visible_text() {
        assert_eq!(strip_codes("§aHello §lWorld§r!"), "Hello World!");
        assert_eq!(visible_length("§aHello §lWorld§r!"), 12);
        assert_eq!(visible_length("§x§1§2§3§4§5§6Text"), 4);
    }

    #[test]
    fn gradient_keeps_whitespace_and_text() {
        let out = gradient_motd("§aAB C", 0xFF0000FF, 0x00FF00FF);
        assert_eq!(visible_length(&out), 4);
        assert!(strip_codes(&out) == "AB C");
    }
}

/// 可见字符数（忽略 § 格式码与 §x 六段颜色）。
pub fn visible_length(input: &str) -> usize {
    let chars: Vec<char> = input.chars().collect();
    let mut index = 0;
    let mut count = 0;
    while index < chars.len() {
        if chars[index] == '§' && index + 1 < chars.len() {
            if chars[index + 1].eq_ignore_ascii_case(&'x') {
                let mut cursor = index + 2;
                let mut hex = 0;
                while hex < 6 && cursor + 1 < chars.len() && chars[cursor] == '§' {
                    if chars[cursor + 1].is_ascii_hexdigit() {
                        hex += 1;
                        cursor += 2;
                    } else {
                        break;
                    }
                }
                if hex == 6 {
                    index = cursor;
                    continue;
                }
            }
            index += 2;
            continue;
        }
        count += 1;
        index += 1;
    }
    count
}

/// 去掉所有 § 格式码，仅保留可见文本。
pub fn strip_codes(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '§' && index + 1 < chars.len() {
            if chars[index + 1].eq_ignore_ascii_case(&'x') {
                let mut cursor = index + 2;
                let mut hex = 0;
                while hex < 6 && cursor + 1 < chars.len() && chars[cursor] == '§' {
                    if chars[cursor + 1].is_ascii_hexdigit() {
                        hex += 1;
                        cursor += 2;
                    } else {
                        break;
                    }
                }
                if hex == 6 {
                    index = cursor;
                    continue;
                }
            }
            index += 2;
            continue;
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// server.properties 转义。
pub fn escape_server_properties(input: &str) -> String {
    input.replace('§', "\\u00A7")
}

/// 对可见字符做 RGB 渐变；原格式码保留，空白字符不染色。
pub fn gradient_motd(input: &str, from: u32, to: u32) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut visible = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '§' && index + 1 < chars.len() {
            let skip = format_code_len(&chars, index);
            if skip > 0 {
                index += skip;
                continue;
            }
        }
        if !chars[index].is_whitespace() {
            visible.push(index);
        }
        index += 1;
    }
    if visible.is_empty() {
        return input.to_string();
    }
    let from_rgb = [(from >> 24) as u8, (from >> 16) as u8, (from >> 8) as u8];
    let to_rgb = [(to >> 24) as u8, (to >> 16) as u8, (to >> 8) as u8];
    let mut out = String::with_capacity(input.len() + visible.len() * 14);
    let mut visible_index = 0;
    index = 0;
    while index < chars.len() {
        if chars[index] == '§' && index + 1 < chars.len() {
            let skip = format_code_len(&chars, index);
            if skip > 0 {
                out.extend(&chars[index..index + skip]);
                index += skip;
                continue;
            }
        }
        let ch = chars[index];
        if ch.is_whitespace() {
            out.push(ch);
            index += 1;
            continue;
        }
        let t = if visible.len() <= 1 {
            0.0
        } else {
            visible_index as f32 / (visible.len() - 1) as f32
        };
        let rgb = [
            (from_rgb[0] as f32 + (to_rgb[0] as f32 - from_rgb[0] as f32) * t).round() as u8,
            (from_rgb[1] as f32 + (to_rgb[1] as f32 - from_rgb[1] as f32) * t).round() as u8,
            (from_rgb[2] as f32 + (to_rgb[2] as f32 - from_rgb[2] as f32) * t).round() as u8,
        ];
        out.push_str(&format!(
            "§x§{:x}§{:x}§{:x}§{:x}§{:x}§{:x}",
            rgb[0] >> 4,
            rgb[0] & 0xF,
            rgb[1] >> 4,
            rgb[1] & 0xF,
            rgb[2] >> 4,
            rgb[2] & 0xF
        ));
        out.push(ch);
        visible_index += 1;
        index += 1;
    }
    out
}

fn format_code_len(chars: &[char], index: usize) -> usize {
    if chars[index] != '§' || index + 1 >= chars.len() {
        return 0;
    }
    if chars[index + 1].eq_ignore_ascii_case(&'x') {
        let mut cursor = index + 2;
        let mut hex = 0;
        while hex < 6 && cursor + 1 < chars.len() && chars[cursor] == '§' {
            if chars[cursor + 1].is_ascii_hexdigit() {
                hex += 1;
                cursor += 2;
            } else {
                return 0;
            }
        }
        return if hex == 6 { 14 } else { 0 };
    }
    if matches!(chars[index + 1].to_ascii_lowercase(), '0'..='9' | 'a'..='f' | 'k' | 'l' | 'm' | 'n' | 'o' | 'r')
    {
        2
    } else {
        0
    }
}
