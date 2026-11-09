//! 系统集成探针：单实例互斥与已有窗口激活。

use std::sync::OnceLock;

use single_instance::SingleInstance;

pub const WINDOW_TITLE: &str = "Elytra";

static INSTANCE: OnceLock<SingleInstance> = OnceLock::new();

/// 返回是否首个实例。非首个实例由调用方激活已有窗口后退出。
pub fn acquire_single_instance(name: &str) -> bool {
    let instance = SingleInstance::new(name).expect("failed to create single-instance mutex");
    let first = instance.is_single();
    let _ = INSTANCE.set(instance);
    first
}

/// 按窗口标题查找并激活已有主窗口。
pub fn focus_existing_window(title: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            FindWindowW, SW_RESTORE, SetForegroundWindow, ShowWindow,
        };
        use windows::core::PCWSTR;

        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let Ok(hwnd) = FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr())) else {
                return false;
            };
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
            true
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = title;
        false
    }
}
