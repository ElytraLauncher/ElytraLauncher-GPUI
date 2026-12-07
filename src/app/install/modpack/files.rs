use std::path::Path;

use elytra_domain::game::modpack::{pack_identity_from_parts, resolve_version_meta};

/// 本地实例的 MC + loader 身份；用于“相同游戏版本/loader”匹配。
pub(super) fn find_identity_version(game_dir: &Path, identity: &str) -> Option<String> {
    if identity.is_empty() {
        return None;
    }
    let entries = std::fs::read_dir(game_dir.join("versions")).ok()?;
    for entry in entries.flatten() {
        if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            continue;
        }
        let id = entry.file_name().to_string_lossy().into_owned();
        let (mc, loader, version) = resolve_version_meta(&entry.path(), &id);
        let local = pack_identity_from_parts(
            &mc,
            (loader != "vanilla").then_some(loader.as_str()),
            version.as_deref(),
            None,
        );
        if local == identity {
            return Some(id);
        }
    }
    None
}

/// 当前 `versions/` 目录名快照，用于区分“更新已有实例”和“新建实例”。
pub(super) fn version_ids(game_dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(game_dir.join("versions")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    struct TempGame {
        path: PathBuf,
    }

    impl Drop for TempGame {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    fn temp_game() -> TempGame {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "elytra-modpack-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(path.join("versions")).unwrap();
        TempGame { path }
    }

    #[test]
    fn version_ids_contains_only_directories() {
        let game = temp_game();
        let alpha = game.path.join("versions").join("alpha");
        std::fs::create_dir_all(&alpha).unwrap();
        std::fs::write(alpha.join("alpha.json"), "{}").unwrap();
        std::fs::create_dir_all(game.path.join("versions").join("empty")).unwrap();
        std::fs::write(game.path.join("versions").join("file.txt"), "x").unwrap();

        let ids = version_ids(&game.path);
        assert_eq!(ids.len(), 2);
        assert!(ids.iter().any(|id| id == "alpha"));
        assert!(ids.iter().any(|id| id == "empty"));
        assert!(!ids.iter().any(|id| id == "file.txt"));
    }
}
