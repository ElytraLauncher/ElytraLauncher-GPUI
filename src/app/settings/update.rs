//! 启动器更新状态占位：更新源接入前不发起任何网络检查，也不关联旧仓库。
//! UI 只读取状态与可选的新版本号，接入真实源后再填充。

#[derive(Debug, Clone)]
#[allow(dead_code)] // 更新源接入前 url/update_available 暂未读取
pub(crate) struct LauncherUpdateInfo {
    pub(crate) latest_version: String,
    pub(crate) update_available: bool,
    pub(crate) url: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // 更新源接入前只构造 Idle；其余分支由后续检查逻辑填充
pub(crate) enum UpdateState {
    Idle,
    Checking,
    Available,
    Latest,
    None,
    Error,
}
