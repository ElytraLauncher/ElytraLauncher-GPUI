//! 启动器更新检查：优先读取 Release 静态清单，缺失时回退 GitHub API。
//! 只检查版本并给出发布页，不下载/不安装。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;

const REPO: &str = "nefelibetas/ElytraLauncher";
const MANIFEST_URL: &str =
    "https://github.com/nefelibetas/ElytraLauncher/releases/latest/download/release.json";
const API_URL: &str = "https://api.github.com/repos/nefelibetas/ElytraLauncher/releases/latest";

#[derive(Debug, Clone)]
pub(crate) struct LauncherUpdateInfo {
    pub(crate) latest_version: String,
    pub(crate) update_available: bool,
    pub(crate) url: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpdateState {
    Idle,
    Checking,
    Available,
    Latest,
    None,
    Error,
}

fn normalize_version(tag: &str) -> String {
    tag.trim().trim_start_matches('v').to_string()
}

fn version_parts(version: &str) -> Vec<u64> {
    version
        .split('.')
        .map(|part| {
            part.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .unwrap_or(0)
        })
        .collect()
}

fn is_newer(latest: &str, current: &str) -> bool {
    let latest = version_parts(latest);
    let current = version_parts(current);
    for index in 0..latest.len().max(current.len()) {
        let left = latest.get(index).copied().unwrap_or(0);
        let right = current.get(index).copied().unwrap_or(0);
        if left != right {
            return left > right;
        }
    }
    false
}

fn info_from_json(value: &serde_json::Value) -> Result<LauncherUpdateInfo, String> {
    let version = value
        .get("version")
        .or_else(|| value.get("tag_name"))
        .and_then(|value| value.as_str())
        .ok_or_else(|| t!("settings.about.checkFailed").to_string())?;
    let latest_version = normalize_version(version);
    if latest_version.is_empty() {
        return Err(t!("settings.about.checkFailed").to_string());
    }
    let current = env!("CARGO_PKG_VERSION");
    let url = value
        .get("url")
        .or_else(|| value.get("html_url"))
        .and_then(|value| value.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://github.com/{REPO}/releases/tag/v{latest_version}"));
    Ok(LauncherUpdateInfo {
        update_available: is_newer(&latest_version, current),
        latest_version,
        url,
    })
}

fn fetch_json(url: &str, github: bool) -> Result<Option<serde_json::Value>, String> {
    elytra_domain::util::block_on(async move {
        let mut request = elytra_domain::downloader::fetcher::http().get(url);
        if github {
            request = request
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28");
        }
        let response = request
            .send()
            .await
            .map_err(|_| t!("settings.about.checkFailed").to_string())?;
        let status = response.status().as_u16();
        if status == 404 {
            return Ok(None);
        }
        if status == 403 || status == 429 {
            return Err(t!("settings.about.checkFailed").to_string());
        }
        let text = response
            .text()
            .await
            .map_err(|_| t!("settings.about.checkFailed").to_string())?;
        if !(200..300).contains(&status) {
            return Err(t!("settings.about.checkFailed").to_string());
        }
        serde_json::from_str(&text)
            .map(Some)
            .map_err(|_| t!("settings.about.checkFailed").to_string())
    })
}

fn check() -> Result<Option<LauncherUpdateInfo>, String> {
    if let Some(value) = fetch_json(MANIFEST_URL, false)? {
        return info_from_json(&value).map(Some);
    }
    match fetch_json(API_URL, true)? {
        Some(value) => info_from_json(&value).map(Some),
        None => Ok(None),
    }
}

impl Shell {
    pub(crate) fn check_launcher_update(&mut self, cx: &mut Context<Self>) {
        if self.update_state == UpdateState::Checking {
            return;
        }
        self.update_state = UpdateState::Checking;
        self.update_error = None;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(check());
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(String::new()));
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
                        this.update_error = Some(error);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
