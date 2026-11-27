//! 版本目录下的资源扫描（存档 / Mod / 资源包 / 数据包 / 光影）。

use std::path::Path;

#[derive(Clone)]
pub struct ResourceItem {
    pub name: String,
    pub is_dir: bool,
    pub enabled: bool,
    pub size: u64,
}

pub fn scan_resources(version_dir: &Path, kind: &str) -> Vec<ResourceItem> {
    let Ok(entries) = std::fs::read_dir(version_dir.join(kind)) else {
        return Vec::new();
    };
    let mods_tab = kind == "mods";
    let worlds_tab = kind == "saves";
    let mut items: Vec<ResourceItem> = entries
        .flatten()
        .filter_map(|entry| {
            let raw = entry.file_name().to_string_lossy().to_string();
            if raw.starts_with('.') {
                return None;
            }
            let (name, enabled) = match raw.strip_suffix(".disabled") {
                Some(stripped) => (stripped.to_string(), false),
                None => (raw, true),
            };
            let meta = entry.metadata().ok()?;
            // 与旧版一致：Mod 列表只收 jar，存档列表只收目录。
            if mods_tab && !name.to_lowercase().ends_with(".jar") {
                return None;
            }
            if worlds_tab && !meta.is_dir() {
                return None;
            }
            Some(ResourceItem {
                name,
                is_dir: meta.is_dir(),
                enabled,
                size: meta.len(),
            })
        })
        .collect();
    items.sort_by_key(|a| a.name.to_lowercase());
    items
}
