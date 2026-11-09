//! 版本目录下的资源扫描（存档 / Mod / 资源包 / 数据包 / 光影）。

use std::path::Path;

#[derive(Clone)]
pub struct ResourceItem {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
}

pub fn scan_resources(version_dir: &Path, kind: &str) -> Vec<ResourceItem> {
    let Ok(entries) = std::fs::read_dir(version_dir.join(kind)) else {
        return Vec::new();
    };
    let mut items: Vec<ResourceItem> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                return None;
            }
            let meta = entry.metadata().ok()?;
            Some(ResourceItem {
                name,
                is_dir: meta.is_dir(),
                size: meta.len(),
            })
        })
        .collect();
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items
}
