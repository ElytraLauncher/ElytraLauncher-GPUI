//! 社区文件下载：交给领域文件任务，复用重试、等待用户决策、快照恢复与取消。

use elytra_domain::task::files::spawn_files_task;
use elytra_domain::task::{DownloadFileItem, DownloadFilesTask};
use gpui_kit::*;

use crate::app::install::task_bridge::{DomainTaskUi, sink};
use crate::app::settings::download;
use crate::app::{Shell, TaskTarget};
use crate::ui::format::format_error_text;

impl Shell {
    pub(crate) fn start_community_file_task(
        &mut self,
        version_dir: String,
        files: Vec<DownloadFileItem>,
        title: String,
        cx: &mut Context<Self>,
    ) {
        let target = TaskTarget::version(self.game_dir.clone(), version_dir.clone());
        let task = DownloadFilesTask {
            version_dir_name: version_dir,
            files,
        };
        if let Err(error) = task.validate() {
            self.show_toast(format_error_text(&error.to_string()), cx);
            return;
        }
        download::sync(&self.game_dir);
        let ui = DomainTaskUi::new(task.files.len() as u64, title.clone());
        match spawn_files_task(sink(&ui), task) {
            Ok(id) => {
                self.register_domain_task(id, title, &ui, Some(target), cx);
                self.monitor_domain_task(ui, cx);
            }
            Err(error) => {
                self.show_toast(format_error_text(&error.to_string()), cx);
            }
        }
    }
}
