//! 原版版本安装：把 GPUI 的同步任务适配到 `elytra_domain` 的版本清单/下载层。

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use elytra_domain::config::downloader::DownloaderConfig;
use elytra_domain::game::resource::extract::matches_rules;
use elytra_domain::game::version::manifest::fetch_version_list;
use elytra_domain::game::version::meta::download_version_json;
use elytra_domain::game::version::model::VersionMeta;
use rust_i18n::t;

#[derive(Clone, Debug, Default)]
pub struct InstallProgress {
    pub done: u64,
    pub total: u64,
    pub current: String,
}

pub fn fetch_manifest() -> Result<Vec<VersionMeta>, String> {
    let config = crate::app::settings::download::downloader_config();
    elytra_domain::util::block_on(fetch_version_list(&config))
        .map(|manifest| manifest.versions)
        .map_err(|error| error.to_string())
}

fn source_urls(config: &DownloaderConfig, url: &str) -> Vec<String> {
    config
        .file_sources_list()
        .iter()
        .map(|source| source.mirror_url(url))
        .collect()
}

pub fn install_version(
    id: &str,
    game_dir: &Path,
    progress: &mut dyn FnMut(InstallProgress),
    cancel: &AtomicBool,
) -> Result<(), String> {
    let config = crate::app::settings::download::downloader_config_for(game_dir);
    let entries = elytra_domain::util::block_on(fetch_version_list(&config))
        .map_err(|error| error.to_string())?;
    let entry = entries
        .versions
        .iter()
        .find(|entry| entry.id == id)
        .cloned()
        .ok_or_else(|| {
            t!("errors.versionInstall.notFound", version = id.to_string()).to_string()
        })?;

    let version_dir = game_dir.join("versions").join(id);
    std::fs::create_dir_all(&version_dir).map_err(|error| error.to_string())?;
    let json =
        elytra_domain::util::block_on(download_version_json(&entry.url, &version_dir, &config))
            .map_err(|error| error.to_string())?;

    let mut files: Vec<(String, std::path::PathBuf, Option<String>)> = Vec::new();
    if let Some(client) = &json.downloads.client {
        files.push((
            client.url.clone(),
            version_dir.join(format!("{id}.jar")),
            Some(client.sha1.clone()).filter(|sha| !sha.is_empty()),
        ));
    }
    for library in &json.libraries {
        if let Some(rules) = &library.rules
            && !matches_rules(rules)
        {
            continue;
        }
        let Some(artifact) = library.downloads.as_ref().and_then(|d| d.artifact.as_ref()) else {
            continue;
        };
        files.push((
            artifact.url.clone(),
            game_dir.join("libraries").join(&artifact.path),
            Some(artifact.sha1.clone()).filter(|sha| !sha.is_empty()),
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
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let urls = source_urls(&config, url);
        let result = match sha1 {
            Some(sha1) => {
                elytra_domain::util::block_on(elytra_domain::downloader::fetcher::fetch_verified_c(
                    &urls,
                    dest,
                    None::<fn(u64, u64)>,
                    sha1,
                    Some(cancel),
                ))
            }
            None => {
                elytra_domain::util::block_on(elytra_domain::downloader::fetcher::fetch_bounded_c(
                    &urls,
                    dest,
                    None::<fn(u64, u64)>,
                    Some(cancel),
                ))
            }
        };
        result.map_err(|error| error.to_string())?;
    }
    progress(InstallProgress {
        done: total,
        total,
        current: String::new(),
    });
    Ok(())
}
