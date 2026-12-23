use super::*;

pub(crate) fn info_chip(text: String) -> AnyElement {
    Tag::tone(text, TagTone::Neutral).into_any_element()
}

pub(crate) fn muted_line(text: String) -> AnyElement {
    Text::new(text)
        .tone(TextTone::Tertiary)
        .size(TextSize::Xs)
        .into_any_element()
}

pub(crate) fn warning_line(text: String, cx: &App) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(spacing::N6))
        .child(
            Icon::new(IconName::CircleAlert)
                .size(px(size::ICON_XS))
                .text_color(rgba(Tone::Warning.color(cx))),
        )
        .child(
            Text::new(text)
                .tone(TextTone::Warning)
                .size(TextSize::Xs)
                .line_height(font::LH_NORMAL),
        )
        .into_any_element()
}

pub(crate) fn mod_row(item: &UpgradeModReport, cx: &App) -> AnyElement {
    let (icon, tone, text_tone, label) = match item.status {
        UpgradeModStatus::Compatible => (
            IconName::Check,
            Tone::Success,
            TextTone::Success,
            t!("settings.version.setup.upgrade.status.compatible").to_string(),
        ),
        UpgradeModStatus::Update => (
            IconName::ArrowUp,
            Tone::Warning,
            TextTone::Warning,
            t!("settings.version.setup.upgrade.status.update").to_string(),
        ),
        UpgradeModStatus::Incompatible => (
            IconName::X,
            Tone::Danger,
            TextTone::Danger,
            t!("settings.version.setup.upgrade.status.incompatible").to_string(),
        ),
        UpgradeModStatus::Unknown => (
            IconName::CircleAlert,
            Tone::Neutral,
            TextTone::Tertiary,
            t!("settings.version.setup.upgrade.status.unknown").to_string(),
        ),
    };
    let mut meta = Vec::new();
    if let Some(id) = &item.mod_id {
        meta.push(id.clone());
    }
    if let Some(version) = &item.current_version {
        meta.push(
            t!(
                "settings.version.setup.upgrade.currentVersion",
                version = version.clone()
            )
            .to_string(),
        );
    }
    if item.status != UpgradeModStatus::Update
        && let Some(version) = &item.compatible_version
    {
        meta.push(
            t!(
                "settings.version.setup.upgrade.compatibleVersion",
                version = version.clone()
            )
            .to_string(),
        );
    }
    let reason = mod_reason(item);
    Surface::outline()
        .flex()
        .items_start()
        .gap(px(spacing::N8))
        .p(px(spacing::N8))
        .rounded(px(radius::XS))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(spacing::N4))
                .child(
                    Icon::new(icon)
                        .size(px(size::ICON_XS))
                        .text_color(rgba(tone.color(cx))),
                )
                .child(Text::new(label).tone(text_tone).size(TextSize::Xs)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .child(
                    Text::new(item.file_name.clone())
                        .tone(TextTone::Primary)
                        .size(TextSize::Sm)
                        .overflow_hidden()
                        .text_ellipsis(),
                )
                .child(
                    Text::new(meta.join(" · "))
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs),
                ),
        )
        .child(
            Text::new(reason)
                .tone(TextTone::Secondary)
                .size(TextSize::Xs)
                .flex_none()
                .max_w(px(size::FIELD_MAX_W_MD)),
        )
        .into_any_element()
}

pub(crate) fn mod_reason(item: &UpgradeModReport) -> String {
    if item.status == UpgradeModStatus::Update
        && let Some(version) = &item.compatible_version
    {
        return t!(
            "settings.version.setup.upgrade.reasons.updateAvailable",
            version = version.clone()
        )
        .to_string();
    }
    let Some(reason) = &item.reason else {
        return String::new();
    };
    let key = format!("settings.version.setup.upgrade.reasons.{reason}");
    let text = t!(key.as_str()).to_string();
    if text == key {
        return reason.clone();
    }
    match &item.reason_detail {
        Some(detail) if !detail.is_empty() => text.replace("%{detail}", detail),
        _ => text,
    }
}

pub(crate) fn pending_to(
    pending: &elytra_domain::game::version::upgrade::UpgradeBackupMeta,
) -> String {
    if let Some(to) = pending.to_version.as_ref()
        && to != &pending.from_version
    {
        return to.clone();
    }
    if pending.target_loader == "vanilla" {
        pending.target_mc.clone()
    } else {
        format!(
            "{}-{}-{}",
            pending.target_mc,
            pending.target_loader,
            pending.target_loader_version.clone().unwrap_or_default()
        )
    }
}

pub(crate) fn loader_min_version(loader: &str) -> Option<&'static str> {
    match loader {
        "neoforge" => Some("1.20.2"),
        "forge" => Some("1.1"),
        "fabric" => Some("1.14"),
        "quilt" => Some("1.14.4"),
        "optifine" => Some("1.2.5"),
        _ => None,
    }
}

pub(crate) fn version_tuple(value: &str) -> Vec<u32> {
    value
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u32>().ok())
        .collect()
}

pub(crate) fn version_gte(value: &str, min: &str) -> bool {
    let a = version_tuple(value);
    let b = version_tuple(min);
    for index in 0..a.len().max(b.len()) {
        let left = a.get(index).copied().unwrap_or(0);
        let right = b.get(index).copied().unwrap_or(0);
        if left != right {
            return left > right;
        }
    }
    true
}
