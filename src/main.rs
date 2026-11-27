#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

//! Elytra 的 GPUI 重写：入口、i18n、单实例与窗口。

mod app;
mod app_assets;
mod platform;
mod tools;
mod ui;

use std::sync::Arc;

use futures::StreamExt;
use gpui_kit::component::Root;
use gpui_kit::*;

use app::settings::Settings;
use app::{Escape, NavigateBack, Shell};
use platform::system;
use platform::window_state;
use ui::theme::*;

rust_i18n::i18n!("locales", fallback = "zh-CN");

/// 构建期从 `.env` 注入；缺失时回退到用户 key。
const CURSEFORGE_API_KEY: Option<&str> = option_env!("ELYTRA_CURSEFORGE_API_KEY");

fn main() {
    elytra_domain::logging::init();
    // core 是进程级单例；在读取配置、调用下载/认证前完成身份与运行时注入。
    let _ = elytra_domain::host::init(elytra_domain::host::Config {
        identity: elytra_domain::host::Identity {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            curseforge_key: CURSEFORGE_API_KEY.map(str::to_string),
            ..Default::default()
        },
        ..Default::default()
    });
    let _core_runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("core tokio runtime");
    elytra_domain::util::set_handle(_core_runtime.handle().clone());

    let settings = Settings::load();
    let locale = settings.locale().to_string();
    rust_i18n::set_locale(&locale);

    if !system::acquire_single_instance("elytra-gpui-probe") {
        system::focus_existing_window(system::WINDOW_TITLE);
        std::process::exit(0);
    }
    let activation_rx = system::start_activation_listener();

    application().with_assets(app_assets::AppAssets).run(|cx| {
        init(cx);
        cx.bind_keys([
            KeyBinding::new("alt-left", NavigateBack, None),
            KeyBinding::new("escape", Escape, None),
        ]);
        let theme_mode = settings.theme_mode();
        ui::theme::kit::sync(settings.theme_kind().palette(theme_mode), theme_mode, cx);
        platform::tray::start();

        // 系统“动画效果”关闭时 GPUI 会把 with_animation 渲染成终态；应用内动画独立于系统开关
        cx.set_reduce_motion(false);
        cx.set_app_identity("xyz.bridgefish.elytra", "Elytra");
        let saved_window = window_state::load();
        let default_bounds = cx
            .primary_display()
            .map(|display| {
                let screen = display.bounds();
                let visible = display.visible_bounds();
                let center = point(
                    screen.center().x - visible.origin.x,
                    screen.center().y - visible.origin.y,
                );
                Bounds::centered_at(center, size(px(size::WINDOW_W), px(size::WINDOW_H)))
            })
            .unwrap_or_else(|| {
                Bounds::centered(None, size(px(size::WINDOW_W), px(size::WINDOW_H)), cx)
            });
        let window_bounds = saved_window
            .map(|state| state.bounds())
            .filter(|candidate| {
                cx.displays().iter().any(|display| {
                    let visible = display.visible_bounds();
                    let overlap = candidate.intersect(&visible);
                    f32::from(overlap.size.width) > 1.0 && f32::from(overlap.size.height) > 1.0
                })
            })
            .unwrap_or(default_bounds);
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some(system::WINDOW_TITLE.into()),
                appears_transparent: true,
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(window_bounds)),
            icon: app_assets::embedded("assets/icon.png")
                .and_then(|bytes| image::load_from_memory(&bytes).ok())
                .map(|image| Arc::new(image.to_rgba8())),
            window_background: WindowBackgroundAppearance::Transparent,
            is_resizable: true,
            window_min_size: Some(size(px(900.0), px(560.0))),
            is_movable: true,
            is_minimizable: true,
            app_owns_titlebar_drag: true,
            ..Default::default()
        };
        open_window(options, cx, move |window, cx| {
            let shell = cx.new(|cx| Shell::new(window, cx, settings));
            if let Some(mut activation_rx) = activation_rx {
                cx.spawn(async move |cx| {
                    while activation_rx.next().await.is_some() {
                        cx.update(|cx| {
                            if let Some(window) = cx.active_window() {
                                let _ = window.update(cx, |_, window, _| window.activate_window());
                            }
                        });
                    }
                })
                .detach();
            }
            let back_target = shell.downgrade();
            cx.on_action(move |_: &NavigateBack, cx| {
                let _ = back_target.update(cx, |shell, cx| shell.navigate_back(cx));
            });
            shell.update(cx, |shell, cx| {
                window.focus(&shell.focus_handle, cx);
                if shell.jdk_list.is_empty() {
                    shell.refresh_jdks(cx);
                }
            });
            let close_target = shell.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                window_state::save(window.window_bounds());
                close_target
                    .update(cx, |shell, cx| shell.should_window_close(window, cx))
                    .unwrap_or(true)
            });
            if saved_window.is_some_and(|state| state.maximized) {
                window.zoom_window();
            }
            cx.new(|cx| Root::new(shell, window, cx))
        })
        .expect("Failed to open window");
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
    }
}
