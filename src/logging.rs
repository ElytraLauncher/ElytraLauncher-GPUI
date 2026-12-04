//! 启动器日志：沿用 core 的文件重定向，但过滤 GPUI 的高频 INFO 日志。

use std::fmt::Write as _;

struct LauncherLogger;

impl log::Log for LauncherLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Warn || !is_gpui_target(metadata.target())
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let mut line = String::new();
        let _ = write!(
            line,
            "[{ts}] [{level:<5}] [{target}] {file}:{line_no} {args}",
            level = record.level(),
            target = record.target(),
            file = record.file().unwrap_or("?"),
            line_no = record.line().unwrap_or(0),
            args = record.args(),
        );
        eprintln!("{line}");
    }

    fn flush(&self) {}
}

fn is_gpui_target(target: &str) -> bool {
    target == "gpui" || target.starts_with("gpui::") || target.starts_with("gpui_")
}

/// 安装日志：先重定向到 launcher.log，再安装带过滤的 logger。
pub(crate) fn init() {
    elytra_domain::logging::init_file_logging();
    let _ = log::set_logger(&LauncherLogger);
    log::set_max_level(log::LevelFilter::Info);
}

#[cfg(test)]
mod tests {
    use super::is_gpui_target;

    #[test]
    fn only_gpui_targets_are_suppressed() {
        assert!(is_gpui_target("gpui"));
        assert!(is_gpui_target("gpui::window::a11y"));
        assert!(is_gpui_target("gpui_windows::directx_devices"));
        assert!(!is_gpui_target("elytra_domain::game::version"));
    }
}
