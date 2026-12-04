use super::*;

pub(crate) fn is_april_fools(version: &VersionMeta) -> bool {
    version.release_time.get(5..10) == Some("04-01")
}

pub(crate) fn version_icon(version: Option<&VersionMeta>) -> &'static str {
    match version.map(|v| v.r#type.as_str()) {
        Some("release") => "assets/vanilla/grass.png",
        Some("snapshot") => "assets/vanilla/command.png",
        Some(t) if t.starts_with("old_") => "assets/vanilla/cobble.png",
        _ => "assets/vanilla/grass.png",
    }
}
