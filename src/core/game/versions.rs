//! 版本目录扫描与目录名解析（`{mc}-{loader}-{ver}`，与 Elytra 的 versionClassify 一致）。

use std::path::Path;

#[derive(Clone, Debug)]
pub struct VersionEntry {
    pub id: String,
    pub mc_version: String,
    pub loader: String,
    pub loader_version: String,
}

pub fn scan_versions(game_dir: &Path) -> Vec<VersionEntry> {
    let dir = game_dir.join("versions");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for entry in entries.flatten() {
        if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            continue;
        }
        let id = entry.file_name().to_string_lossy().to_string();
        let (mc_version, loader, loader_version) = classify(&id);
        out.push(VersionEntry {
            id,
            mc_version,
            loader,
            loader_version,
        });
    }

    out.sort_by(|a, b| {
        version_key(&b.mc_version)
            .cmp(&version_key(&a.mc_version))
            .then_with(|| b.id.cmp(&a.id))
    });
    out
}

/// 扫描存档目录名（`saves/*`）。
pub fn scan_worlds(game_dir: &Path) -> Vec<String> {
    let dir = game_dir.join("saves");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut worlds: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter(|entry| entry.path().join("level.dat").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    worlds.sort();
    worlds
}

pub fn loader_title(loader: &str) -> &'static str {
    match loader {
        "vanilla" => "Vanilla",
        "forge" => "Forge",
        "neoforge" => "NeoForge",
        "fabric" => "Fabric",
        "quilt" => "Quilt",
        "optifine" => "OptiFine",
        _ => "Unknown",
    }
}

fn classify(name: &str) -> (String, String, String) {
    let base = strip_conflict_suffix(name);
    let lower = base.to_lowercase();
    for key in ["neoforge", "forge", "fabric", "quilt", "optifine"] {
        let marker = format!("-{key}-");
        if let Some(idx) = lower.find(&marker)
            && idx > 0
        {
            return (
                base[..idx].to_string(),
                key.to_string(),
                base[idx + marker.len()..].to_string(),
            );
        }
    }
    (base, "vanilla".to_string(), String::new())
}

/// 冲突重命名 `{id}_n` → `{id}`。
fn strip_conflict_suffix(name: &str) -> String {
    let Some(pos) = name.rfind('_') else {
        return name.to_string();
    };
    if pos > 0 && name[pos + 1..].chars().all(|c| c.is_ascii_digit()) {
        return name[..pos].to_string();
    }
    name.to_string()
}

/// 版本号排序键：按数字段比较，`26.3` 排在 `1.21.4` 之后。
fn version_key(version: &str) -> Vec<u32> {
    version
        .split(['.', '-', '_'])
        .map(|part| part.parse::<u32>().unwrap_or(0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_loader_names() {
        assert_eq!(
            classify("1.20.1-fabric-0.15.11"),
            ("1.20.1".into(), "fabric".into(), "0.15.11".into())
        );
        assert_eq!(
            classify("26.3-neoforge-21.1.248"),
            ("26.3".into(), "neoforge".into(), "21.1.248".into())
        );
        assert_eq!(
            classify("1.12.2"),
            ("1.12.2".into(), "vanilla".into(), String::new())
        );
    }

    #[test]
    fn strips_conflict_suffix_only_for_numeric_tail() {
        assert_eq!(strip_conflict_suffix("1.20.1_2"), "1.20.1");
        assert_eq!(strip_conflict_suffix("my_world"), "my_world");
    }

    #[test]
    fn sorts_newer_versions_first() {
        let mut v = vec![
            "1.20.1".to_string(),
            "26.3".to_string(),
            "1.21.4".to_string(),
        ];
        v.sort_by_key(|x| std::cmp::Reverse(version_key(x)));
        assert_eq!(v, vec!["26.3", "1.21.4", "1.20.1"]);
    }
}
