//! Windows 托盘：隐藏主窗口后仍驻留，左键恢复，菜单显示/退出。
//! 托盘线程只创建一个隐藏消息窗口；主窗口通过标题查找，不跨线程持有 GPUI 句柄。

#![cfg(windows)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};
use windows::Win32::UI::Shell::{
    ExtractIconExW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GetCursorPos, GetMessageW, HICON, HMENU, IDI_APPLICATION, IsIconic, LoadIconW, MF_STRING,
    PostMessageW, RegisterClassW, SW_HIDE, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage, WM_APP, WM_CLOSE, WM_COMMAND,
    WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW, WS_OVERLAPPED,
};
use windows::core::{PCWSTR, w};

static AVAILABLE: AtomicBool = AtomicBool::new(false);
static QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);

const WM_TRAYICON: u32 = WM_APP + 1;
const CMD_SHOW: usize = 1;
const CMD_QUIT: usize = 2;
const WINDOW_TITLE: &str = "Elytra";

pub(crate) fn available() -> bool {
    AVAILABLE.load(Ordering::Relaxed)
}

pub(crate) fn take_quit_requested() -> bool {
    QUIT_REQUESTED.swap(false, Ordering::AcqRel)
}

/// Windows 托盘直接恢复 HWND；Shell 不消费显示请求。
pub(crate) fn take_show_requested() -> bool {
    false
}

/// Windows 菜单在右键时动态读取当前语言。
pub(crate) fn refresh_labels() {}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn main_window() -> Option<HWND> {
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    let title = wide(WINDOW_TITLE);
    unsafe { FindWindowW(PCWSTR::null(), PCWSTR(title.as_ptr())).ok() }
}

pub(crate) fn hide_main_window(_window: &gpui_kit::Window) {
    if let Some(hwnd) = main_window() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
}

fn show_main_window() {
    if let Some(hwnd) = main_window() {
        unsafe {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            } else {
                let _ = ShowWindow(hwnd, SW_SHOW);
            }
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

fn request_quit() {
    QUIT_REQUESTED.store(true, Ordering::Release);
    if let Some(hwnd) = main_window() {
        unsafe {
            let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

unsafe extern "system" fn wndproc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_TRAYICON => {
            let event = (lparam.0 as u32) & 0xFFFF;
            if event == WM_LBUTTONUP {
                show_main_window();
            } else if event == WM_RBUTTONUP {
                unsafe {
                    show_menu(hwnd);
                }
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            match wparam.0 & 0xFFFF {
                CMD_SHOW => show_main_window(),
                CMD_QUIT => request_quit(),
                _ => {}
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe {
                windows::Win32::UI::WindowsAndMessaging::PostQuitMessage(0);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

unsafe fn show_menu(hwnd: HWND) {
    let Ok(menu) = (unsafe { CreatePopupMenu() }) else {
        return;
    };
    let show = wide(&rust_i18n::t!("common.tray.show"));
    let quit = wide(&rust_i18n::t!("common.tray.quit"));
    let _ = unsafe { AppendMenuW(menu, MF_STRING, CMD_SHOW, PCWSTR(show.as_ptr())) };
    let _ = unsafe { AppendMenuW(menu, MF_STRING, CMD_QUIT, PCWSTR(quit.as_ptr())) };
    let mut point = POINT::default();
    let _ = unsafe { GetCursorPos(&mut point) };
    unsafe {
        let _ = SetForegroundWindow(hwnd);
        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            point.x,
            point.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
        match command.0 as usize {
            CMD_SHOW => show_main_window(),
            CMD_QUIT => request_quit(),
            _ => {}
        }
    }
}

/// 启动托盘线程；等待初始化结果，失败时返回 false（调用方回退为直接退出）。
pub(crate) fn start() -> bool {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        let Ok(instance) = GetModuleHandleW(None) else {
            let _ = tx.send(false);
            return;
        };
        let instance = HINSTANCE(instance.0);
        let class_name = w!("ElytraTrayWindow");
        let window_class = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassW(&window_class);
        let Ok(hwnd) = CreateWindowExW(
            Default::default(),
            class_name,
            w!("ElytraTray"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            HWND::default(),
            HMENU::default(),
            instance,
            None,
        ) else {
            let _ = tx.send(false);
            return;
        };
        let mut exe_path = [0u16; 260];
        let exe_len = GetModuleFileNameW(HINSTANCE::default(), &mut exe_path) as usize;
        let mut exe_icon = HICON::default();
        let icon = if exe_len > 0
            && ExtractIconExW(
                PCWSTR(exe_path[..exe_len].as_ptr()),
                0,
                Some(&mut exe_icon),
                None,
                1,
            ) > 0
        {
            Some(exe_icon)
        } else {
            LoadIconW(HINSTANCE::default(), IDI_APPLICATION).ok()
        };
        let mut data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_TRAYICON,
            hIcon: icon.unwrap_or_default(),
            ..Default::default()
        };
        let tip: Vec<u16> = "Elytra".encode_utf16().collect();
        data.szTip[..tip.len()].copy_from_slice(&tip);
        if !Shell_NotifyIconW(NIM_ADD, &data).as_bool() {
            let _ = tx.send(false);
            return;
        }
        AVAILABLE.store(true, Ordering::Release);
        let _ = tx.send(true);

        let mut message = Default::default();
        while GetMessageW(&mut message, HWND::default(), 0, 0).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        AVAILABLE.store(false, Ordering::Release);
    });
    rx.recv_timeout(std::time::Duration::from_millis(800))
        .unwrap_or(false)
}
