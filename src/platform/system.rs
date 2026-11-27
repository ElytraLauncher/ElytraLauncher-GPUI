//! 系统集成：单实例互斥与已有窗口激活。
//!
//! Windows 通过窗口标题找 HWND；macOS/Linux 通过配置目录内的 Unix socket 通知首个
//! 实例激活窗口，避免依赖平台专用的窗口枚举 API。

use std::sync::OnceLock;

use single_instance::SingleInstance;

pub const WINDOW_TITLE: &str = "Elytra";

static INSTANCE: OnceLock<SingleInstance> = OnceLock::new();

#[cfg(unix)]
static ACTIVATION_TX: OnceLock<futures::channel::mpsc::UnboundedSender<()>> = OnceLock::new();

#[cfg(target_os = "macos")]
fn instance_key(name: &str) -> String {
    let dir = elytra_domain::util::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!("{name}.lock"))
        .to_string_lossy()
        .into_owned()
}

#[cfg(not(target_os = "macos"))]
fn instance_key(name: &str) -> String {
    name.to_string()
}

/// 返回是否首个实例。非首个实例由调用方激活已有窗口后退出。
pub fn acquire_single_instance(name: &str) -> bool {
    let instance =
        SingleInstance::new(&instance_key(name)).expect("failed to create single-instance mutex");
    let first = instance.is_single();
    let _ = INSTANCE.set(instance);
    first
}

#[cfg(unix)]
fn activation_socket_path() -> std::path::PathBuf {
    elytra_domain::util::config_dir().join("instance-activate.sock")
}

/// 首个实例在 GPUI 主循环中消费该通道；收到消息后激活主窗口。
pub fn start_activation_listener() -> Option<futures::channel::mpsc::UnboundedReceiver<()>> {
    #[cfg(unix)]
    {
        use std::os::unix::net::UnixListener;

        let path = activation_socket_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path).ok()?;
        let (tx, rx) = futures::channel::mpsc::unbounded();
        let _ = ACTIVATION_TX.set(tx.clone());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if stream.is_err() {
                    continue;
                }
                let _ = tx.unbounded_send(());
            }
        });
        Some(rx)
    }
    #[cfg(not(unix))]
    {
        None
    }
}

#[cfg(unix)]
fn request_activation() -> bool {
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    // 首个实例可能仍在启动、尚未绑定监听 socket；短暂重试覆盖这个窗口。
    for _ in 0..20 {
        if let Ok(mut stream) = UnixStream::connect(activation_socket_path()) {
            let _ = stream.write_all(b"show");
            return true;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    false
}

/// 激活已有主窗口：Windows 按标题查找；macOS/Linux 通过单实例 socket 通知。
pub fn focus_existing_window(title: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            FindWindowW, IsIconic, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
        };
        use windows::core::PCWSTR;

        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let Ok(hwnd) = FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr())) else {
                return false;
            };
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            } else {
                let _ = ShowWindow(hwnd, SW_SHOW);
            }
            let _ = SetForegroundWindow(hwnd);
            true
        }
    }
    #[cfg(unix)]
    {
        let _ = title;
        request_activation()
    }
    #[cfg(not(any(target_os = "windows", unix)))]
    {
        let _ = title;
        false
    }
}
