//! 任务终态清理：只删提交后新建的版本目录，任务前已存在的实例一律保留。
//!
//! 领域任务通常自行登记清理路径；这里兜底暂停/取消/失败等宿主侧终态，
//! 避免任务线程未及收口或清理路径已被取走时留下半成品目录。

use std::path::Path;
use std::time::{Duration, Instant};

use crate::app::{TaskTarget, version_in_scope};

impl TaskTarget {
    /// 后台等待领域任务退出后清理新建目录；`task_id` 为空时用于已退出（暂停）的任务。
    pub(crate) fn spawn_cleanup_created(&self, task_id: Option<String>) {
        let target = self.clone();
        std::thread::spawn(move || {
            if let Some(id) = task_id {
                // 取消后任务线程可能仍在写盘；等 TaskManager 收口再删，避免 Windows 句柄占用。
                let deadline = Instant::now() + Duration::from_secs(30);
                while elytra_domain::task::global().exists(&id) && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(200));
                }
            } else {
                std::thread::sleep(Duration::from_millis(300));
            }
            target.cleanup_created_now();
        });
    }

    /// 同步删除提交时不存在、现在位于任务作用域内的版本目录。
    pub(crate) fn cleanup_created_now(&self) {
        let versions_dir = self.game_dir.join("versions");
        let Ok(entries) = std::fs::read_dir(&versions_dir) else {
            return;
        };
        for entry in entries.flatten() {
            let id = entry.file_name().to_string_lossy().into_owned();
            if !version_in_scope(&self.scope, &id)
                || self
                    .existing_versions
                    .iter()
                    .any(|existing| existing == &id)
            {
                continue;
            }
            remove_dir_all_retry(&entry.path());
        }
    }
}

/// Windows 杀软/下载线程刚关闭句柄时删除常瞬时失败：间隔重试，整体仍失败只留痕。
fn remove_dir_all_retry(path: &Path) {
    for attempt in 0..10u32 {
        if !path.exists() {
            return;
        }
        match std::fs::remove_dir_all(path) {
            Ok(()) => return,
            Err(error) => {
                if attempt >= 9 {
                    eprintln!(
                        "[task] failed to clean task directory after 10 retries: {} -> {error}",
                        path.display()
                    );
                    return;
                }
                std::thread::sleep(Duration::from_millis(300));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::install::task_target::{TaskScope, version_in_scope};
    use std::path::PathBuf;

    fn temp_game(tag: &str) -> PathBuf {
        static COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let seq = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "elytra-gpui-cleanup-{tag}-{}-{seq}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("versions")).unwrap();
        dir
    }

    #[test]
    fn version_cleanup_removes_only_dirs_created_after_submit() {
        let game = temp_game("version");
        let existing = game.join("versions").join("26.2");
        std::fs::create_dir_all(&existing).unwrap();
        std::fs::write(existing.join("26.2.json"), "{}").unwrap();

        let existing_target = TaskTarget::version(game.clone(), "26.2".into());
        // 同名目录提交后不可能再新建：作用域精确匹配时已有目录必须保留。
        existing_target.cleanup_created_now();
        assert!(existing.join("26.2.json").is_file(), "已有实例不得删除");

        let target = TaskTarget::version(game.clone(), "26.3".into());
        let new_dir = game.join("versions").join("26.3");
        std::fs::create_dir_all(&new_dir).unwrap();
        target.cleanup_created_now();
        assert!(!new_dir.exists(), "提交后新建的目录应清理");

        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn prefix_cleanup_keeps_snapshot_and_removes_conflict_suffix() {
        let game = temp_game("prefix");
        let existing = game.join("versions").join("Demo Pack-1.21.1");
        std::fs::create_dir_all(&existing).unwrap();

        let target = TaskTarget::version_prefix(game.clone(), "Demo Pack".into());
        let created = game.join("versions").join("Demo Pack-1.21.1_1");
        std::fs::create_dir_all(&created).unwrap();
        let unrelated = game.join("versions").join("Other-1.21.1");
        std::fs::create_dir_all(&unrelated).unwrap();

        target.cleanup_created_now();
        assert!(existing.is_dir(), "提交前已有整合包目录不得删除");
        assert!(!created.exists(), "提交后新建的冲突目录应清理");
        assert!(unrelated.is_dir(), "作用域外目录不得删除");

        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn scope_matching_treats_only_dash_suffix_as_prefix() {
        assert!(version_in_scope(
            &TaskScope::VersionPrefix("Pack".into()),
            "Pack-1.21.1"
        ));
        assert!(version_in_scope(
            &TaskScope::VersionPrefix("Pack".into()),
            "Pack"
        ));
        assert!(version_in_scope(
            &TaskScope::VersionPrefix("Pack".into()),
            "Pack_1"
        ));
        assert!(!version_in_scope(
            &TaskScope::VersionPrefix("Pack".into()),
            "Package-1.21.1"
        ));
    }
}
