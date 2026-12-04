use std::path::Path;

use elytra_domain::game::modpack::resolve_version_meta;

/// 按包身份标记定位实例目录；多份同源实例（用户选过“新建实例”）取最新目录。
pub(super) fn find_pack_version(game_dir: &Path, cache_key: &str) -> Option<String> {
    let entries = std::fs::read_dir(game_dir.join("versions")).ok()?;
    let mut best: Option<(std::time::SystemTime, String)> = None;
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(dir.join("elytra-pack.json")) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        if value["cache_key"].as_str() != Some(cache_key) {
            continue;
        }
        let mtime = std::fs::metadata(&dir)
            .and_then(|meta| meta.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        if best
            .as_ref()
            .is_none_or(|(best_mtime, _)| mtime > *best_mtime)
        {
            best = Some((mtime, entry.file_name().to_string_lossy().into_owned()));
        }
    }
    best.map(|(_, id)| id)
}

/// 提交后新增的同源实例（“新建实例”模式可能让旧目录继续保留相同 cache_key）。
pub(super) fn find_new_pack_version(
    game_dir: &Path,
    cache_key: &str,
    existing_ids: &[String],
) -> Option<String> {
    let entries = std::fs::read_dir(game_dir.join("versions")).ok()?;
    for entry in entries.flatten() {
        let id = entry.file_name().to_string_lossy().into_owned();
        if existing_ids.iter().any(|existing| existing == &id) {
            continue;
        }
        let path = entry.path();
        let Ok(text) = std::fs::read_to_string(path.join("elytra-pack.json")) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        if value["cache_key"].as_str() == Some(cache_key) {
            return Some(id);
        }
    }
    None
}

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
        let local = if loader == "vanilla" {
            mc
        } else if let Some(version) = version {
            format!("{mc}-{loader}-{version}")
        } else {
            format!("{mc}-{loader}")
        };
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
    use std::path::{Path, PathBuf};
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

    fn write_pack(game_dir: &Path, name: &str, cache_key: &str) {
        let dir = game_dir.join("versions").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("elytra-pack.json"),
            format!(r#"{{"cache_key":"{cache_key}"}}"#),
        )
        .unwrap();
    }

    #[test]
    fn finds_pack_by_cache_key_and_ignores_other_metadata() {
        let game = temp_game();
        write_pack(&game.path, "alpha", "key-a");
        write_pack(&game.path, "beta", "key-b");
        std::fs::write(game.path.join("versions").join("broken.json"), "not json").unwrap();

        assert_eq!(
            find_pack_version(&game.path, "key-a").as_deref(),
            Some("alpha")
        );
        assert_eq!(
            find_pack_version(&game.path, "key-b").as_deref(),
            Some("beta")
        );
        assert_eq!(find_pack_version(&game.path, "missing"), None);
    }

    #[test]
    fn new_pack_skips_snapshot_ids_and_finds_added_match() {
        let game = temp_game();
        write_pack(&game.path, "old", "key-new");
        write_pack(&game.path, "fresh", "key-new");
        let existing = vec!["old".to_string()];

        assert_eq!(
            find_new_pack_version(&game.path, "key-new", &existing).as_deref(),
            Some("fresh")
        );
    }

    #[test]
    fn version_ids_contains_only_directories() {
        let game = temp_game();
        write_pack(&game.path, "alpha", "key-a");
        std::fs::create_dir_all(game.path.join("versions").join("empty")).unwrap();
        std::fs::write(game.path.join("versions").join("file.txt"), "x").unwrap();

        let ids = version_ids(&game.path);
        assert_eq!(ids.len(), 2);
        assert!(ids.iter().any(|id| id == "alpha"));
        assert!(ids.iter().any(|id| id == "empty"));
        assert!(!ids.iter().any(|id| id == "file.txt"));
    }
}
