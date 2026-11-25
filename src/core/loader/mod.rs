//! ModLoader 引擎：按种类安装（profile 式 Fabric/Quilt、installer 式 Forge/NeoForge、OptiFine 分场景）与版本列表查询。
//! 实现划分：`hook`（阶段事件/钩子）、`ctx`（安装参数）、`shared`（profile 合并/继承展开/幂等/进程管理）、
//! `dispatch`（统一入口）、`fabric`/`forge`/`neoforge`/`optifine`（各安装器）、`processors`、`version_query`。

pub mod fabric;
pub mod forge;
pub mod neoforge;
pub mod optifine;
pub mod processors;
pub(crate) mod version_query;

pub(crate) mod ctx;
pub(crate) mod dispatch;
mod hook;
mod shared;

pub use ctx::{InstallCtx, VersionTarget};
pub use hook::{LoaderEvent, LoaderHook};
pub(crate) use shared::{expand_inheritance, merge_loader_profile, run_installer_command};
