#![allow(dead_code)]
//! 版本安装：清单获取、版本 JSON、客户端 jar 与支持库下载。

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use rust_i18n::t;
use serde::Deserialize;

use crate::core::download::{download, fetch_text};
use crate::core::game::launch::rules_allow;

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Debug, Clone, Deserialize)]
pub struct ManifestEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    pub url: String,
}

#[derive(Deserialize)]
struct Manifest {
    versions: Vec<ManifestEntry>,
}

pub fn fetch_manifest() -> Result<Vec<ManifestEntry>, String> {
    let text = fetch_text(MANIFEST_URL)?;
    let manifest: Manifest = serde_json::from_str(&text)
        .map_err(|error| format!("{}\n{error}", t!("errors.versionInstall.manifest")))?;
    Ok(manifest.versions)
}

#[derive(Deserialize)]
struct InstallJson {
    downloads: Option<InstallDownloads>,
    libraries: Option<Vec<InstallLibrary>>,
}

#[derive(Deserialize)]
struct InstallDownloads {
    client: Option<InstallArtifact>,
}

#[derive(Deserialize)]
struct InstallArtifact {
    url: String,
    sha1: Option<String>,
    path: Option<String>,
}

#[derive(Deserialize)]
struct InstallLibrary {
    downloads: Option<InstallLibraryDownloads>,
    rules: Option<Vec<crate::core::game::launch::Rule>>,
}

#[derive(Deserialize)]
struct InstallLibraryDownloads {
    artifact: Option<InstallArtifact>,
}

#[derive(Clone, Debug, Default)]
pub struct InstallProgress {
    pub done: u64,
    pub total: u64,
    pub current: String,
}

/// 安装版本：版本 JSON + 客户端 jar + 支持库（资产与旧式 natives 暂不处理）。
pub fn install_version(
    id: &str,
    game_dir: &Path,
    progress: &mut dyn FnMut(InstallProgress),
    cancel: &AtomicBool,
) -> Result<(), String> {
    let entries = fetch_manifest()?;
    let entry = entries
        .iter()
        .find(|entry| entry.id == id)
        .ok_or_else(|| format!("{}", t!("errors.versionInstall.notFound", version = id)))?
        .clone();
    let json_text = fetch_text(&entry.url)?;
    let json: InstallJson = serde_json::from_str(&json_text)
        .map_err(|error| format!("{}\n{error}", t!("errors.versionInstall.metadata")))?;
    let version_dir = game_dir.join("versions").join(id);
    std::fs::create_dir_all(&version_dir)
        .map_err(|error| format!("{}\n{error}", t!("errors.download.createDir")))?;
    let json_path = version_dir.join(format!("{id}.json"));
    std::fs::write(&json_path, &json_text)
        .map_err(|error| format!("{}\n{error}", t!("errors.download.write")))?;

    let mut files: Vec<(String, std::path::PathBuf, Option<String>)> = Vec::new();
    if let Some(client) = json
        .downloads
        .as_ref()
        .and_then(|downloads| downloads.client.as_ref())
    {
        let path = client.path.clone().unwrap_or_else(|| format!("{id}.jar"));
        files.push((
            client.url.clone(),
            version_dir.join(path),
            client.sha1.clone(),
        ));
    }
    for library in json.libraries.unwrap_or_default() {
        if let Some(rules) = &library.rules
            && !rules_allow(rules)
        {
            continue;
        }
        let Some(artifact) = library.downloads.and_then(|downloads| downloads.artifact) else {
            continue;
        };
        let Some(path) = artifact.path else {
            continue;
        };
        files.push((
            artifact.url,
            game_dir.join("libraries").join(path),
            artifact.sha1,
        ));
    }

    let total = files.len() as u64;
    for (index, (url, dest, sha1)) in files.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(t!("errors.download.cancelled").to_string());
        }
        progress(InstallProgress {
            done: index as u64,
            total,
            current: dest
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
        });
        download(url, dest, sha1.as_deref(), &mut |_, _| {}, cancel)?;
    }
    progress(InstallProgress {
        done: total,
        total,
        current: String::new(),
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_manifest_entries() {
        let text =
            r#"{"versions":[{"id":"1.21.4","type":"release","url":"https://example.com/v.json"}]}"#;
        let manifest: Manifest = serde_json::from_str(text).unwrap();
        assert_eq!(manifest.versions[0].id, "1.21.4");
        assert_eq!(manifest.versions[0].version_type, "release");
    }
}
