//! 系统内存查询与自动内存范围（启动参数使用）。

use std::path::Path;

use elytra_domain::launcher::memory;

/// 系统物理内存（MB）：(总内存, 可用内存)。三平台统一由 core 探测。
pub(crate) fn memory_info() -> (u32, u32) {
    let (total, available) = memory::system_memory_mb();
    (
        total.min(u64::from(u32::MAX)) as u32,
        available.min(u64::from(u32::MAX)) as u32,
    )
}

/// 自动内存范围：下限固定 1024 MB；上限使用 core 的 Auto 公式（按版本目录内 Mod 数估算）。
pub(crate) fn auto_memory_range(version_dir: &Path) -> (u32, u32) {
    (1024, memory::guess_auto_memory(version_dir))
}
