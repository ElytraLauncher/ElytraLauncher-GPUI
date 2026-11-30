//! 社区资源共用部件：项目图标与来源徽标，避免列表、详情、依赖面板各写一套。

use crate::ui::ds::icon::Icon;
use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::components::badge::{Badge, BadgeStyle, BadgeTone, badge};
use crate::ui::ds::tone::Tone;

pub(crate) struct ProjectAvatarSpec {
    pub url: Option<String>,
    pub size: f32,
    pub radius: f32,
    pub fallback_icon: Option<IconName>,
    pub icon_size: f32,
    pub fallback_bg: u32,
    pub fallback_fg: u32,
}

/// 社区项目图标：命中缓存用图片，否则按调用方配置回退为纯色块或图标块。
pub(crate) fn project_avatar(shell: &Shell, spec: ProjectAvatarSpec) -> AnyElement {
    if let Some(image) = spec
        .url
        .as_deref()
        .and_then(|url| shell.community_icon(url))
    {
        return img(ImageSource::Render(image))
            .flex_none()
            .size(px(spec.size))
            .rounded(px(spec.radius))
            .object_fit(ObjectFit::Contain)
            .into_any_element();
    }
    let mut fallback = div()
        .flex_none()
        .size(px(spec.size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(spec.radius))
        .bg(rgba(spec.fallback_bg));
    if let Some(icon) = spec.fallback_icon {
        fallback = fallback.child(
            Icon::new(icon)
                .size(px(spec.icon_size))
                .text_color(rgba(spec.fallback_fg)),
        );
    }
    fallback.into_any_element()
}

/// 社区来源徽标：CurseForge 橙色，Modrinth 品牌色。
pub(crate) fn source_badge(shell: &Shell, source: &str, cx: &App) -> AnyElement {
    let curseforge = source != "modrinth";
    badge(
        shell,
        Badge::new(
            if curseforge { "CurseForge" } else { "Modrinth" },
            BadgeTone::Color(
                (if curseforge {
                    Tone::Warning
                } else {
                    Tone::Brand
                })
                .color(cx),
            ),
        )
        .style(BadgeStyle::Solid)
        .tiny(),
    )
}
