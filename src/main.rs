#![windows_subsystem = "windows"]

//! Elytra 的 GPUI 重写：入口、i18n、单实例与窗口。

#[macro_use]
mod macros;
mod app;
mod core;
mod platform;
mod ui;

use std::sync::Arc;

use gpui_kit::component::Root;
use gpui_kit::*;

use app::{Escape, NavigateBack, Shell};
use core::config::settings::Settings;
use platform::system;
use ui::theme::*;

rust_i18n::i18n!("locales", fallback = "zh-CN");

fn main() {
    // core 是进程级单例；在读取配置、调用下载/认证前完成身份与运行时注入。
    let _ = elytra_domain::host::init(elytra_domain::host::Config {
        identity: elytra_domain::host::Identity {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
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

    application().with_assets(assets::AllAssets).run(|cx| {
        init(cx);
        cx.bind_keys([
            KeyBinding::new("alt-left", NavigateBack, None),
            KeyBinding::new("escape", Escape, None),
        ]);
        let theme_mode = settings.theme_mode();
        ui::theme::kit::sync(settings.theme_kind().palette(theme_mode), theme_mode, cx);

        // 系统“动画效果”关闭时 GPUI 会把 with_animation 渲染成终态；应用内动画独立于系统开关
        cx.set_reduce_motion(false);
        cx.set_app_identity("xyz.bridgefish.elytra.probe", "Elytra Probe");
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some(system::WINDOW_TITLE.into()),
                appears_transparent: true,
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(
                cx.primary_display()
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
                    }),
            )),
            icon: image::open("assets/icon.png")
                .ok()
                .map(|image| Arc::new(image.to_rgba8())),
            window_background: WindowBackgroundAppearance::Transparent,
            is_resizable: true,
            window_min_size: Some(size(px(size::WINDOW_W), px(size::WINDOW_H))),
            is_movable: true,
            is_minimizable: true,
            app_owns_titlebar_drag: true,
            ..Default::default()
        };
        open_window(options, cx, |window, cx| {
            let shell = cx.new(|cx| Shell::new(window, cx, settings));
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
                // 原样迁移自 Tauri 的模块（文案保持源项目风格，不参与本门禁）
                const MIGRATED: [&str; 15] = [
                    "/loader/",
                    "/download/",
                    "/community/",
                    "/game/version_meta.rs",
                    "/game/version_source.rs",
                    "/game/resource_extract.rs",
                    "/game/resource_library.rs",
                    "/platform/process.rs",
                    "/util/path.rs",
                    "/util/dirs.rs",
                    "/util/time.rs",
                    "/install/task_model.rs",
                    "/config/secrets.rs",
                    "/config/download.rs",
                    "/jdk/model.rs",
                ];
                let path_text = path.to_string_lossy().replace('\\', "/");
                if MIGRATED.iter().any(|name| path_text.contains(name)) {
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
}
