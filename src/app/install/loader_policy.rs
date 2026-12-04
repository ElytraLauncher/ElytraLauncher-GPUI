//! ModLoader 版本适用性：进入原版详情前先按 MC 版本过滤，避免无关卡片闪现。

const LOADER_MIN_VERSION: [&str; 5] = ["1.14", "1.14.4", "1.1", "1.20.2", "1.2.5"];

/// 仅按 MC 版本判断该 Loader 是否值得查询/展示，索引顺序为
/// `[Fabric, Quilt, Forge, NeoForge, OptiFine]`。
pub(crate) fn loader_supported(index: usize, mc_version: &str) -> bool {
    LOADER_MIN_VERSION
        .get(index)
        .is_none_or(|min| version_gte(mc_version, min))
}

/// 是否在详情页展示。OptiFine 在 1.21+ 与 Fabric/Quilt 不能共存。
pub(crate) fn loader_visible(index: usize, mc_version: &str, main_loader: Option<usize>) -> bool {
    if !loader_supported(index, mc_version) {
        return false;
    }
    if index < 4 {
        return main_loader.is_none_or(|main| main == index);
    }
    !(version_gte(mc_version, "1.21") && matches!(main_loader, Some(0 | 1)))
}

/// 比较点分版本号；忽略前缀与预发布后缀，缺失段按 0 处理。
fn version_gte(version: &str, min: &str) -> bool {
    let version = version_tuple(version);
    let min = version_tuple(min);
    for index in 0..version.len().max(min.len()) {
        let current = version.get(index).copied().unwrap_or(0);
        let required = min.get(index).copied().unwrap_or(0);
        if current != required {
            return current > required;
        }
    }
    true
}

fn version_tuple(version: &str) -> Vec<u64> {
    let legacy = matches!(version.chars().next(), Some('a' | 'b' | 'c'))
        || version.starts_with("rd-")
        || version.starts_with("inf-");
    if legacy {
        return vec![0];
    }
    let start = version
        .char_indices()
        .find_map(|(index, ch)| ch.is_ascii_digit().then_some(index))
        .unwrap_or(version.len());
    let numeric = version[start..]
        .split(|ch: char| !ch.is_ascii_digit() && ch != '.')
        .next()
        .unwrap_or("");
    let mut parts: Vec<u64> = numeric
        .split('.')
        .map(|part| part.parse().unwrap_or(0))
        .collect();
    while parts.last() == Some(&0) {
        parts.pop();
    }
    if parts.is_empty() {
        parts.push(0);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_loaders_before_min_version() {
        assert!(!loader_supported(0, "1.13.2"), "Fabric 1.14 之前不可选");
        assert!(loader_supported(0, "1.14"), "Fabric 1.14 起可选");
        assert!(!loader_supported(1, "1.14"), "Quilt 1.14.4 之前不可选");
        assert!(loader_supported(1, "1.14.4"), "Quilt 1.14.4 起可选");
        assert!(loader_supported(2, "1.1"), "Forge 1.1 起可选");
        assert!(!loader_supported(3, "1.20.1"), "NeoForge 1.20.2 之前不可选");
        assert!(loader_supported(3, "1.20.2"), "NeoForge 1.20.2 起可选");
        assert!(!loader_supported(4, "1.2.4"), "OptiFine 1.2.5 之前不可选");
        assert!(loader_supported(4, "1.2.5"), "OptiFine 1.2.5 起可选");
    }

    #[test]
    fn filters_legacy_prerelease_versions() {
        assert!(!loader_supported(2, "b1.8.1"), "beta 版本不应展示 Forge");
        assert!(
            !loader_supported(4, "a1.2.6"),
            "alpha 版本不应展示 OptiFine"
        );
        assert!(
            !loader_supported(2, "rd-132211"),
            "pre-classic 不应展示 Forge"
        );
    }

    #[test]
    fn optifine_hides_for_modded_modern_versions() {
        assert!(loader_visible(4, "1.20.1", Some(0)), "1.20 OptiFine 仍可选");
        assert!(
            !loader_visible(4, "1.21", Some(0)),
            "1.21 起 Fabric 不应再展示 OptiFine"
        );
        assert!(
            loader_visible(4, "1.21", Some(2)),
            "Forge 仍可搭配 OptiFine"
        );
    }
}
