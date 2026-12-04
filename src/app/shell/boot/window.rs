use futures::StreamExt;
use futures::channel::mpsc::UnboundedReceiver;
use gpui_kit::base::Root;
use gpui_kit::*;
use std::sync::Arc;

use crate::app::settings::Settings;
use crate::app::{Escape, NavigateBack, Shell};
use crate::assets;
use crate::platform::{system, tray, window_state};
use crate::ui::theme::{self, size};

pub(crate) fn open(cx: &mut App, settings: Settings, activation_rx: Option<UnboundedReceiver<()>>) {
    init(cx);
    cx.bind_keys([
        KeyBinding::new("alt-left", NavigateBack, None),
        KeyBinding::new("escape", Escape, None),
    ]);
    let theme_mode = settings.theme_mode();
    theme::kit::sync(&settings.theme_palette(theme_mode), theme_mode, cx);
    tray::start();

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
        icon: assets::embedded("assets/icon.png")
            .and_then(|bytes| image::load_from_memory(&bytes).ok())
            .map(|image| Arc::new(image.to_rgba8())),
        window_background: WindowBackgroundAppearance::Transparent,
        // Linux 桌面环境按 app_id 关联 desktop 文件与任务栏图标（X11 同时作为 WM_CLASS）。
        app_id: Some("xyz.bridgefish.elytra".into()),
        is_resizable: true,
        window_min_size: Some(size(px(size::WINDOW_MIN_W), px(size::WINDOW_MIN_H))),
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
            window.focus(&shell.window.focus_handle, cx);
            if shell.jdk.list.is_empty() {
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
}
