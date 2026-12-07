#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

//! Elytra 的 GPUI 重写：入口、i18n、单实例与窗口。

mod app;
mod assets;
mod logging;
mod mc;
mod platform;
mod ui;

use std::path::Path;

use gpui_kit::*;

use app::settings::Settings;
use platform::system;

rust_i18n::i18n!("locales", fallback = "zh-CN");

/// 构建期从 `.env` 注入；缺失时回退到运行时环境变量与 `.env` 文件。
const CURSEFORGE_API_KEY: Option<&str> = option_env!("ELYTRA_CURSEFORGE_API_KEY");

/// CurseForge Key 解析顺序：运行时环境变量 → 运行时 `.env` → 构建期注入。
/// 运行期读取让 `cargo run` 不必依赖构建脚本的 mtime 判定。
fn curseforge_api_key() -> Option<String> {
    if let Ok(value) = std::env::var("ELYTRA_CURSEFORGE_API_KEY") {
        let value = value.trim().to_string();
        if !value.is_empty() {
            return Some(value);
        }
    }
    let mut candidates = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join(".env")];
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join(".env"));
    }
    if let Some(value) = candidates
        .iter()
        .find_map(|path| dotenv_value(path, "ELYTRA_CURSEFORGE_API_KEY"))
    {
        return Some(value);
    }
    CURSEFORGE_API_KEY
        .map(str::to_string)
        .filter(|value| !value.trim().is_empty())
}

fn dotenv_value(path: &Path, name: &str) -> Option<String> {
    parse_dotenv_value(&std::fs::read_to_string(path).ok()?, name)
}

fn parse_dotenv_value(content: &str, name: &str) -> Option<String> {
    content.lines().find_map(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return None;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let (key, value) = line.split_once('=')?;
        if key.trim() != name {
            return None;
        }
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .or_else(|| {
                value
                    .strip_prefix('\'')
                    .and_then(|value| value.strip_suffix('\''))
            })
            .unwrap_or(value);
        let value = value.trim();
        (!value.is_empty()).then(|| value.to_string())
    })
}

fn main() {
    // core 是进程级单例；必须先注入身份与运行时路径。
    // logging::init_file_logging 会读取配置目录，进而锁定 host::config()，
    // 因此 host::init 必须早于日志初始化，否则 CurseForge Key 会被默认配置覆盖。
    let _ = elytra_domain::host::init(elytra_domain::host::Config {
        identity: elytra_domain::host::Identity {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            curseforge_key: curseforge_api_key(),
            ..Default::default()
        },
        ..Default::default()
    });
    logging::init();
    let core_runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("core tokio runtime");
    elytra_domain::util::set_handle(core_runtime.handle().clone());

    let settings = Settings::load();
    let locale = settings.locale().to_string();
    rust_i18n::set_locale(&locale);

    if !system::acquire_single_instance("elytra-gpui-probe") {
        system::focus_existing_window(system::WINDOW_TITLE);
        std::process::exit(0);
    }
    let activation_rx = system::start_activation_listener();

    application().with_assets(assets::AppAssets).run(|cx| {
        app::shell::boot::window::open(cx, settings, activation_rx);
    });
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn no_bare_chinese_in_sources() {
        fn scan(dir: &Path, out: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    scan(&path, out);
                    continue;
                }
                if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                    continue;
                }
                // 数据表（物品/实体/效果中文名）不是 UI 文案
                if path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with("_data.rs"))
                {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                for (index, line) in text.lines().enumerate() {
                    if line.trim_start().starts_with("#[cfg(test)]") {
                        break;
                    }
                    let code = line.split("//").next().unwrap_or("");
                    if code.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) {
                        out.push(format!("{}:{}: {}", path.display(), index + 1, line.trim()));
                    }
                }
            }
        }

        let mut hits = Vec::new();
        scan(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut hits,
        );
        assert!(
            hits.is_empty(),
            "发现裸中文文案，请改走 t!()：\n{}",
            hits.join("\n")
        );
    }

    #[test]
    fn no_raw_layout_dimensions() {
        const PROPS: &[&str] = &[
            ".w(px(",
            ".h(px(",
            ".size(px(",
            ".min_w(px(",
            ".max_w(px(",
            ".min_h(px(",
            ".max_h(px(",
            ".gap(px(",
            ".gap_x(px(",
            ".gap_y(px(",
            ".p(px(",
            ".px(px(",
            ".py(px(",
            ".pt(px(",
            ".pb(px(",
            ".pl(px(",
            ".pr(px(",
            ".m(px(",
            ".mx(px(",
            ".my(px(",
            ".mt(px(",
            ".mb(px(",
            ".ml(px(",
            ".mr(px(",
            ".top(px(",
            ".right(px(",
            ".bottom(px(",
            ".left(px(",
            ".rounded(px(",
            ".rounded_tl(px(",
            ".rounded_tr(px(",
            ".rounded_bl(px(",
            ".rounded_br(px(",
        ];

        fn scan(dir: &Path, root: &Path, hits: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    scan(&path, root, hits);
                    continue;
                }
                if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                    continue;
                }
                let relative = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                for (index, line) in text.lines().enumerate() {
                    let code = line.split("//").next().unwrap_or("");
                    let fixed = PROPS.iter().any(|needle| {
                        code.match_indices(needle).any(|(offset, _)| {
                            let rest = &code[offset + needle.len()..];
                            let Some(end) = rest.find(')') else {
                                return false;
                            };
                            rest[..end]
                                .trim()
                                .parse::<f32>()
                                .is_ok_and(|value| value != 0.0)
                        })
                    });
                    if fixed {
                        hits.push(format!("{relative}:{}: {}", index + 1, line.trim()));
                    }
                }
            }
        }

        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut hits = Vec::new();
        scan(&root.join("src/ui"), root, &mut hits);
        scan(&root.join("src/app"), root, &mut hits);
        assert!(
            hits.is_empty(),
            "布局尺寸/间距/偏移请改用 theme token 或局部常量：\n{}",
            hits.join("\n")
        );
    }

    #[test]
    fn static_i18n_keys_exist_in_both_locales() {
        use std::collections::HashSet;

        fn flatten(value: &toml::Value, prefix: &str, out: &mut HashSet<String>) {
            if let Some(table) = value.as_table() {
                for (key, child) in table {
                    let full = if prefix.is_empty() {
                        key.clone()
                    } else {
                        format!("{prefix}.{key}")
                    };
                    if child.is_table() {
                        flatten(child, &full, out);
                    } else {
                        out.insert(full);
                    }
                }
            }
        }

        fn scan(dir: &Path, out: &mut HashSet<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    scan(&path, out);
                    continue;
                }
                if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                    continue;
                }
                // 测试代码自身包含 "t!(\"" 字面量，跳过 main.rs 防止自扫描。
                if path.file_name().and_then(|name| name.to_str()) == Some("main.rs") {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                for line in text.lines() {
                    let mut rest = line;
                    while let Some(index) = rest.find("t!(\"") {
                        let after = &rest[index + 4..];
                        let key: String = after
                            .chars()
                            .take_while(|c| {
                                c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')
                            })
                            .collect();
                        if key.contains('.') && !key.ends_with('.') {
                            out.insert(key);
                        }
                        rest = after;
                    }
                }
            }
        }

        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let zh: toml::Value =
            toml::from_str(&std::fs::read_to_string(root.join("locales/zh-CN.toml")).unwrap())
                .unwrap();
        let en: toml::Value =
            toml::from_str(&std::fs::read_to_string(root.join("locales/en-US.toml")).unwrap())
                .unwrap();
        let mut zh_keys = HashSet::new();
        let mut en_keys = HashSet::new();
        flatten(&zh, "", &mut zh_keys);
        flatten(&en, "", &mut en_keys);
        let mut used = HashSet::new();
        scan(&root.join("src"), &mut used);
        used.extend(elytra_domain::i18n::keys().map(str::to_string));
        let mut missing: Vec<&String> = used
            .iter()
            .filter(|key| !zh_keys.contains(*key) || !en_keys.contains(*key))
            .collect();
        missing.sort();
        assert!(
            missing.is_empty(),
            "i18n keys missing from locales: {}",
            missing
                .iter()
                .map(|key| key.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );

        let mut unbalanced: Vec<&String> = zh_keys.symmetric_difference(&en_keys).collect();
        unbalanced.sort();
        assert!(
            unbalanced.is_empty(),
            "i18n keys 在 zh-CN / en-US 不一致: {}",
            unbalanced
                .iter()
                .map(|key| key.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}

#[cfg(test)]
mod dotenv_tests {
    use super::parse_dotenv_value;

    #[test]
    fn parses_plain_and_export_lines() {
        let content = "ELYTRA_KEY=abc\nOTHER=x\n";
        assert_eq!(
            parse_dotenv_value(content, "ELYTRA_KEY").as_deref(),
            Some("abc")
        );
        let content = "export ELYTRA_KEY=abc\n";
        assert_eq!(
            parse_dotenv_value(content, "ELYTRA_KEY").as_deref(),
            Some("abc")
        );
    }

    #[test]
    fn strips_matching_quotes_and_whitespace() {
        let content = " ELYTRA_KEY = \"  abc  \" \n";
        assert_eq!(
            parse_dotenv_value(content, "ELYTRA_KEY").as_deref(),
            Some("abc")
        );
        let content = "ELYTRA_KEY='abc'\n";
        assert_eq!(
            parse_dotenv_value(content, "ELYTRA_KEY").as_deref(),
            Some("abc")
        );
    }

    #[test]
    fn ignores_comments_other_keys_and_empty_values() {
        let content = "# ELYTRA_KEY=abc\nOTHER=def\nELYTRA_KEY=\n";
        assert_eq!(parse_dotenv_value(content, "ELYTRA_KEY"), None);
        assert_eq!(parse_dotenv_value("ELYTRA_KEY=abc\n", "OTHER"), None);
    }
}
