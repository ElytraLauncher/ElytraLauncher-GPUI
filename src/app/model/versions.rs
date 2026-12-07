//! 版本目录扫描与目录名解析（`{mc}-{loader}-{ver}`，与 Elytra 的 versionClassify 一致）。

use std::path::Path;

#[derive(Clone, Debug)]
pub struct VersionEntry {
    pub id: String,
    pub mc_version: String,
    /// 最终 loader：优先版本 json 推断，失败回退目录名分类。
    pub loader: String,
    /// 目录名解析出的 loader；与 `loader` 不一致时说明版本号不可信。
    pub dir_loader: String,
    pub loader_version: String,
}

impl VersionEntry {
    /// 数据包从 1.13 开始支持；兼容 `26.x` 这类新命名。
    pub fn supports_datapacks(&self) -> bool {
        let mut parts = self.mc_version.split('.').map(|part| {
            part.parse::<u32>()
                .unwrap_or_else(|_| part.chars().take_while(char::is_ascii_digit).count() as u32)
        });
        let major = parts.next().unwrap_or(0);
        let minor = parts.next().unwrap_or(0);
        (major, minor) >= (1, 13)
    }

    /// 仅真正的 ModLoader 版本展示 Mod 页（OptiFine 不算）。
    pub fn is_mod_loader(&self) -> bool {
        matches!(
            self.loader.as_str(),
            "fabric" | "forge" | "neoforge" | "quilt"
        )
    }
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
        let (mc_version, dir_loader, loader_version) = classify(&id);
        let json_loader = elytra_domain::game::version::dir::find_version_json(&entry.path(), &id)
            .and_then(|path| std::fs::read_to_string(path).ok())
            .map(|text| elytra_domain::util::infer_loader_from_json(&text))
            .filter(|loader| !loader.is_empty());
        out.push(VersionEntry {
            id,
            mc_version,
            loader: json_loader.unwrap_or_else(|| dir_loader.clone()),
            dir_loader,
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

/// 存档条目：名称、最后修改时间与可选缩略图，列表按最近游玩排序。
#[derive(Clone, Debug)]
pub struct WorldEntry {
    pub name: String,
    pub last_modified: u64,
    pub icon: Option<std::path::PathBuf>,
}

/// 版本图标（自定义 > 整合包），限制 1MB 防止异常大图拖慢首帧。
pub fn version_icon(version_dir: &Path) -> Option<std::path::PathBuf> {
    let path = elytra_domain::game::version::icon::version_icon_path(version_dir)?;
    let meta = std::fs::metadata(&path).ok()?;
    (meta.is_file() && meta.len() <= 1024 * 1024).then_some(path)
}

pub fn scan_world_entries(version_dir: &Path) -> Vec<WorldEntry> {
    let dir = version_dir.join("saves");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut worlds: Vec<WorldEntry> = entries
        .flatten()
        .filter(|entry| entry.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            let last_modified = elytra_domain::util::modified_secs(&meta);
            let icon = entry.path().join("icon.png");
            let icon = std::fs::metadata(&icon)
                .ok()
                .filter(|meta| meta.is_file() && meta.len() <= 512 * 1024)
                .map(|_| icon);
            Some(WorldEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
                last_modified,
                icon,
            })
        })
        .collect();
    worlds.sort_by_key(|world| std::cmp::Reverse(world.last_modified));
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
    let mc_version = elytra_domain::util::mc_version_from_dir(name).to_string();
    match elytra_domain::util::loader_from_dir(name) {
        Some((loader, version)) => (mc_version, loader.to_string(), version.to_string()),
        None => (mc_version, "vanilla".to_string(), String::new()),
    }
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
    fn uses_core_conflict_suffix_rules() {
        assert_eq!(classify("1.20.1_2").0, "1.20.1");
        assert_eq!(classify("my_world").0, "my_world");
        assert_eq!(classify("x_").0, "x_", "空尾段不是冲突后缀，core 不剥");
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
