//! /give 与交易物品槽生成逻辑（对照 Tauri 版 give.ts 移植）。

mod command;
mod filter;
mod parse;
mod types;

pub use command::*;
pub use filter::*;
pub use parse::*;
pub use types::*;
