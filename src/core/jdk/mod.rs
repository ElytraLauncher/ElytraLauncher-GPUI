//! JDK 扫描：复用 `elytra-domain` 的扫描器，保留本地文件夹选择入口。

pub(crate) mod download;
pub(crate) mod loader_stub;
pub(crate) mod model;

use crate::core::platform::dialogs::pick_folder as dialog_pick_folder;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub use model::JdkInfo;

/// 自动扫描本机 JDK；`runtime_root` 为当前激活游戏目录下的自管理运行时。
pub fn auto_scan(runtime_root: Option<&Path>) -> Vec<JdkInfo> {
    let mut found = elytra_domain::jdk::scanner::auto_scan();
    if let Some(root) = runtime_root
        && let Ok(extra) = elytra_domain::jdk::scanner::scan_custom_dir(&root.display().to_string())
    {
        found.extend(extra);
    }
    let mut seen = HashSet::new();
    found.retain(|info| seen.insert(info.path.clone()));
    found
}

/// 扫描指定目录及其一级子目录。
pub fn scan_custom_dir(path: &str) -> Result<Vec<JdkInfo>, String> {
    elytra_domain::jdk::scanner::scan_custom_dir(path).map_err(|error| error.to_string())
}

/// 打开系统文件夹选择框；取消或平台不支持时返回 None。
pub fn pick_folder() -> Option<PathBuf> {
    dialog_pick_folder()
}
