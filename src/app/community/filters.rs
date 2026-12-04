use std::collections::HashSet;

use elytra_domain::game::community::{CommunityDependencyItem, CommunityVersion};

use crate::ui::pages::download::DownloadTab;

pub(crate) fn is_snapshot_version(version: &str) -> bool {
    let lower = version.to_ascii_lowercase();
    if lower.contains("snapshot")
        || lower.contains("candidate")
        || lower.contains("pre")
        || lower.contains("rc")
    {
        return true;
    }
    let bytes = lower.as_bytes();
    bytes.windows(4).any(|window| {
        window[0].is_ascii_digit()
            && window[1].is_ascii_digit()
            && window[2] == b'w'
            && window[3].is_ascii_digit()
    })
}

/// 主版本归类："1.20.4" → "1.20"；无 major.minor 前缀（快照等）原样保留。
pub(crate) fn major_version(version: &str) -> String {
    let prefix: String = version
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    let mut parts = prefix.split('.');
    match (parts.next(), parts.next()) {
        (Some(major), Some(minor)) if !major.is_empty() && !minor.is_empty() => {
            format!("{major}.{minor}")
        }
        _ => version.to_string(),
    }
}

fn release_segments(version: &str) -> Option<Vec<u32>> {
    if is_snapshot_version(version) {
        return None;
    }
    let prefix: String = version
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    if prefix.is_empty() {
        return None;
    }
    Some(
        prefix
            .split('.')
            .filter(|part| !part.is_empty())
            .map(|part| part.parse::<u32>().unwrap_or(0))
            .collect(),
    )
}

fn compare_segments_desc(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
    let len = a.len().max(b.len());
    for index in 0..len {
        let left = a.get(index).copied().unwrap_or(0);
        let right = b.get(index).copied().unwrap_or(0);
        match right.cmp(&left) {
            std::cmp::Ordering::Equal => {}
            other => return other,
        }
    }
    std::cmp::Ordering::Equal
}

fn highest_release_version(version: &CommunityVersion, release_only: bool) -> Option<Vec<u32>> {
    version
        .game_versions
        .iter()
        .filter(|game| !release_only || !is_snapshot_version(game))
        .filter_map(|game| release_segments(game))
        .max_by(|a, b| compare_segments_desc(a, b).reverse())
}

/// 版本文件声明的 MC 版本；开启“仅正式版”时剔除快照/预发布。
pub(crate) fn shown_game_versions(versions: &[String], release_only: bool) -> Vec<String> {
    versions
        .iter()
        .filter(|version| !release_only || !is_snapshot_version(version))
        .cloned()
        .collect()
}

fn loader_family(loader: &str) -> Option<&'static str> {
    match loader.to_ascii_lowercase().as_str() {
        "fabric" | "forge" | "neoforge" | "quilt" => Some("mod"),
        "bukkit" | "paper" | "purpur" | "spigot" | "folia" | "velocity" | "bungeecord"
        | "waterfall" => Some("plugin"),
        "datapack" => Some("datapack"),
        "iris" | "optifine" | "canvas" | "vanilla" => Some("shader"),
        "minecraft" => Some("resourcepack"),
        _ => None,
    }
}

fn allowed_family(tab: DownloadTab, family: &str) -> bool {
    match tab {
        DownloadTab::Mod => family == "mod",
        DownloadTab::Datapack => family == "datapack",
        DownloadTab::Resourcepack => family == "resourcepack" || family == "shader",
        DownloadTab::Shaderpack => family == "shader" || family == "resourcepack",
        DownloadTab::Modpack => family == "mod",
        DownloadTab::Vanilla | DownloadTab::Worlds => true,
    }
}

/// 版本文件是否属于当前下载入口；空/未知 loader 保留，避免误杀旧文件。
pub(crate) fn version_matches_tab(tab: DownloadTab, loaders: &[String]) -> bool {
    if loaders.is_empty() || matches!(tab, DownloadTab::Vanilla | DownloadTab::Worlds) {
        return true;
    }
    let families: Vec<Option<&'static str>> =
        loaders.iter().map(|loader| loader_family(loader)).collect();
    if families
        .iter()
        .flatten()
        .any(|family| allowed_family(tab, family))
    {
        return true;
    }
    families.iter().all(Option::is_none)
}

/// 社区项目标题/简介的本地化口径：列表与详情共用，受翻译开关控制。
pub(crate) struct CommunityProjectText {
    pub title: String,
    pub english: Option<String>,
    pub description: String,
}

pub(crate) fn community_project_text(
    title: &str,
    title_zh: Option<&str>,
    description: &str,
    translated: Option<&str>,
    show_zh: bool,
) -> CommunityProjectText {
    if !show_zh {
        return CommunityProjectText {
            title: title.to_string(),
            english: None,
            description: description.to_string(),
        };
    }
    CommunityProjectText {
        title: title_zh
            .filter(|value| !value.is_empty())
            .unwrap_or(title)
            .to_string(),
        english: title_zh
            .filter(|value| !value.is_empty())
            .map(|_| title.to_string()),
        description: translated
            .filter(|value| !value.is_empty())
            .unwrap_or(description)
            .to_string(),
    }
}

#[cfg(test)]
mod project_text_tests {
    use super::community_project_text;

    #[test]
    fn translation_off_uses_original_text() {
        let text = community_project_text(
            "Just Enough Items",
            Some("JEI物品管理器"),
            "Items",
            Some("物品"),
            false,
        );
        assert_eq!(text.title, "Just Enough Items");
        assert_eq!(text.english, None);
        assert_eq!(text.description, "Items");
    }

    #[test]
    fn translation_on_prefers_chinese_with_english_suffix() {
        let text = community_project_text(
            "Just Enough Items",
            Some("JEI物品管理器"),
            "Items",
            Some("物品"),
            true,
        );
        assert_eq!(text.title, "JEI物品管理器");
        assert_eq!(text.english.as_deref(), Some("Just Enough Items"));
        assert_eq!(text.description, "物品");
    }

    #[test]
    fn missing_translation_falls_back_to_original() {
        let text = community_project_text("Sodium", None, "Rendering", None, true);
        assert_eq!(text.title, "Sodium");
        assert_eq!(text.english, None);
        assert_eq!(text.description, "Rendering");
    }
}

/// 详情行展示的 loader：Mod 只显示 mod 族，光影只显示 shader 族。
pub(crate) fn display_loaders(tab: DownloadTab, loaders: &[String]) -> Vec<String> {
    match tab {
        DownloadTab::Mod | DownloadTab::Modpack => loaders
            .iter()
            .filter(|loader| loader_family(loader) == Some("mod"))
            .cloned()
            .collect(),
        DownloadTab::Shaderpack => loaders
            .iter()
            .filter(|loader| loader_family(loader) == Some("shader"))
            .cloned()
            .collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn is_mod_loader(loader: &str) -> bool {
    loader_family(loader) == Some("mod")
}

/// Quilt 实例兼容 Fabric 文件；其余精确匹配。
pub(crate) fn loader_accepts(target: &str, file_loader: &str) -> bool {
    let target = target.to_ascii_lowercase();
    let file_loader = file_loader.to_ascii_lowercase();
    file_loader == target || (target == "quilt" && file_loader == "fabric")
}

pub(crate) fn version_applies_to_target(
    version: &CommunityVersion,
    target_mc: &str,
    target_loader: &str,
) -> bool {
    let loader_ok = version.loaders.is_empty()
        || version
            .loaders
            .iter()
            .any(|loader| loader_accepts(target_loader, loader));
    let mc_ok =
        version.game_versions.is_empty() || version.game_versions.iter().any(|mc| mc == target_mc);
    loader_ok && mc_ok
}

pub(crate) fn has_declared_incompat(version: &CommunityVersion) -> bool {
    version
        .dependencies
        .iter()
        .any(|dependency| dependency.relation == "incompatible")
}

pub(crate) fn required_project_ids(version: &CommunityVersion) -> Vec<String> {
    let mut seen = HashSet::new();
    version
        .dependencies
        .iter()
        .filter(|dependency| dependency.relation == "required" && !dependency.project_id.is_empty())
        .filter(|dependency| seen.insert(dependency.project_id.clone()))
        .map(|dependency| dependency.project_id.clone())
        .collect()
}

/// 依赖项目是否适用于目标实例；文件自身不适用时按声明原样展示。
pub(crate) fn dependency_applies_to_target(
    dependency: &CommunityDependencyItem,
    version: &CommunityVersion,
    target_mc: &str,
    target_loader: &str,
) -> bool {
    if target_loader.is_empty()
        || dependency.loaders.is_empty()
        || !version_applies_to_target(version, target_mc, target_loader)
    {
        return true;
    }
    dependency
        .loaders
        .iter()
        .any(|loader| loader_accepts(target_loader, loader))
}

/// 详情页本地筛选 + 排序：最高正式 MC 版本降序 → release/beta/alpha → 发布时间降序。
pub(crate) fn sorted_versions<'a>(
    versions: &'a [CommunityVersion],
    tab: DownloadTab,
    loader_filter: &str,
    game_filter: &str,
    release_only: bool,
) -> Vec<&'a CommunityVersion> {
    let mut rows: Vec<(&CommunityVersion, Option<Vec<u32>>)> = versions
        .iter()
        .filter(|version| version_matches_tab(tab, &version.loaders))
        .filter(|version| {
            loader_filter.is_empty()
                || version
                    .loaders
                    .iter()
                    .any(|loader| loader_accepts(loader_filter, loader))
        })
        .filter(|version| {
            game_filter.is_empty()
                || shown_game_versions(&version.game_versions, release_only)
                    .iter()
                    .any(|game| major_version(game) == game_filter)
        })
        .map(|version| (version, highest_release_version(version, release_only)))
        .collect();
    rows.sort_by(|(left, left_mc), (right, right_mc)| {
        match (left_mc, right_mc) {
            (Some(left_mc), Some(right_mc)) => {
                let by_game = compare_segments_desc(left_mc, right_mc);
                if by_game != std::cmp::Ordering::Equal {
                    return by_game;
                }
            }
            (None, Some(_)) => return std::cmp::Ordering::Greater,
            (Some(_), None) => return std::cmp::Ordering::Less,
            (None, None) => {}
        }
        let type_order = |kind: &str| match kind {
            "release" => 0,
            "beta" => 1,
            "alpha" => 2,
            _ => 3,
        };
        type_order(&left.version_type)
            .cmp(&type_order(&right.version_type))
            .then_with(|| right.date_published.cmp(&left.date_published))
    });
    rows.into_iter().map(|(version, _)| version).collect()
}

pub(crate) fn loader_filter_options(
    versions: &[CommunityVersion],
    tab: DownloadTab,
) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for version in versions {
        for loader in display_loaders(tab, &version.loaders) {
            if !values.contains(&loader) {
                values.push(loader);
            }
        }
    }
    let order = |loader: &str| match loader {
        "fabric" => 0,
        "forge" => 1,
        "neoforge" => 2,
        "quilt" => 3,
        "iris" => 4,
        "optifine" => 5,
        _ => 6,
    };
    values.sort_by_key(|loader| order(loader));
    values
}

pub(crate) fn game_filter_options(
    versions: &[CommunityVersion],
    tab: DownloadTab,
    loader_filter: &str,
    release_only: bool,
) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for version in versions {
        if !version_matches_tab(tab, &version.loaders) {
            continue;
        }
        if !loader_filter.is_empty()
            && !version
                .loaders
                .iter()
                .any(|loader| loader_accepts(loader_filter, loader))
        {
            continue;
        }
        for game in shown_game_versions(&version.game_versions, release_only) {
            let major = major_version(&game);
            if !values.contains(&major) {
                values.push(major);
            }
        }
    }
    values.sort_by(|a, b| {
        let left = release_segments(a).unwrap_or_default();
        let right = release_segments(b).unwrap_or_default();
        compare_segments_desc(&left, &right)
    });
    values
}

#[cfg(test)]
mod detail_tests {
    use super::{
        display_loaders, is_snapshot_version, major_version, sorted_versions,
        version_applies_to_target, version_matches_tab,
    };
    use crate::ui::pages::download::DownloadTab;
    use elytra_domain::game::community::CommunityVersion;

    fn version(id: &str, mc: &str, loader: &str, kind: &str, date: &str) -> CommunityVersion {
        CommunityVersion {
            version_id: id.into(),
            version_number: id.into(),
            game_versions: vec![mc.into()],
            game_version_range: None,
            loaders: vec![loader.into()],
            filename: format!("{id}.jar"),
            download_url: String::new(),
            file_size: 0,
            sha1: None,
            date_published: date.into(),
            downloads: 0,
            version_type: kind.into(),
            dependencies: Vec::new(),
        }
    }

    #[test]
    fn major_version_keeps_snapshot_without_prefix() {
        assert_eq!(major_version("1.20.4"), "1.20");
        assert_eq!(major_version("26.3-snapshot-8"), "26.3");
        assert!(is_snapshot_version("24w14a"));
        assert!(is_snapshot_version("26.3-snapshot-8"));
        assert!(!is_snapshot_version("26.3"));
    }

    #[test]
    fn tab_filter_keeps_matching_and_unknown_loaders() {
        assert!(version_matches_tab(DownloadTab::Mod, &["neoforge".into()]));
        assert!(!version_matches_tab(DownloadTab::Mod, &["iris".into()]));
        assert!(version_matches_tab(DownloadTab::Mod, &[]));
        assert!(version_matches_tab(DownloadTab::Mod, &["custom".into()]));
        assert_eq!(
            display_loaders(DownloadTab::Mod, &["neoforge".into(), "iris".into()]),
            vec!["neoforge"]
        );
    }

    #[test]
    fn target_compat_accepts_quilt_fabric_and_exact_mc() {
        let file = version("a", "1.20.4", "fabric", "release", "2024-01-01");
        assert!(version_applies_to_target(&file, "1.20.4", "quilt"));
        assert!(version_applies_to_target(&file, "1.20.4", "fabric"));
        assert!(!version_applies_to_target(&file, "1.20.1", "fabric"));
        assert!(!version_applies_to_target(&file, "1.20.4", "forge"));
    }

    #[test]
    fn sorting_prefers_highest_release_then_stable_then_newest() {
        let versions = vec![
            version("old", "1.20.1", "fabric", "release", "2024-01-01"),
            version("snapshot", "24w14a", "fabric", "release", "2025-01-01"),
            version("new-beta", "1.21", "fabric", "beta", "2025-02-01"),
            version("new-release", "1.21", "fabric", "release", "2024-12-01"),
            version("newer", "1.21.1", "fabric", "alpha", "2025-03-01"),
        ];
        let ids: Vec<&str> = sorted_versions(&versions, DownloadTab::Mod, "", "", true)
            .iter()
            .map(|version| version.version_id.as_str())
            .collect();
        assert_eq!(
            ids,
            vec!["newer", "new-release", "new-beta", "old", "snapshot"]
        );

        let filtered: Vec<&str> = sorted_versions(&versions, DownloadTab::Mod, "", "1.21", true)
            .iter()
            .map(|version| version.version_id.as_str())
            .collect();
        assert_eq!(filtered, vec!["newer", "new-release", "new-beta"]);
    }
}
