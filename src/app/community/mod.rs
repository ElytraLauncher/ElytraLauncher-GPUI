//! 社区资源：分类状态、搜索、详情与下载编排。

mod detail;
mod search;
mod state;

pub(crate) use detail::format_community_error;
pub(crate) use state::*;
