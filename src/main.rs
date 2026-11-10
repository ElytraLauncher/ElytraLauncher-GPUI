#![windows_subsystem = "windows"]

//! Elytra 的 GPUI 重写：入口、i18n、单实例与窗口。

mod app;
mod core;
mod platform;
mod ui;

use std::sync::Arc;

use gpui_kit::component::Root;
use gpui_kit::*;

use app::{NavigateBack, Shell};
use core::settings::Settings;
use platform::system;
use ui::theme::*;

rust_i18n::i18n!("locales", fallback = "zh-CN");

fn main() {
    let settings = Settings::load();
    let locale = settings.locale().to_string();
    rust_i18n::set_locale(&locale);

    if !system::acquire_single_instance("elytra-gpui-probe") {
        system::focus_existing_window(system::WINDOW_TITLE);
        std::process::exit(0);
    }

    application().with_assets(assets::AllAssets).run(|cx| {
        init(cx);
        cx.bind_keys([KeyBinding::new("alt-left", NavigateBack, None)]);
        install_input_theme(cx, &settings);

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
                        Bounds::centered_at(center, size(px(WINDOW_W), px(WINDOW_H)))
                    })
                    .unwrap_or_else(|| {
                        Bounds::centered(None, size(px(WINDOW_W), px(WINDOW_H)), cx)
                    }),
            )),
            icon: image::open("assets/icon.png")
                .ok()
                .map(|image| Arc::new(image.to_rgba8())),
            window_background: WindowBackgroundAppearance::Transparent,
            is_resizable: false,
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

fn install_input_theme(cx: &mut gpui_kit::App, settings: &Settings) {
    let palette = *settings.theme_kind().palette();
    let theme = gpui_kit::component::Theme::global_mut(cx);
    theme.colors.input = rgba(palette.border_default).into();
    theme.colors.ring = rgba(palette.brand).into();
    theme.colors.border = rgba(palette.border_default).into();
    theme.colors.background = rgba(palette.surface_card).into();
    theme.colors.muted_foreground = rgba(palette.text_tertiary).into();
    theme.colors.primary = rgba(palette.brand).into();
    theme.colors.primary_foreground = rgba(0xFFFFFFFF).into();
    theme.colors.slider_bar = rgba(palette.brand).into();
    theme.colors.slider_thumb = rgba(0xFFFFFFFF).into();
    theme.focus_ring = false;
    theme.tokens = (&theme.colors).into();
    theme.scrollbar_mode = gpui_kit::base::ScrollbarMode::Always;
    let mut highlight = (*theme.highlight_theme).clone();
    highlight.style.editor_background = Some(rgba(palette.surface_card).into());
    theme.highlight_theme = std::sync::Arc::new(highlight);
    theme.tokens = (&theme.colors).into();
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
