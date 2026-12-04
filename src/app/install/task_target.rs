//! 任务作用域：记录任务提交前已存在的实例目录，终态清理只删任务新建的部分。

use std::path::{Path, PathBuf};

/// 任务会改写的实例范围；用于阻止任务完成前启动该实例。
#[derive(Clone, Debug)]
pub(crate) struct TaskTarget {
    pub game_dir: PathBuf,
    pub scope: TaskScope,
    /// 提交任务时已存在的同作用域版本目录；终态清理只删此后新建的目录。
    pub(crate) existing_versions: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) enum TaskScope {
    Version(String),
    /// 整合包目录在解析前未知：`{净化包名}-{mc}` 与 `_{n}` 冲突后缀都算。
    VersionPrefix(String),
}

/// 版本目录名是否落在任务作用域内。
pub(crate) fn version_in_scope(scope: &TaskScope, version_id: &str) -> bool {
    match scope {
        TaskScope::Version(target) => target == version_id,
        TaskScope::VersionPrefix(prefix) => {
            version_id == prefix
                || version_id
                    .strip_prefix(prefix)
                    .is_some_and(|suffix| suffix.starts_with('-') || suffix.starts_with('_'))
        }
    }
}

impl TaskTarget {
    pub(crate) fn version(game_dir: PathBuf, version: String) -> Self {
        let scope = TaskScope::Version(version);
        let existing_versions = existing_versions(&game_dir, &scope);
        Self {
            game_dir,
            scope,
            existing_versions,
        }
    }

    pub(crate) fn version_prefix(game_dir: PathBuf, prefix: String) -> Self {
        let scope = TaskScope::VersionPrefix(prefix);
        let existing_versions = existing_versions(&game_dir, &scope);
        Self {
            game_dir,
            scope,
            existing_versions,
        }
    }

    pub(crate) fn matches(&self, game_dir: &Path, version_id: &str) -> bool {
        self.game_dir == game_dir && version_in_scope(&self.scope, version_id)
    }
}

/// 当前 `versions/` 下已存在且匹配作用域的目录名。
fn existing_versions(game_dir: &Path, scope: &TaskScope) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(game_dir.join("versions")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|id| version_in_scope(scope, id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::TaskTarget;
    use std::path::PathBuf;

    #[test]
    fn task_target_is_scoped_by_game_dir_and_version_shape() {
        let game = PathBuf::from("C:/game");
        let other = PathBuf::from("D:/game");
        let exact = TaskTarget::version(game.clone(), "26.3".to_string());
        assert!(exact.matches(&game, "26.3"));
        assert!(!exact.matches(&game, "26.3.1"));
        assert!(!exact.matches(&other, "26.3"));

        let prefix = TaskTarget::version_prefix(game.clone(), "Pack".to_string());
        assert!(prefix.matches(&game, "Pack-1.20.1"));
        assert!(prefix.matches(&game, "Pack-1.20.1_2"));
        assert!(!prefix.matches(&game, "Package-1.20.1"));
        assert!(!prefix.matches(&other, "Pack-1.20.1"));
    }
}
