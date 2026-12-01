//! 启动器更新检查与下载：优先读取新仓库 Release 的静态 `release.json`，缺失或损坏时回退 GitHub API。
//! 下载复用领域 `tooldl` 任务；对话框关闭不中断下载。

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use elytra_domain::config::launcher_update::LauncherUpdateConfig;
use elytra_domain::downloader::fetcher;
use elytra_domain::error::CoreError;
use elytra_domain::persist;
use elytra_domain::task::EventSink;
use elytra_domain::tooldl::{self, ToolDlSnapshot, ToolDlStatus};
use elytra_domain::util;
use gpui_kit::*;
use rust_i18n::t;
use serde_json::Value;

use crate::app::Shell;
use crate::ui::format::{format_error_full, format_error_text};

const REPO: &str = "ElytraLauncher/ElytraLauncher-GPUI";
const RELEASE_MANIFEST_URL: &str =
    "https://github.com/ElytraLauncher/ElytraLauncher-GPUI/releases/latest/download/release.json";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(8);
const API_TIMEOUT: Duration = Duration::from_secs(4);
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const DOWNLOAD_SEGMENTS: u32 = 8;

#[derive(Debug, Clone)]
pub(crate) struct LauncherUpdateInfo {
    pub(crate) latest_version: String,
    pub(crate) update_available: bool,
    pub(crate) url: String,
}

#[derive(Debug, Clone)]
pub(crate) struct LauncherUpdateAsset {
    pub(crate) name: String,
    pub(crate) url: String,
    pub(crate) size: u64,
    pub(crate) platform: String,
    pub(crate) arch: String,
    pub(crate) kind: String,
    pub(crate) recommended: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct LauncherUpdatePlan {
    pub(crate) version: String,
    pub(crate) release_url: String,
    pub(crate) platform: String,
    pub(crate) download_dir: String,
    pub(crate) default_download_dir: String,
    pub(crate) assets: Vec<LauncherUpdateAsset>,
}

#[derive(Default)]
pub(crate) struct UpdateDownloadState {
    pub(crate) plan: Option<LauncherUpdatePlan>,
    pub(crate) plan_loading: bool,
    pub(crate) plan_error: Option<String>,
    pub(crate) open: bool,
    pub(crate) closing: bool,
    pub(crate) show_all_platforms: bool,
    pub(crate) selected_url: String,
    pub(crate) task_id: Option<String>,
    pub(crate) task: Option<ToolDlSnapshot>,
    polling: bool,
    poll_gen: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpdateState {
    Idle,
    Checking,
    Available,
    Latest,
    None,
    Error,
}

#[derive(serde::Deserialize)]
struct ReleaseManifest {
    version: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    assets: Vec<ManifestAsset>,
}

#[derive(serde::Deserialize)]
struct ManifestAsset {
    #[serde(default)]
    name: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    size: u64,
}

struct NoopSink;

impl EventSink for NoopSink {
    fn send(&self, _event: &'static str, _payload: Value) {}
}

impl Shell {
    /// 手动或启动后静默检查共用；失败只更新状态与错误文案，不弹 toast。
    pub(crate) fn check_launcher_update(&mut self, cx: &mut Context<Self>) {
        if self.update_state == UpdateState::Checking {
            return;
        }
        self.update_state = UpdateState::Checking;
        self.update_error = None;
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = util::block_on(check());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(CoreError::new(t!("errors.update.failed").to_string())));
            this.update(cx, |this, cx| {
                match result {
                    Ok(Some(info)) => {
                        this.update_state = if info.update_available {
                            UpdateState::Available
                        } else {
                            UpdateState::Latest
                        };
                        this.update_info = Some(info);
                    }
                    Ok(None) => {
                        this.update_state = UpdateState::None;
                        this.update_info = None;
                    }
                    Err(error) => {
                        this.update_state = UpdateState::Error;
                        this.update_info = None;
                        this.update_error = Some(format_error_full(&error.to_string()));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn open_update_download_dialog(&mut self, cx: &mut Context<Self>) {
        if self.update_state != UpdateState::Available || self.update_info.is_none() {
            self.check_launcher_update(cx);
            return;
        }
        self.update_download.open = true;
        self.update_download.closing = false;
        let latest = self
            .update_info
            .as_ref()
            .map(|info| info.latest_version.clone())
            .unwrap_or_default();
        let needs_plan = self
            .update_download
            .plan
            .as_ref()
            .is_none_or(|plan| plan.version != latest)
            || self.update_download.plan_error.is_some();
        if needs_plan {
            self.refresh_update_plan(cx);
        } else {
            self.adopt_existing_update_task(cx);
            self.ensure_update_download_polling(cx);
        }
        cx.notify();
    }

    pub(crate) fn close_update_download_dialog(&mut self, cx: &mut Context<Self>) {
        if !self.update_download.open || self.update_download.closing {
            return;
        }
        self.update_download.closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.update_download.closing {
                    this.update_download.open = false;
                    this.update_download.closing = false;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn refresh_update_plan(&mut self, cx: &mut Context<Self>) {
        if self.update_download.plan_loading {
            return;
        }
        self.update_download.plan_loading = true;
        self.update_download.plan_error = None;
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = util::block_on(download_plan());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(CoreError::new(t!("errors.update.failed").to_string())));
            this.update(cx, |this, cx| {
                this.update_download.plan_loading = false;
                match result {
                    Ok(plan) => {
                        this.update_download.plan = Some(plan);
                        this.update_download.plan_error = None;
                        this.select_default_update_asset();
                        this.adopt_existing_update_task(cx);
                        this.ensure_update_download_polling(cx);
                    }
                    Err(error) => {
                        this.update_download.plan = None;
                        this.update_download.selected_url.clear();
                        this.update_download.plan_error =
                            Some(format_error_full(&error.to_string()));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn set_show_all_update_platforms(&mut self, show_all: bool, cx: &mut Context<Self>) {
        self.update_download.show_all_platforms = show_all;
        if !show_all {
            let (keep, fallback) = {
                let Some(plan) = self.update_download.plan.as_ref() else {
                    cx.notify();
                    return;
                };
                let current: Vec<&LauncherUpdateAsset> = plan
                    .assets
                    .iter()
                    .filter(|asset| asset.platform == plan.platform)
                    .collect();
                let keep = current
                    .iter()
                    .any(|asset| asset.url == self.update_download.selected_url);
                let fallback = current
                    .iter()
                    .find(|asset| asset.recommended)
                    .or_else(|| current.first())
                    .map(|asset| asset.url.clone());
                (keep, fallback)
            };
            if !keep {
                self.update_download.selected_url = fallback.unwrap_or_default();
            }
        }
        cx.notify();
    }

    pub(crate) fn select_update_asset(&mut self, url: String, cx: &mut Context<Self>) {
        self.update_download.selected_url = url;
        cx.notify();
    }

    pub(crate) fn save_update_download_dir(&mut self, dir: String, cx: &mut Context<Self>) {
        let config = LauncherUpdateConfig {
            download_dir: dir.trim().to_string(),
        };
        let _ = persist::save_launcher_update_config(&config);
        if let Some(plan) = self.update_download.plan.as_mut() {
            plan.download_dir = if config.download_dir.is_empty() {
                plan.default_download_dir.clone()
            } else {
                config.download_dir
            };
        }
        cx.notify();
    }

    pub(crate) fn pick_update_download_dir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.update_download.plan.is_none() {
            return;
        }
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.first() else {
                return;
            };
            let dir = path.display().to_string();
            this.update(cx, |this, cx| this.save_update_download_dir(dir, cx))
                .ok();
        })
        .detach();
    }

    pub(crate) fn reset_update_download_dir(&mut self, cx: &mut Context<Self>) {
        self.save_update_download_dir(String::new(), cx);
    }

    pub(crate) fn start_update_download(&mut self, cx: &mut Context<Self>) {
        let (Some(plan), Some(asset)) = (
            self.update_download.plan.as_ref(),
            self.selected_update_asset(),
        ) else {
            return;
        };
        let url = asset.url.clone();
        let dir = plan.download_dir.clone();
        let sink: Arc<dyn EventSink> = Arc::new(NoopSink);
        let result =
            util::block_on(async move { tooldl::enqueue(sink, vec![url], dir, DOWNLOAD_SEGMENTS) });
        match result {
            Ok(ids) => {
                self.update_download.task_id = ids.into_iter().next();
                self.update_download.task = None;
                self.ensure_update_download_polling(cx);
            }
            Err(error) => {
                let message = format_error_text(&error.to_string());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn pause_update_download(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.update_download.task_id.clone() else {
            return;
        };
        if let Err(error) = tooldl::pause(&id) {
            let message = format_error_text(&error.to_string());
            self.show_toast(message, cx);
        }
        cx.notify();
    }

    pub(crate) fn resume_update_download(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.update_download.task_id.clone() else {
            return;
        };
        let sink: Arc<dyn EventSink> = Arc::new(NoopSink);
        let result = util::block_on(async move { tooldl::resume(sink, &id) });
        if let Err(error) = result {
            let message = format_error_text(&error.to_string());
            self.show_toast(message, cx);
        }
        self.ensure_update_download_polling(cx);
        cx.notify();
    }

    pub(crate) fn cancel_update_download(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.update_download.task_id.clone() else {
            return;
        };
        match tooldl::cancel(&id) {
            Ok(()) => {
                self.update_download.task_id = None;
                self.update_download.task = None;
                self.update_download.polling = false;
                self.update_download.poll_gen = self.update_download.poll_gen.wrapping_add(1);
            }
            Err(error) => {
                let message = format_error_text(&error.to_string());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn open_update_download_folder(&mut self, cx: &mut Context<Self>) {
        let Some(task) = self.update_download.task.as_ref() else {
            return;
        };
        let dir = Path::new(&task.dest)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(&task.save_dir));
        cx.open_with_system(&dir);
    }

    fn selected_update_asset(&self) -> Option<&LauncherUpdateAsset> {
        let plan = self.update_download.plan.as_ref()?;
        if self.update_download.selected_url.is_empty() {
            return plan.assets.first();
        }
        plan.assets
            .iter()
            .find(|asset| asset.url == self.update_download.selected_url)
    }

    fn select_default_update_asset(&mut self) {
        let (show_all, selected) = {
            let Some(plan) = self.update_download.plan.as_ref() else {
                return;
            };
            let current: Vec<&LauncherUpdateAsset> = plan
                .assets
                .iter()
                .filter(|asset| asset.platform == plan.platform)
                .collect();
            let show_all = current.is_empty();
            let preferred = if show_all {
                plan.assets
                    .iter()
                    .find(|asset| asset.recommended)
                    .or_else(|| plan.assets.first())
            } else {
                current
                    .iter()
                    .find(|asset| asset.recommended)
                    .copied()
                    .or_else(|| current.first().copied())
            };
            (
                show_all,
                preferred.map(|asset| asset.url.clone()).unwrap_or_default(),
            )
        };
        self.update_download.show_all_platforms = show_all;
        self.update_download.selected_url = selected;
    }

    fn adopt_existing_update_task(&mut self, cx: &mut Context<Self>) {
        if self.update_download.task_id.is_some() {
            return;
        }
        let selected = self.update_download.selected_url.clone();
        if selected.is_empty() {
            return;
        }
        if let Some(task) = tooldl::list()
            .into_iter()
            .rev()
            .find(|task| task.url == selected && task.status != ToolDlStatus::Cancelled)
        {
            self.update_download.task_id = Some(task.id.clone());
            self.update_download.task = Some(task);
            self.ensure_update_download_polling(cx);
        }
    }

    fn ensure_update_download_polling(&mut self, cx: &mut Context<Self>) {
        if self.update_download.polling || self.update_download.task_id.is_none() {
            return;
        }
        self.update_download.polling = true;
        let generation = self.update_download.poll_gen.wrapping_add(1);
        self.update_download.poll_gen = generation;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let Ok(task_id) = this.update(cx, |this, _| {
                    if this.update_download.poll_gen != generation {
                        return None;
                    }
                    this.update_download.task_id.clone()
                }) else {
                    break;
                };
                let Some(task_id) = task_id else {
                    break;
                };
                let snapshot = tooldl::list().into_iter().find(|task| task.id == task_id);
                let mut keep = true;
                let _ = this.update(cx, |this, cx| {
                    if this.update_download.poll_gen != generation {
                        keep = false;
                        return;
                    }
                    match snapshot {
                        Some(snapshot) => {
                            let status = snapshot.status;
                            this.update_download.task = Some(snapshot.clone());
                            if status == ToolDlStatus::Cancelled {
                                this.update_download.task_id = None;
                                this.update_download.task = None;
                                this.update_download.polling = false;
                                keep = false;
                            } else if matches!(status, ToolDlStatus::Done | ToolDlStatus::Error) {
                                let title = if status == ToolDlStatus::Done {
                                    t!("common.notify.downloadDone").to_string()
                                } else {
                                    t!("common.notify.downloadFailed").to_string()
                                };
                                let detail = snapshot
                                    .error
                                    .as_deref()
                                    .map(format_error_text)
                                    .unwrap_or_default();
                                let body = if detail.is_empty() {
                                    snapshot.file_name.clone()
                                } else {
                                    format!("{}\n{}", snapshot.file_name, detail)
                                };
                                this.show_toast(format!("{title}: {body}"), cx);
                                this.notify_if_unfocused(title, body, cx);
                                this.update_download.polling = false;
                                keep = false;
                            }
                        }
                        None => {
                            this.update_download.task_id = None;
                            this.update_download.task = None;
                            this.update_download.polling = false;
                            keep = false;
                        }
                    }
                    cx.notify();
                });
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }
}

/// 查询最新正式 Release：静态清单优先，缺失/损坏/网络失败时回退 GitHub API。
async fn check() -> Result<Option<LauncherUpdateInfo>, CoreError> {
    if let Ok(Some(info)) = check_static_manifest().await {
        return Ok(Some(info));
    }
    check_github_api().await
}

async fn check_static_manifest() -> Result<Option<LauncherUpdateInfo>, CoreError> {
    let Some(manifest) = fetch_static_manifest().await? else {
        return Ok(None);
    };
    Ok(Some(manifest_to_info(manifest)?))
}

async fn fetch_static_manifest() -> Result<Option<ReleaseManifest>, CoreError> {
    let response = tokio::time::timeout(
        REQUEST_TIMEOUT,
        fetcher::http().get(RELEASE_MANIFEST_URL).send(),
    )
    .await
    .map_err(|_| failed(t!("errors.update.timeout")))?
    .map_err(failed)?;

    let status = response.status();
    if status.as_u16() == 404 {
        return Ok(None);
    }
    if !status.is_success() {
        return Err(failed(t!(
            "errors.update.http",
            status = status.as_u16().to_string()
        )));
    }

    let text = tokio::time::timeout(REQUEST_TIMEOUT, response.text())
        .await
        .map_err(|_| failed(t!("errors.update.timeout")))?
        .map_err(failed)?;
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| failed(t!("errors.update.parse", error = error.to_string())))
}

fn manifest_to_info(manifest: ReleaseManifest) -> Result<LauncherUpdateInfo, CoreError> {
    let latest_version = normalize_version(&manifest.version);
    if latest_version.is_empty() {
        return Err(missing_version());
    }
    let url = match manifest.url.trim() {
        "" => release_page(&latest_version),
        url => url.to_string(),
    };
    Ok(update_info(latest_version, url))
}

async fn fetch_latest_release() -> Result<Option<Value>, CoreError> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let response = tokio::time::timeout(
        REQUEST_TIMEOUT,
        fetcher::http()
            .get(url)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send(),
    )
    .await
    .map_err(|_| failed(t!("errors.update.timeout")))?
    .map_err(failed)?;

    match response.status().as_u16() {
        404 => return Ok(None),
        403 | 429 => {
            return Err(CoreError::keyed(
                "errors.update.rateLimited",
                t!("errors.update.rateLimited").to_string(),
            ));
        }
        _ => {}
    }
    if !response.status().is_success() {
        return Err(failed(t!(
            "errors.update.http",
            status = response.status().as_u16().to_string()
        )));
    }

    let text = tokio::time::timeout(REQUEST_TIMEOUT, response.text())
        .await
        .map_err(|_| failed(t!("errors.update.timeout")))?
        .map_err(failed)?;
    let json: Value = serde_json::from_str(&text)
        .map_err(|error| failed(t!("errors.update.parse", error = error.to_string())))?;
    // latest 端点通常已过滤，防御性跳过草稿/预发布。
    if json.get("draft").and_then(Value::as_bool).unwrap_or(false)
        || json
            .get("prerelease")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    {
        return Ok(None);
    }
    Ok(Some(json))
}

async fn check_github_api() -> Result<Option<LauncherUpdateInfo>, CoreError> {
    let Some(json) = fetch_latest_release().await? else {
        return Ok(None);
    };
    let latest_version = json
        .get("tag_name")
        .and_then(Value::as_str)
        .map(normalize_version)
        .filter(|version| !version.is_empty())
        .ok_or_else(missing_version)?;
    let url = json
        .get("html_url")
        .and_then(Value::as_str)
        .filter(|url| !url.trim().is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| release_page(&latest_version));
    Ok(Some(update_info(latest_version, url)))
}

/// 下载对话框数据：release.json 文件清单优先，API 兜底，最后按产物命名补全。
async fn download_plan() -> Result<LauncherUpdatePlan, CoreError> {
    let (version, release_url, mut assets) =
        if let Ok(Some(manifest)) = fetch_static_manifest().await {
            let latest_version = normalize_version(&manifest.version);
            if latest_version.is_empty() {
                return Err(missing_version());
            }
            let release_url = match manifest.url.trim() {
                "" => release_page(&latest_version),
                url => url.to_string(),
            };
            let mut assets: Vec<LauncherUpdateAsset> = manifest
                .assets
                .into_iter()
                .filter_map(|asset| {
                    let url = canonical_asset_url(&asset.url, &latest_version);
                    build_asset(asset.name, url, asset.size)
                })
                .collect();
            if assets.is_empty() {
                assets = fallback_assets(&latest_version);
            }
            (latest_version, release_url, assets)
        } else {
            let json = tokio::time::timeout(API_TIMEOUT, fetch_latest_release())
                .await
                .ok()
                .and_then(Result::ok)
                .flatten()
                .ok_or_else(no_release)?;
            let version = json
                .get("tag_name")
                .and_then(Value::as_str)
                .map(normalize_version)
                .filter(|version| !version.is_empty())
                .ok_or_else(missing_version)?;
            let release_url = json
                .get("html_url")
                .and_then(Value::as_str)
                .filter(|url| !url.trim().is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| release_page(&version));
            let mut assets = assets_from_json(&json);
            if assets.is_empty() {
                assets = fallback_assets(&version);
            }
            (version, release_url, assets)
        };

    let platform = current_platform().to_string();
    let arch = current_arch().to_string();
    sort_assets(&mut assets, &platform, &arch);
    if let Some(best) = assets.first_mut() {
        best.recommended = best.platform == platform;
    }

    let default_download_dir = util::downloads_dir().to_string_lossy().into_owned();
    let configured = persist::launcher_update_config().download_dir;
    let download_dir = if configured.trim().is_empty() {
        default_download_dir.clone()
    } else {
        configured.trim().to_string()
    };
    Ok(LauncherUpdatePlan {
        version,
        release_url,
        platform,
        download_dir,
        default_download_dir,
        assets,
    })
}

fn assets_from_json(json: &Value) -> Vec<LauncherUpdateAsset> {
    json.get("assets")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(parse_asset).collect())
        .unwrap_or_default()
}

/// GitHub API 不可用（限流/断网）时的兜底文件清单：名称与 `.github/workflows/release.yml` 同步，
/// 大小未知（0），下载地址按 Releases 固定规则拼接。
fn fallback_assets(version: &str) -> Vec<LauncherUpdateAsset> {
    let base = format!("https://github.com/{REPO}/releases/download/v{version}");
    [
        format!("ElytraLauncher-{version}-windows-x64.zip"),
        format!("ElytraLauncher-{version}-macos-universal.dmg"),
        format!("ElytraLauncher-{version}-macos-universal.tar.gz"),
        format!("ElytraLauncher-{version}-linux-x86_64.AppImage"),
        format!("ElytraLauncher-{version}-linux-x86_64.tar.gz"),
        format!("ElytraLauncher-{version}-linux-x86_64.deb"),
        format!("ElytraLauncher-{version}-linux-x86_64.rpm"),
    ]
    .into_iter()
    .map(|name| LauncherUpdateAsset {
        url: format!("{base}/{name}"),
        platform: asset_platform(&name).to_string(),
        arch: asset_arch(&name).to_string(),
        kind: asset_kind(&name).to_string(),
        name,
        size: 0,
        recommended: false,
    })
    .collect()
}

/// 草稿 Release 的产物链接形如 `/releases/download/untagged-<hash>/<name>`，发布后该段 404；
/// 按发布版本改写成规范 tag 路径（发布工作流保证 tag = `v{version}`）。
fn canonical_asset_url(url: &str, version: &str) -> String {
    let Some((head, rest)) = url.split_once("/releases/download/") else {
        return url.to_string();
    };
    let Some((tag, name)) = rest.split_once('/') else {
        return url.to_string();
    };
    if !tag.starts_with("untagged-") {
        return url.to_string();
    }
    format!("{head}/releases/download/v{version}/{name}")
}

fn build_asset(name: String, url: String, size: u64) -> Option<LauncherUpdateAsset> {
    if !url.starts_with("https://") {
        return None;
    }
    let platform = asset_platform(&name).to_string();
    let kind = asset_kind(&name).to_string();
    // release.json / 校验文件等平台、类型都无法识别的条目不进列表
    if platform == "other" && kind == "other" {
        return None;
    }
    Some(LauncherUpdateAsset {
        arch: asset_arch(&name).to_string(),
        name,
        url,
        size,
        platform,
        kind,
        recommended: false,
    })
}

fn parse_asset(value: &Value) -> Option<LauncherUpdateAsset> {
    build_asset(
        value.get("name")?.as_str()?.to_string(),
        value.get("browser_download_url")?.as_str()?.to_string(),
        value.get("size").and_then(Value::as_u64).unwrap_or(0),
    )
}

fn current_platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "windows",
        "macos" => "macos",
        "linux" => "linux",
        _ => "other",
    }
}

fn current_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "x86",
        _ => "other",
    }
}

fn asset_platform(name: &str) -> &'static str {
    let name = name.to_ascii_lowercase();
    if name.contains("windows") || name.ends_with(".exe") || name.ends_with(".msi") {
        "windows"
    } else if name.contains("macos")
        || name.contains("darwin")
        || name.contains("osx")
        || name.ends_with(".dmg")
    {
        "macos"
    } else if name.contains("linux")
        || name.ends_with(".appimage")
        || name.ends_with(".deb")
        || name.ends_with(".rpm")
    {
        "linux"
    } else {
        "other"
    }
}

fn asset_arch(name: &str) -> &'static str {
    let name = name.to_ascii_lowercase();
    if name.contains("universal") {
        "universal"
    } else if name.contains("arm64") || name.contains("aarch64") {
        "arm64"
    } else if name.contains("x64") || name.contains("x86_64") || name.contains("amd64") {
        "x64"
    } else if name.contains("x86") || name.contains("i686") {
        "x86"
    } else {
        "other"
    }
}

fn asset_kind(name: &str) -> &'static str {
    let name = name.to_ascii_lowercase();
    if name.ends_with(".exe") {
        "setup"
    } else if name.ends_with(".msi") {
        "msi"
    } else if name.ends_with(".dmg") {
        "dmg"
    } else if name.ends_with(".appimage") {
        "appimage"
    } else if name.ends_with(".deb") {
        "deb"
    } else if name.ends_with(".rpm") {
        "rpm"
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        "archive"
    } else if name.ends_with(".zip") {
        if name.contains("portable") {
            "portable"
        } else {
            "zip"
        }
    } else {
        "other"
    }
}

fn arch_rank(asset_arch: &str, current_arch: &str) -> u8 {
    if asset_arch == current_arch {
        0
    } else if asset_arch == "universal" {
        1
    } else {
        2
    }
}

fn kind_rank(kind: &str, platform: &str) -> u8 {
    match platform {
        "windows" => match kind {
            "setup" => 0,
            "msi" => 1,
            "portable" | "zip" => 2,
            _ => 3,
        },
        "macos" => match kind {
            "dmg" => 0,
            _ => 1,
        },
        "linux" => match kind {
            "appimage" => 0,
            "archive" => 1,
            "deb" => 2,
            "rpm" => 3,
            _ => 4,
        },
        _ => 0,
    }
}

/// 当前平台优先、架构匹配优先、再按安装包类型偏好排序。
fn sort_assets(assets: &mut [LauncherUpdateAsset], platform: &str, arch: &str) {
    assets.sort_by(|a, b| {
        (b.platform == platform)
            .cmp(&(a.platform == platform))
            .then_with(|| arch_rank(&a.arch, arch).cmp(&arch_rank(&b.arch, arch)))
            .then_with(|| kind_rank(&a.kind, &a.platform).cmp(&kind_rank(&b.kind, &b.platform)))
            .then_with(|| a.name.cmp(&b.name))
    });
}

fn update_info(latest_version: String, url: String) -> LauncherUpdateInfo {
    LauncherUpdateInfo {
        update_available: is_newer(&latest_version, CURRENT_VERSION),
        latest_version,
        url,
    }
}

fn release_page(version: &str) -> String {
    format!("https://github.com/{REPO}/releases/tag/v{version}")
}

fn normalize_version(tag: &str) -> String {
    tag.trim().trim_start_matches('v').to_string()
}

/// 仅比较 `major.minor.patch`；预发布/构建后缀不参与。
pub(crate) fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

fn parse_version(raw: &str) -> Option<(u64, u64, u64)> {
    let core = normalize_version(raw);
    let core = core.split(['-', '+']).next().unwrap_or_default();
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn failed(detail: impl std::fmt::Display) -> CoreError {
    CoreError::keyed(
        "errors.update.failed",
        t!("errors.update.failed").to_string(),
    )
    .with_detail(detail.to_string())
}

fn missing_version() -> CoreError {
    CoreError::keyed(
        "errors.update.missingVersion",
        t!("errors.update.missingVersion").to_string(),
    )
}

fn no_release() -> CoreError {
    CoreError::keyed(
        "errors.update.noRelease",
        t!("errors.update.noRelease").to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::{
        LauncherUpdateAsset, ReleaseManifest, asset_arch, asset_kind, asset_platform,
        assets_from_json, canonical_asset_url, fallback_assets, is_newer, manifest_to_info,
        parse_version, sort_assets,
    };

    #[test]
    fn version_order_is_numeric() {
        assert!(is_newer("1.0.10", "1.0.9"));
        assert!(is_newer("1.2.0", "1.1.99"));
        assert!(!is_newer("1.0.2", "1.0.2"));
        assert!(!is_newer("1.0.1", "1.0.2"));
        assert!(!is_newer("nightly", "1.0.2"));
    }

    #[test]
    fn version_tags_accept_v_prefix_and_suffix() {
        assert_eq!(parse_version("v1.0.2"), Some((1, 0, 2)));
        assert_eq!(parse_version("1.0.2-beta.1"), Some((1, 0, 2)));
        assert_eq!(parse_version("1.0"), None);
        assert_eq!(parse_version("1.0.2.3"), None);
    }

    #[test]
    fn manifest_maps_static_release_json() {
        let info = manifest_to_info(ReleaseManifest {
            version: "v999.0.0".into(),
            url: String::new(),
            assets: Vec::new(),
        })
        .unwrap();
        assert_eq!(info.latest_version, "999.0.0");
        assert!(info.update_available);
        assert!(
            info.url
                .ends_with("/ElytraLauncher-GPUI/releases/tag/v999.0.0"),
            "缺省链接应指向新仓库的标签页：{}",
            info.url
        );
    }

    #[test]
    fn manifest_prefers_explicit_url() {
        let info = manifest_to_info(ReleaseManifest {
            version: "1.0.1".into(),
            url: "https://example.com/release".into(),
            assets: Vec::new(),
        })
        .unwrap();
        assert_eq!(info.url, "https://example.com/release");
    }

    #[test]
    fn manifest_rejects_missing_version() {
        let error = manifest_to_info(ReleaseManifest {
            version: "  ".into(),
            url: String::new(),
            assets: Vec::new(),
        })
        .unwrap_err();
        assert!(error.contains("missingVersion"));
    }

    fn test_asset(name: &str, platform: &str, arch: &str, kind: &str) -> LauncherUpdateAsset {
        LauncherUpdateAsset {
            name: name.to_string(),
            url: format!("https://example.com/{name}"),
            size: 1,
            platform: platform.to_string(),
            arch: arch.to_string(),
            kind: kind.to_string(),
            recommended: false,
        }
    }

    #[test]
    fn release_assets_are_classified_from_names() {
        let zip = "ElytraLauncher-1.0.0-windows-x64.zip";
        assert_eq!(asset_platform(zip), "windows");
        assert_eq!(asset_arch(zip), "x64");
        assert_eq!(asset_kind(zip), "zip");

        let dmg = "ElytraLauncher-1.0.0-macos-universal.dmg";
        assert_eq!(asset_platform(dmg), "macos");
        assert_eq!(asset_arch(dmg), "universal");
        assert_eq!(asset_kind(dmg), "dmg");

        let appimage = "ElytraLauncher-1.0.0-linux-x86_64.AppImage";
        assert_eq!(asset_platform(appimage), "linux");
        assert_eq!(asset_arch(appimage), "x64");
        assert_eq!(asset_kind(appimage), "appimage");

        let archive = "ElytraLauncher-1.0.0-linux-x86_64.tar.gz";
        assert_eq!(asset_kind(archive), "archive");
        assert_eq!(asset_platform("release.json"), "other");
        assert_eq!(asset_kind("release.json"), "other");
    }

    #[test]
    fn assets_sort_current_platform_and_preferred_kind_first() {
        let mut assets = vec![
            test_asset("linux.AppImage", "linux", "x64", "appimage"),
            test_asset("windows_zip", "windows", "x64", "zip"),
            test_asset("windows_setup.exe", "windows", "x64", "setup"),
            test_asset("mac.dmg", "macos", "universal", "dmg"),
            test_asset("windows.msi", "windows", "x64", "msi"),
            test_asset("windows_arm64_setup.exe", "windows", "arm64", "setup"),
        ];
        sort_assets(&mut assets, "windows", "x64");
        let names: Vec<&str> = assets.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(
            &names[..4],
            &[
                "windows_setup.exe",
                "windows.msi",
                "windows_zip",
                "windows_arm64_setup.exe",
            ]
        );
        assert_eq!(names[4..], ["linux.AppImage", "mac.dmg"]);
    }

    #[test]
    fn fallback_assets_cover_all_platforms() {
        let mut assets = fallback_assets("1.2.3");
        assert_eq!(assets.len(), 7);
        assert!(assets.iter().all(|asset| asset.url.starts_with(
            "https://github.com/ElytraLauncher/ElytraLauncher-GPUI/releases/download/v1.2.3/"
        )));
        sort_assets(&mut assets, "windows", "x64");
        assert_eq!(assets[0].kind, "zip");
        sort_assets(&mut assets, "linux", "x64");
        assert_eq!(assets[0].kind, "appimage");
        sort_assets(&mut assets, "macos", "universal");
        assert_eq!(assets[0].kind, "dmg");
    }

    #[test]
    fn draft_untagged_asset_urls_are_canonicalized() {
        const NAME: &str = "ElytraLauncher-1.7.1-windows-x64.zip";
        let untagged = format!(
            "https://github.com/ElytraLauncher/ElytraLauncher-GPUI/releases/download/untagged-9befde7b2ea7048c0518/{NAME}"
        );
        let tagged = format!(
            "https://github.com/ElytraLauncher/ElytraLauncher-GPUI/releases/download/v1.7.1/{NAME}"
        );
        assert_eq!(canonical_asset_url(&untagged, "1.7.1"), tagged);
        assert_eq!(canonical_asset_url(&tagged, "1.7.1"), tagged);
        let other = "https://mirror.example.com/file.zip";
        assert_eq!(canonical_asset_url(other, "1.7.1"), other);
    }

    #[test]
    fn json_assets_are_filtered_out() {
        let value = serde_json::json!({
            "name": "release.json",
            "browser_download_url": "https://example.com/release.json",
            "size": 10
        });
        assert!(assets_from_json(&serde_json::json!({ "assets": [value] })).is_empty());

        let value = serde_json::json!({
            "name": "ElytraLauncher-1.6.0-linux-x64.deb",
            "browser_download_url": "http://example.com/a.deb",
            "size": 10
        });
        assert!(assets_from_json(&serde_json::json!({ "assets": [value] })).is_empty());

        let value = serde_json::json!({
            "name": "ElytraLauncher-1.6.0-linux-x64.deb",
            "browser_download_url": "https://example.com/a.deb",
            "size": 10
        });
        let assets = assets_from_json(&serde_json::json!({ "assets": [value] }));
        assert_eq!(assets.len(), 1);
        assert_eq!(assets[0].kind, "deb");
        assert_eq!(assets[0].size, 10);
    }
}
