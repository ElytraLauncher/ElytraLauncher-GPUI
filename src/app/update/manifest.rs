use super::*;

#[derive(serde::Deserialize)]
pub(crate) struct ReleaseManifest {
    pub(crate) version: String,
    #[serde(default)]
    pub(crate) url: String,
    #[serde(default)]
    pub(crate) assets: Vec<ManifestAsset>,
}

#[derive(serde::Deserialize)]
pub(crate) struct ManifestAsset {
    #[serde(default)]
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) url: String,
    #[serde(default)]
    pub(crate) size: u64,
}

pub(crate) fn manifest_to_info(manifest: ReleaseManifest) -> Result<LauncherUpdateInfo, CoreError> {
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

pub(crate) fn assets_from_json(json: &Value) -> Vec<LauncherUpdateAsset> {
    json.get("assets")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(parse_asset).collect())
        .unwrap_or_default()
}

/// GitHub API 不可用（限流/断网）时的兜底文件清单：名称与 `.github/workflows/release.yml` 同步，
/// 大小未知（0），下载地址按 Releases 固定规则拼接。
pub(crate) fn fallback_assets(version: &str) -> Vec<LauncherUpdateAsset> {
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
pub(crate) fn canonical_asset_url(url: &str, version: &str) -> String {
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

pub(crate) fn build_asset(name: String, url: String, size: u64) -> Option<LauncherUpdateAsset> {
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

pub(crate) fn parse_asset(value: &Value) -> Option<LauncherUpdateAsset> {
    build_asset(
        value.get("name")?.as_str()?.to_string(),
        value.get("browser_download_url")?.as_str()?.to_string(),
        value.get("size").and_then(Value::as_u64).unwrap_or(0),
    )
}

pub(crate) fn current_platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "windows",
        "macos" => "macos",
        "linux" => "linux",
        _ => "other",
    }
}

pub(crate) fn current_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" => "x86",
        _ => "other",
    }
}

pub(crate) fn asset_platform(name: &str) -> &'static str {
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

pub(crate) fn asset_arch(name: &str) -> &'static str {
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

pub(crate) fn asset_kind(name: &str) -> &'static str {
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

pub(crate) fn arch_rank(asset_arch: &str, current_arch: &str) -> u8 {
    if asset_arch == current_arch {
        0
    } else if asset_arch == "universal" {
        1
    } else {
        2
    }
}

pub(crate) fn kind_rank(kind: &str, platform: &str) -> u8 {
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
pub(crate) fn sort_assets(assets: &mut [LauncherUpdateAsset], platform: &str, arch: &str) {
    assets.sort_by(|a, b| {
        (b.platform == platform)
            .cmp(&(a.platform == platform))
            .then_with(|| arch_rank(&a.arch, arch).cmp(&arch_rank(&b.arch, arch)))
            .then_with(|| kind_rank(&a.kind, &a.platform).cmp(&kind_rank(&b.kind, &b.platform)))
            .then_with(|| a.name.cmp(&b.name))
    });
}

pub(crate) fn update_info(latest_version: String, url: String) -> LauncherUpdateInfo {
    LauncherUpdateInfo {
        update_available: is_newer(&latest_version, CURRENT_VERSION),
        latest_version,
        url,
    }
}

pub(crate) fn release_page(version: &str) -> String {
    format!("https://github.com/{REPO}/releases/tag/v{version}")
}

pub(crate) fn normalize_version(tag: &str) -> String {
    tag.trim().trim_start_matches('v').to_string()
}

/// 仅比较 `major.minor.patch`；预发布/构建后缀不参与。
pub(crate) fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

pub(crate) fn parse_version(raw: &str) -> Option<(u64, u64, u64)> {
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

pub(crate) fn failed(detail: impl std::fmt::Display) -> CoreError {
    CoreError::keyed(
        "errors.update.failed",
        t!("errors.update.failed").to_string(),
    )
    .with_detail(detail.to_string())
}

pub(crate) fn missing_version() -> CoreError {
    CoreError::keyed(
        "errors.update.missingVersion",
        t!("errors.update.missingVersion").to_string(),
    )
}

pub(crate) fn no_release() -> CoreError {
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
