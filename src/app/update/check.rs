use super::*;

use super::manifest::*;

impl Shell {
    pub(crate) fn check_launcher_update(&mut self, cx: &mut Context<Self>) {
        if self.update.state == UpdateState::Checking {
            return;
        }
        self.update.state = UpdateState::Checking;
        self.update.error = None;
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
                        this.update.state = if info.update_available {
                            UpdateState::Available
                        } else {
                            UpdateState::Latest
                        };
                        this.update.info = Some(info);
                    }
                    Ok(None) => {
                        this.update.state = UpdateState::None;
                        this.update.info = None;
                    }
                    Err(error) => {
                        this.update.state = UpdateState::Error;
                        this.update.info = None;
                        this.update.error = Some(format_error_full(&error.to_string()));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn open_update_download_dialog(&mut self, cx: &mut Context<Self>) {
        if self.update.state != UpdateState::Available || self.update.info.is_none() {
            self.check_launcher_update(cx);
            return;
        }
        self.update.download.open = true;
        self.update.download.closing = false;
        let latest = self
            .update
            .info
            .as_ref()
            .map(|info| info.latest_version.clone())
            .unwrap_or_default();
        let needs_plan = self
            .update
            .download
            .plan
            .as_ref()
            .is_none_or(|plan| plan.version != latest)
            || self.update.download.plan_error.is_some();
        if needs_plan {
            self.refresh_update_plan(cx);
        } else {
            self.adopt_existing_update_task(cx);
            self.ensure_update_download_polling(cx);
        }
        cx.notify();
    }

    pub(crate) fn close_update_download_dialog(&mut self, cx: &mut Context<Self>) {
        if !self.update.download.open || self.update.download.closing {
            return;
        }
        self.update.download.closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.update.download.closing {
                    this.update.download.open = false;
                    this.update.download.closing = false;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn refresh_update_plan(&mut self, cx: &mut Context<Self>) {
        if self.update.download.plan_loading {
            return;
        }
        self.update.download.plan_loading = true;
        self.update.download.plan_error = None;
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
                this.update.download.plan_loading = false;
                match result {
                    Ok(plan) => {
                        this.update.download.plan = Some(plan);
                        this.update.download.plan_error = None;
                        this.select_default_update_asset();
                        this.adopt_existing_update_task(cx);
                        this.ensure_update_download_polling(cx);
                    }
                    Err(error) => {
                        this.update.download.plan = None;
                        this.update.download.selected_url.clear();
                        this.update.download.plan_error =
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
        self.update.download.show_all_platforms = show_all;
        if !show_all {
            let (keep, fallback) = {
                let Some(plan) = self.update.download.plan.as_ref() else {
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
                    .any(|asset| asset.url == self.update.download.selected_url);
                let fallback = current
                    .iter()
                    .find(|asset| asset.recommended)
                    .or_else(|| current.first())
                    .map(|asset| asset.url.clone());
                (keep, fallback)
            };
            if !keep {
                self.update.download.selected_url = fallback.unwrap_or_default();
            }
        }
        cx.notify();
    }

    pub(crate) fn select_update_asset(&mut self, url: String, cx: &mut Context<Self>) {
        self.update.download.selected_url = url;
        cx.notify();
    }

    pub(crate) fn selected_update_asset(&self) -> Option<&LauncherUpdateAsset> {
        let plan = self.update.download.plan.as_ref()?;
        if self.update.download.selected_url.is_empty() {
            return plan.assets.first();
        }
        plan.assets
            .iter()
            .find(|asset| asset.url == self.update.download.selected_url)
    }

    fn select_default_update_asset(&mut self) {
        let (show_all, selected) = {
            let Some(plan) = self.update.download.plan.as_ref() else {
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
        self.update.download.show_all_platforms = show_all;
        self.update.download.selected_url = selected;
    }
}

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
    let (version, release_url, mut assets): (String, String, Vec<LauncherUpdateAsset>) =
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
