//! 社区单文件/Mod 批量下载：顺序下载到 `.elytra-part`，成功后替换旧 Mod。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use elytra_domain::downloader::fetcher;
use elytra_domain::task::{DownloadFileItem, DownloadFileKind, DownloadFilesTask};
use elytra_domain::util::{
    extract_entry_to, open_zip, safe_relative_path, sanitize_fs_name, unique_child_dir,
};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::community_detail::format_community_error;
use crate::app::install::version::InstallProgress;
use crate::app::{InstallTaskState, Shell};

static BACKUP_SEQ: AtomicU64 = AtomicU64::new(0);
static WORLD_SEQ: AtomicU64 = AtomicU64::new(0);

impl Shell {
    pub(crate) fn start_community_file_task(
        &mut self,
        version_dir: String,
        files: Vec<DownloadFileItem>,
        title: String,
        cx: &mut Context<Self>,
    ) {
        let spec = DownloadFilesTask {
            version_dir_name: version_dir.clone(),
            files: files.clone(),
        };
        if let Err(error) = spec.validate() {
            self.show_toast(format_community_error(&error.to_string()), cx);
            return;
        }
        let total = files.len() as u64;
        let progress = Arc::new(Mutex::new(InstallProgress {
            done: 0,
            total,
            current: String::new(),
        }));
        let cancel = Arc::new(AtomicBool::new(false));
        let done = Arc::new(AtomicBool::new(false));
        let error = Arc::new(Mutex::new(None));
        self.install.tasks.push(InstallTaskState {
            title,
            progress: progress.clone(),
            cancel: cancel.clone(),
            done: done.clone(),
            error: error.clone(),
        });
        cx.notify();

        let game_dir = self.game_dir.clone();
        let progress_thread = progress.clone();
        let cancel_thread = cancel.clone();
        let done_thread = done.clone();
        let error_thread = error.clone();
        std::thread::spawn(move || {
            let result = run_files(
                &game_dir,
                &version_dir,
                &files,
                &progress_thread,
                &cancel_thread,
            );
            if let Ok(mut progress) = progress_thread.lock() {
                progress.current.clear();
            }
            if cancel_thread.load(Ordering::Relaxed) {
                return;
            }
            match result {
                Ok(()) => done_thread.store(true, Ordering::Relaxed),
                Err(error) => {
                    if let Ok(mut slot) = error_thread.lock() {
                        *slot = Some(error);
                    }
                    done_thread.store(true, Ordering::Relaxed);
                }
            }
        });

        let monitor_done = done.clone();
        let monitor_cancel = cancel.clone();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let finished =
                    monitor_done.load(Ordering::Relaxed) || monitor_cancel.load(Ordering::Relaxed);
                let keep_going = this
                    .update(cx, |_, cx| {
                        cx.notify();
                        !finished
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }
}

fn run_files(
    game_dir: &Path,
    version_dir: &str,
    files: &[DownloadFileItem],
    progress: &Arc<Mutex<InstallProgress>>,
    cancel: &Arc<AtomicBool>,
) -> Result<(), String> {
    elytra_domain::util::block_on(async {
        for (index, file) in files.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Ok(());
            }
            if file.kind == DownloadFileKind::World {
                install_world(game_dir, version_dir, file, progress, cancel).await?;
                if cancel.load(Ordering::Relaxed) {
                    return Ok(());
                }
                if let Ok(mut slot) = progress.lock() {
                    slot.done = index as u64 + 1;
                }
                continue;
            }
            let dir = game_dir
                .join("versions")
                .join(version_dir)
                .join(file.kind.kind_dir());
            if let Err(error) = std::fs::create_dir_all(&dir) {
                return Err(format!("{}\n{}", dir.display(), error));
            }
            let dest = dir.join(&file.filename);
            let tmp = dir.join(format!("{}.elytra-part", file.filename));
            if let Ok(mut slot) = progress.lock() {
                slot.current = file.filename.clone();
            }
            let client = fetcher::http();
            let result = fetcher::fetch_with_c(
                client.as_ref(),
                &file.url,
                &tmp,
                None::<fn(u64, u64)>,
                None,
                Some(cancel.as_ref()),
            )
            .await;
            if cancel.load(Ordering::Relaxed) {
                let _ = std::fs::remove_file(&tmp);
                return Ok(());
            }
            if let Err(error) = result {
                let _ = std::fs::remove_file(&tmp);
                return Err(error.to_string());
            }
            if let Err(error) = replace_file(&tmp, &dest, &file.replace) {
                let _ = std::fs::remove_file(&tmp);
                return Err(error);
            }
            if let Ok(mut slot) = progress.lock() {
                slot.done = index as u64 + 1;
            }
        }
        Ok(())
    })
}

/// 地图存档：下载 zip 到版本隔离的临时区，安全解压后定位 level.dat，移动到 saves/。
async fn install_world(
    game_dir: &Path,
    version_dir: &str,
    file: &DownloadFileItem,
    progress: &Arc<Mutex<InstallProgress>>,
    cancel: &Arc<AtomicBool>,
) -> Result<(), String> {
    let saves = game_dir.join("versions").join(version_dir).join("saves");
    let stage = saves.join(format!(
        ".elytra-worlds-{}-{}",
        std::process::id(),
        WORLD_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let result = install_world_inner(&saves, &stage, file, progress, cancel).await;
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&stage);
    }
    result
}

async fn install_world_inner(
    saves: &Path,
    stage: &Path,
    file: &DownloadFileItem,
    progress: &Arc<Mutex<InstallProgress>>,
    cancel: &Arc<AtomicBool>,
) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(stage);
    std::fs::create_dir_all(stage)
        .map_err(|error| world_error(&format!("{}\n{error}", stage.display())))?;
    if let Ok(mut slot) = progress.lock() {
        slot.current = file.filename.clone();
    }
    let zip_path = stage.join(&file.filename);
    let client = fetcher::http();
    let result = fetcher::fetch_with_c(
        client.as_ref(),
        &file.url,
        &zip_path,
        None::<fn(u64, u64)>,
        None,
        Some(cancel.as_ref()),
    )
    .await;
    if cancel.load(Ordering::Relaxed) {
        let _ = std::fs::remove_dir_all(stage);
        return Ok(());
    }
    result.map_err(|error| world_error(&error.to_string()))?;

    let unpack = stage.join("unpack");
    std::fs::create_dir_all(&unpack)
        .map_err(|error| world_error(&format!("{}\n{error}", unpack.display())))?;
    let label = t!("download.detail.worldArchive").to_string();
    let mut archive =
        open_zip(&zip_path, &label).map_err(|error| world_error(&error.to_string()))?;
    for index in 0..archive.len() {
        if cancel.load(Ordering::Relaxed) {
            let _ = std::fs::remove_dir_all(stage);
            return Ok(());
        }
        let mut entry = archive
            .by_index(index)
            .map_err(|error| world_error(&error.to_string()))?;
        let name = entry.name().to_string();
        if name.ends_with('/') {
            continue;
        }
        let relative =
            safe_relative_path(&name).map_err(|error| world_error(&error.to_string()))?;
        let dest = unpack.join(relative);
        extract_entry_to(&mut entry, &dest).map_err(|error| world_error(&error.to_string()))?;
    }

    let Some((world_root, world_name)) = locate_world_root(&unpack, &file.filename) else {
        return Err(world_error(t!("download.detail.worldInvalid").as_ref()));
    };
    std::fs::create_dir_all(saves)
        .map_err(|error| world_error(&format!("{}\n{error}", saves.display())))?;
    let name = sanitize_fs_name(&world_name, "world");
    let target = saves.join(unique_child_dir(saves, &name));
    std::fs::rename(&world_root, &target).map_err(|error| {
        world_error(&format!(
            "{}\n{} -> {}: {error}",
            t!("download.detail.worldInstallFailed"),
            world_root.display(),
            target.display()
        ))
    })?;
    let _ = std::fs::remove_dir_all(stage);
    Ok(())
}

fn locate_world_root(unpack: &Path, filename: &str) -> Option<(PathBuf, String)> {
    if unpack.join("level.dat").is_file() {
        let name = filename
            .strip_suffix(".zip")
            .or_else(|| filename.strip_suffix(".ZIP"))
            .unwrap_or(filename);
        return Some((unpack.to_path_buf(), name.to_string()));
    }
    let entries = std::fs::read_dir(unpack).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && path.join("level.dat").is_file() {
            return Some((path, entry.file_name().to_string_lossy().into_owned()));
        }
    }
    None
}

fn world_error(detail: &str) -> String {
    format!("{}\n{detail}", t!("download.detail.worldInstallFailed"))
}

/// 下载完成后用临时文件替换目标；旧版本先备份，失败回滚，避免丢失已安装 Mod。
fn replace_file(tmp: &Path, dest: &Path, replace: &[String]) -> Result<(), String> {
    let Some(dir) = dest.parent() else {
        return Err(t!("download.detail.replaceFailed").to_string());
    };
    let Some(dest_name) = dest.file_name().and_then(|name| name.to_str()) else {
        return Err(t!("download.detail.replaceFailed").to_string());
    };
    let mut names: Vec<&str> = replace.iter().map(String::as_str).collect();
    if !names.contains(&dest_name) {
        names.push(dest_name);
    }
    let mut backups: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for name in names {
        if seen.contains(&name) {
            continue;
        }
        seen.push(name);
        let old = dir.join(name);
        if !old.is_file() {
            continue;
        }
        let seq = BACKUP_SEQ.fetch_add(1, Ordering::Relaxed);
        let backup_name = format!("elytra-upgrade-{}-{seq}.bak", std::process::id());
        let backup = dir.join(format!(".{backup_name}"));
        let _ = std::fs::remove_file(&backup);
        if let Err(error) = std::fs::rename(&old, &backup) {
            restore_backups(&backups);
            return Err(format!(
                "{}\n{}: {}",
                t!("download.detail.replaceFailed"),
                old.display(),
                error
            ));
        }
        backups.push((old, backup));
    }
    if let Err(error) = std::fs::rename(tmp, dest) {
        restore_backups(&backups);
        return Err(format!(
            "{}\n{}",
            t!("download.detail.replaceFailed"),
            error
        ));
    }
    for (_, backup) in backups {
        let _ = std::fs::remove_file(backup);
    }
    Ok(())
}

fn restore_backups(backups: &[(PathBuf, PathBuf)]) {
    for (old, backup) in backups.iter().rev() {
        let _ = std::fs::rename(backup, old);
    }
}

#[cfg(test)]
mod tests {
    use super::locate_world_root;
    use std::path::PathBuf;

    fn temp_root(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "elytra-world-test-{tag}-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn locates_world_at_archive_root_and_nested_directory() {
        let root = temp_root("root");
        std::fs::create_dir_all(root.join("region")).unwrap();
        std::fs::write(root.join("level.dat"), b"level").unwrap();
        let (found, name) = locate_world_root(&root, "MyWorld.zip").unwrap();
        assert_eq!(found, root);
        assert_eq!(name, "MyWorld");
        std::fs::remove_dir_all(&root).unwrap();

        let root = temp_root("nested");
        let nested = root.join("CoolWorld");
        std::fs::create_dir_all(nested.join("region")).unwrap();
        std::fs::write(nested.join("level.dat"), b"level").unwrap();
        let (found, name) = locate_world_root(&root, "archive.zip").unwrap();
        assert_eq!(found, nested);
        assert_eq!(name, "CoolWorld");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn rejects_archive_without_level_dat() {
        let root = temp_root("empty");
        std::fs::create_dir_all(root.join("assets")).unwrap();
        assert!(locate_world_root(&root, "missing.zip").is_none());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
