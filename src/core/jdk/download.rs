#![allow(dead_code)]
//! Mojang managed runtime 下载（all.json 逐文件 sha1）。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use rust_i18n::t;

use crate::core::download::{download, fetch_text};

const ALL_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

/// 主版本 → Mojang runtime 组件。
pub fn component_for_major(major: u32) -> Option<&'static str> {
    match major {
        8 => Some("jre-legacy"),
        17 => Some("java-runtime-gamma"),
        21 => Some("java-runtime-delta"),
        25 => Some("java-runtime-epsilon"),
        _ => None,
    }
}

fn platform_key() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows-x64"
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            "mac-os-arm64"
        } else {
            "mac-os"
        }
    } else {
        "linux"
    }
}

fn safe_join(root: &Path, relative: &str) -> Option<PathBuf> {
    let mut path = root.to_path_buf();
    for segment in relative.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." || segment.contains('\\') {
            return None;
        }
        path.push(segment);
    }
    Some(path)
}

/// 递归查找包含 bin/java 的目录。
pub fn find_java_home(root: &Path) -> Option<PathBuf> {
    let java = if cfg!(windows) { "java.exe" } else { "java" };
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if dir.join("bin").join(java).is_file() {
            return Some(dir);
        }
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                }
            }
        }
    }
    None
}

/// 下载并安装指定主版本的 Mojang runtime，返回 java home。
pub fn install_runtime(
    major: u32,
    game_dir: &Path,
    progress: &mut dyn FnMut(u64, u64, &str),
    cancel: &AtomicBool,
) -> Result<PathBuf, String> {
    let component = component_for_major(major)
        .ok_or_else(|| t!("errors.jdk.unsupported", major = major.to_string()).to_string())?;
    let all_text = fetch_text(ALL_URL)?;
    let all: Value = serde_json::from_str(&all_text)
        .map_err(|error| format!("{}\n{error}", t!("errors.jdk.manifest")))?;
    let platform = platform_key();
    let manifest_url = all
        .get(platform)
        .and_then(|value| value.get(component))
        .and_then(|value| value.as_array())
        .and_then(|value| value.first())
        .and_then(|value| value.get("manifest"))
        .and_then(|value| value.get("url"))
        .and_then(|value| value.as_str())
        .ok_or_else(|| {
            t!(
                "errors.jdk.componentMissing",
                platform = platform.to_string(),
                component = component.to_string()
            )
            .to_string()
        })?;
    let manifest_text = fetch_text(manifest_url)?;
    let manifest: Value = serde_json::from_str(&manifest_text)
        .map_err(|error| format!("{}\n{error}", t!("errors.jdk.manifest")))?;
    let files = manifest
        .get("files")
        .and_then(|value| value.as_object())
        .ok_or_else(|| t!("errors.jdk.manifest").to_string())?;
    let target = game_dir
        .join("runtime")
        .join(component)
        .join(format!("java-{major}"));
    std::fs::create_dir_all(&target)
        .map_err(|error| format!("{}\n{error}", t!("errors.download.createDir")))?;
    let total = files.len() as u64;
    for (index, (relative, info)) in files.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(t!("errors.download.cancelled").to_string());
        }
        let kind = info
            .get("type")
            .and_then(|value| value.as_str())
            .unwrap_or("file");
        let Some(dest) = safe_join(&target, relative) else {
            continue;
        };
        if kind == "directory" {
            let _ = std::fs::create_dir_all(&dest);
            continue;
        }
        if let Some(raw) = info.get("downloads").and_then(|value| value.get("raw")) {
            let Some(url) = raw.get("url").and_then(|value| value.as_str()) else {
                continue;
            };
            let sha1 = raw.get("sha1").and_then(|value| value.as_str());
            if dest.is_file()
                && sha1
                    .map(|sha1| {
                        crate::core::download::sha1_file(&dest)
                            .map(|actual| actual.eq_ignore_ascii_case(sha1))
                            .unwrap_or(false)
                    })
                    .unwrap_or(false)
            {
                progress(index as u64 + 1, total, relative);
                continue;
            }
            progress(index as u64, total, relative);
            download(url, &dest, sha1, &mut |_, _| {}, cancel)?;
        }
    }
    progress(total, total, "");
    find_java_home(&target).ok_or_else(|| t!("errors.jdk.javaNotFound").to_string())
}
