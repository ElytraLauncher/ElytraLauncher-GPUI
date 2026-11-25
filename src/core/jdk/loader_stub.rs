//! loader 侧的 JDK 查询桩（完整接线随后）。

use crate::core::jdk::model::{JdkOptions, JdkScanCache};

pub fn read() -> JdkOptions {
    JdkOptions::default()
}

pub fn read_cache() -> JdkScanCache {
    JdkScanCache::default()
}
