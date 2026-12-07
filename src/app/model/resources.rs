//! 版本目录下的资源扫描（存档 / Mod / 资源包 / 数据包 / 光影）。

use std::path::Path;

pub use elytra_domain::game::updates::ResourceEntry as ResourceItem;

pub fn scan_resources(version_dir: &Path, kind: &str) -> Vec<ResourceItem> {
    elytra_domain::game::updates::scan_resource_entries(version_dir, kind)
}
