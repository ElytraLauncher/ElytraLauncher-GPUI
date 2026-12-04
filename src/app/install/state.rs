//! 安装任务在 UI 侧的状态：进度、暂停、失败与实例改写范围。

use std::path::Path;
use std::sync::Arc;

use crate::app::install::task_target::TaskTarget;
use crate::app::install::version::InstallProgress;

/// 下载失败挂起：等待跳过/重试/取消的文件信息。
#[derive(Clone)]
pub(crate) struct WaitingTask {
    pub file_name: String,
    pub error: String,
}

/// 版本下载任务（后台线程写入进度；UI 轮询刷新）。
pub(crate) struct InstallTaskState {
    pub title: String,
    pub progress: Arc<std::sync::Mutex<InstallProgress>>,
    pub cancel: Arc<std::sync::atomic::AtomicBool>,
    pub done: Arc<std::sync::atomic::AtomicBool>,
    pub error: Arc<std::sync::Mutex<Option<String>>>,
    /// 用户暂停：线程终止但卡片保留，继续时按快照/参数重跑。
    pub paused: Arc<std::sync::atomic::AtomicBool>,
    /// 失败 toast 只发一次（按任务而非列表下标）。
    pub error_notified: Arc<std::sync::atomic::AtomicBool>,
    /// 升级等复合任务不允许暂停（继续会丢失 commit 阶段）。
    pub pausable: bool,
    /// 领域 TaskManager 任务 id；领域任务才能暂停/恢复/写快照。
    pub task_id: Option<String>,
    pub waiting: Arc<std::sync::Mutex<Option<WaitingTask>>>,
    pub target: Option<TaskTarget>,
}

impl InstallTaskState {
    /// 未正常完成（运行/等待/暂停/失败）且会改写该实例时，禁止启动。
    pub(crate) fn blocks_launch(&self, game_dir: &Path, version_id: &str) -> bool {
        if self.cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return false;
        }
        let done = self.done.load(std::sync::atomic::Ordering::Relaxed);
        let paused = self.paused.load(std::sync::atomic::Ordering::Relaxed);
        let failed = self.error.lock().ok().is_some_and(|error| error.is_some());
        (!done || paused || failed)
            && self
                .target
                .as_ref()
                .is_some_and(|target| target.matches(game_dir, version_id))
    }
}
