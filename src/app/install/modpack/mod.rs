//! 整合包安装：领域任务负责快照、重试与进度，GPUI 只做任务卡桥接。

mod choice;
mod files;
mod import;
mod install;

pub(crate) use choice::{ModpackChoice, ModpackMatchKind};
