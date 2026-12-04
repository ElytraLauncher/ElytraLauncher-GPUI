//! 联机：elytra-online 会话与联机节点探测。

mod nodes;
mod session;

pub(crate) use nodes::OnlineNodeCheck;
pub(crate) use session::OnlineState;

use std::vec::Vec;

pub(crate) struct OnlineUiState {
    pub checks: Vec<OnlineNodeCheck>,
    pub session: OnlineState,
    pub checking: bool,
}
