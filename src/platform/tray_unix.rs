//! macOS/Linux 系统托盘：NSStatusBar（macOS）与 KSNI/StatusNotifier（Linux）。
//!
//! `tray-icon` 依赖主线程持有托盘对象，因此用 thread-local 保存；菜单事件只写原子标记，
//! 由 Shell 的托盘 watcher 回到 GPUI 主循环执行窗口操作。

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui_kit::Window;
use rust_i18n::t;

use crate::app_assets;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

static AVAILABLE: AtomicBool = AtomicBool::new(false);
static QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);
static SHOW_REQUESTED: AtomicBool = AtomicBool::new(false);

const SHOW_ID: &str = "show";
const QUIT_ID: &str = "quit";

thread_local! {
    static TRAY: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
}

pub(crate) fn available() -> bool {
    AVAILABLE.load(Ordering::Relaxed)
}

pub(crate) fn take_quit_requested() -> bool {
    QUIT_REQUESTED.swap(false, Ordering::AcqRel)
}

pub(crate) fn take_show_requested() -> bool {
    SHOW_REQUESTED.swap(false, Ordering::AcqRel)
}

fn menu() -> Option<Menu> {
    let show_label = t!("common.tray.show");
    let quit_label = t!("common.tray.quit");
    let show = MenuItem::with_id(SHOW_ID, show_label.as_ref(), true, None);
    let quit = MenuItem::with_id(QUIT_ID, quit_label.as_ref(), true, None);
    let menu = Menu::new();
    menu.append(&show).ok()?;
    menu.append(&quit).ok()?;
    Some(menu)
}

fn icon() -> Option<Icon> {
    let bytes = app_assets::embedded("assets/icon.png")?;
    let image = image::load_from_memory(&bytes).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    Icon::from_rgba(image.into_raw(), width, height).ok()
}

fn install_handlers() {
    MenuEvent::set_event_handler(Some(|event: MenuEvent| match event.id.as_ref() {
        SHOW_ID => {
            SHOW_REQUESTED.store(true, Ordering::Release);
        }
        QUIT_ID => {
            QUIT_REQUESTED.store(true, Ordering::Release);
        }
        _ => {}
    }));
    TrayIconEvent::set_event_handler(Some(|event: TrayIconEvent| {
        if matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            }
        ) {
            SHOW_REQUESTED.store(true, Ordering::Release);
        }
    }));
}

/// 创建托盘；没有状态栏/D-Bus 宿主时返回 false，调用方回退为直接退出。
pub(crate) fn start() -> bool {
    if AVAILABLE.load(Ordering::Acquire) {
        return true;
    }
    let Some(menu) = menu() else {
        return false;
    };
    let mut builder = TrayIconBuilder::new()
        .with_id("main")
        .with_menu(Box::new(menu))
        .with_tooltip("Elytra")
        .with_icon_as_template(cfg!(target_os = "macos"))
        .with_menu_on_left_click(cfg!(target_os = "macos"));
    if let Some(icon) = icon() {
        builder = builder.with_icon(icon);
    }
    let Ok(tray) = builder.build() else {
        return false;
    };
    TRAY.with(|slot| {
        *slot.borrow_mut() = Some(tray);
    });
    install_handlers();
    AVAILABLE.store(true, Ordering::Release);
    true
}

/// 语言切换后重建菜单；Windows 每次右键动态生成菜单，不需要此调用。
pub(crate) fn refresh_labels() {
    TRAY.with(|slot| {
        let borrowed = slot.borrow();
        let Some(tray) = borrowed.as_ref() else {
            return;
        };
        if let Some(menu) = menu() {
            tray.set_menu(Some(Box::new(menu)));
        }
    });
}

/// GPUI 没有独立 hide/show API；非 Windows 的“收起到托盘”用最小化保持窗口可恢复。
pub(crate) fn hide_main_window(window: &Window) {
    window.minimize_window();
}
