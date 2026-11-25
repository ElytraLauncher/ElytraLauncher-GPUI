//! 领域数据与纯逻辑：按账号、配置、下载、游戏、安装、JDK、皮肤与工具分组。

// 迁移期：部分 core API 尚未接入 UI，后续拆出 elytra-core 时统一清理。
#![allow(dead_code)]

pub(crate) mod account;
pub(crate) mod community;
pub(crate) mod config;
pub(crate) mod download;
pub(crate) mod game;
pub(crate) mod install;
pub(crate) mod jdk;
pub(crate) mod loader;
pub(crate) mod platform;
pub(crate) mod skin;
pub(crate) mod tools;
pub(crate) mod util;
