/// 后端 `CoreError` 文本 → 可显示文本：翻译 `@i18n:` 键、保留技术细节。
pub(crate) fn format_error_text(raw: &str) -> String {
    use elytra_domain::error::CoreError;
    let error = CoreError::from_legacy(raw);
    let fallback = error.fallback().to_string();
    if let Some(key) = error.key() {
        let translated = rust_i18n::t!(key).to_string();
        if translated == key {
            fallback
        } else {
            let mut text = translated;
            for (name, value) in error.params() {
                let value = percent_decode(value);
                text = text
                    .replace(&format!("%{{{name}}}"), &value)
                    .replace(&format!("{{{{{name}}}}}"), &value);
            }
            text
        }
    } else {
        fallback
    }
}

/// 同 [`format_error_text`]，但保留协议中的技术细节，适合表单内联错误。
pub(crate) fn format_error_full(raw: &str) -> String {
    let error = elytra_domain::error::CoreError::from_legacy(raw);
    let summary = format_error_text(raw);
    match error.detail().map(str::trim) {
        Some(detail) if !detail.is_empty() => format!("{summary}\n{detail}"),
        _ => summary,
    }
}

/// 同 [`format_error_full`]，但细节里嵌套的 `@i18n:` 子错误也逐层翻译，
/// 供弹窗细节区展示；协议标记不得露出到界面。
pub(crate) fn format_error_chain(raw: &str) -> String {
    let error = elytra_domain::error::CoreError::from_legacy(raw);
    let summary = format_error_text(raw);
    match error.detail().map(str::trim) {
        Some(detail) if !detail.is_empty() => {
            let rest = if detail.starts_with("@i18n:") {
                format_error_chain(detail)
            } else {
                detail.to_string()
            };
            format!("{summary}\n{rest}")
        }
        _ => summary,
    }
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                let hex = |byte: u8| match byte {
                    b'0'..=b'9' => Some(byte - b'0'),
                    b'a'..=b'f' => Some(byte - b'a' + 10),
                    b'A'..=b'F' => Some(byte - b'A' + 10),
                    _ => None,
                };
                if let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2])) {
                    out.push(high * 16 + low);
                    index += 3;
                    continue;
                }
                out.push(bytes[index]);
                index += 1;
            }
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// 字节数转可读大小（B/KB/MB/GB）。
pub(crate) fn fmt_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// 下载量缩写（1.2K / 3.4M）。
pub(crate) fn fmt_count(value: u64) -> String {
    if rust_i18n::locale().starts_with("zh") {
        if value >= 100_000_000 {
            rust_i18n::t!(
                "download.search.countYi",
                value = format!("{:.1}", value as f64 / 100_000_000.0)
            )
            .to_string()
        } else if value >= 10_000 {
            rust_i18n::t!(
                "download.search.countWan",
                value = format!("{:.1}", value as f64 / 10_000.0)
            )
            .to_string()
        } else {
            value.to_string()
        }
    } else if value >= 1_000_000 {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    } else if value >= 1_000 {
        format!("{:.1}K", value as f64 / 1_000.0)
    } else {
        value.to_string()
    }
}

/// Unix 秒 → 本地时间 `YYYY-MM-DD HH:MM`（旧版 lastPlayed 的展示格式）。
pub(crate) fn fmt_unix(seconds: u64) -> String {
    chrono::DateTime::from_timestamp(seconds as i64, 0)
        .map(|time| {
            time.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

/// ISO 8601 → `YYYY-MM-DD HH:MM:SS`（仅展示用，缺失时原样返回）。
pub(crate) fn fmt_datetime(value: &str) -> String {
    if value.len() >= 19 && value.as_bytes().get(10) == Some(&b'T') {
        format!("{} {}", &value[..10], &value[11..19])
    } else if value.len() >= 19 && value.as_bytes().get(10) == Some(&b' ') {
        value[..19].to_string()
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::{format_error_chain, format_error_full, format_error_text};

    /// locale 是进程级状态，并行测试必须串行切换，否则互相污染。
    static LOCALE_LOCK: Mutex<()> = Mutex::new(());

    fn with_locale(locale: &str, f: impl FnOnce() -> String) -> String {
        let _guard = LOCALE_LOCK.lock().unwrap_or_else(|err| err.into_inner());
        rust_i18n::set_locale(locale);
        f()
    }

    #[test]
    fn keyed_network_error_is_localized() {
        let text = with_locale("zh-CN", || {
            format_error_text(
                "@i18n:errors.network\n请求失败\nerror sending request for url (https://example.com)",
            )
        });
        assert_eq!(text, "网络请求失败");
    }

    #[test]
    fn dotted_network_key_is_localized() {
        let text = with_locale("zh-CN", || {
            format_error_text("@i18n:errors.network.emptyBody\n响应内容为空")
        });
        assert_eq!(text, "服务器返回了空内容");
    }

    #[test]
    fn static_core_key_is_localized_in_en() {
        let text = with_locale("en-US", || {
            format_error_text("@i18n:errors.loader.javaMissing\n未检测到 Java 环境")
        });
        assert_eq!(text, "No Java runtime detected");
    }

    #[test]
    fn nested_keyed_chain_is_localized() {
        let text = with_locale("zh-CN", || {
            format_error_chain(
                "@i18n:errors.version.read\n获取 version json 失败\n@i18n:errors.network\n请求失败\nerror sending request for url (https://example.com)",
            )
        });
        assert_eq!(
            text,
            "读取版本信息失败\n网络请求失败\nerror sending request for url (https://example.com)"
        );
    }

    #[test]
    fn keyed_error_full_keeps_detail() {
        let text = with_locale("zh-CN", || {
            format_error_full(
                "@i18n:errors.login.failed\n登录失败\n用户名或密码错误。 Incorrect username or password.",
            )
        });
        assert_eq!(
            text,
            "登录失败\n用户名或密码错误。 Incorrect username or password."
        );
    }
}
