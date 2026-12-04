//! 社区资源：分类状态、搜索、详情与下载编排。

mod detail;
mod detail_state;
mod filters;
mod search;
mod state;

pub(crate) use detail::format_community_error;
pub(crate) use detail_state::*;
pub(crate) use filters::*;
pub(crate) use state::*;
