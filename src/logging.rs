//! 启动器日志：沿用 core 的文件重定向，但过滤 GPUI 的高频 INFO 日志。

use std::fmt::Write as _;
use std::path::Path;

struct LauncherLogger;

impl log::Log for LauncherLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Warn || !is_gpui_target(metadata.target())
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        eprintln!("{}", format_record(record));
    }

    fn flush(&self) {}
}

fn format_record(record: &log::Record<'_>) -> String {
    let ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
    // git/registry 依赖由 rustc 以绝对路径编译，file!() 会带出构建机路径与用户名；
    // target 已是完整模块路径，取文件名足以定位。
    let file = record
        .file()
        .and_then(|file| Path::new(file).file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("?");
    let mut line = String::new();
    let _ = write!(
        line,
        "[{ts}] [{level:<5}] [{target}] {file}:{line_no} {args}",
        level = record.level(),
        target = record.target(),
        line_no = record.line().unwrap_or(0),
        args = record.args(),
    );
    line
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
    use super::{format_record, is_gpui_target};

    #[test]
    fn only_gpui_targets_are_suppressed() {
        assert!(is_gpui_target("gpui"));
        assert!(is_gpui_target("gpui::window::a11y"));
        assert!(is_gpui_target("gpui_windows::directx_devices"));
        assert!(!is_gpui_target("elytra_domain::game::version"));
    }

    #[test]
    fn absolute_dependency_path_logs_only_file_name() {
        let record = log::Record::builder()
            .args(format_args!("请求开始"))
            .level(log::Level::Warn)
            .target("elytra_domain::game::version::source")
            .file(Some(
                "/home/Fish/.cargo/git/checkouts/elytra-core/hash/crates/domain/src/source.rs",
            ))
            .line(Some(139))
            .build();
        let line = format_record(&record);
        assert!(line.contains("source.rs:139"), "应只保留文件名: {line}");
        assert!(!line.contains(".cargo"), "不得带出构建机绝对路径: {line}");
        assert!(line.contains("[elytra_domain::game::version::source]"));
    }
}
