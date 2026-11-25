//! 启动器辅助桩（JDK 自动选择；完整迁移随后接线）。

use crate::core::jdk::model::JdkInfo;

/// 选择满足主版本要求的最低可用 JDK。
pub fn auto_pick_jdk(jdks: &[JdkInfo], required: u32) -> Option<JdkInfo> {
    jdks.iter()
        .filter_map(|info| {
            let major: u32 = info.version.split('.').next()?.parse().ok()?;
            (major >= required).then_some((major, info.clone()))
        })
        .min_by_key(|(major, _)| *major)
        .map(|(_, info)| info)
}
