//! 下载传输层：URL 探测、分段下载、校验、缓存与镜像路由。

mod legacy;

pub mod batch;
pub mod endpoints;
pub mod fetcher;
pub mod hash;
pub mod meta_cache;
pub mod path_lock;
pub mod probe;
pub mod progress;
pub mod proxy;
pub mod reuse;
pub mod segmented;

pub(crate) use legacy::*;
