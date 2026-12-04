//! 系统内存查询与自动内存范围（启动参数使用）。

/// 返回 (总内存 MB, 可用内存 MB)。
pub(crate) fn memory_info() -> (u32, u32) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        unsafe {
            if GlobalMemoryStatusEx(&mut status).is_ok() {
                let mb = |bytes: u64| (bytes / 1024 / 1024).min(u32::MAX as u64) as u32;
                return (mb(status.ullTotalPhys), mb(status.ullAvailPhys));
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut system = sysinfo::System::new();
        system.refresh_memory();
        let mb = |bytes: u64| (bytes / 1024 / 1024).min(u32::MAX as u64) as u32;
        let total = mb(system.total_memory());
        let available = mb(system.available_memory());
        if total > 0 {
            return (total, available);
        }
    }
    (16384, 8192)
}

/// 自动内存范围：从当前可用内存中取 60%（至少 2048 MB），上限不超过可用内存。
pub(crate) fn auto_memory_range() -> (u32, u32) {
    let (_, avail) = memory_info();
    if avail == 0 {
        return (1024, 4096);
    }
    let max = ((avail as f32 * 0.60) as u32).max(2048).min(avail);
    (1024, max)
}
