//! 社区资源文件行：已识别显示 Modrinth 标题/简介/图标，未识别回退本地文件。

use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::community_parts::{ProjectAvatarSpec, project_avatar};
use crate::ui::components::list_row::{ResourceRow, resource_row};
use crate::ui::ds::tone::Tone;
use crate::ui::theme::*;

pub(crate) struct CommunityFileRowSpec {
    pub id: SharedString,
    pub title: String,
    pub local_name: String,
    pub description: Option<String>,
    pub meta: String,
    pub icon_url: Option<String>,
    pub fallback_icon: IconName,
    pub selected: bool,
    pub disabled: bool,
    pub pending: bool,
    pub failed: bool,
}

/// 行文本顺序：识别状态 / 简介 / 本地文件名 / 大小与禁用标记。
pub(crate) fn community_file_row(
    shell: &Shell,
    spec: CommunityFileRowSpec,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &Context<Shell>,
) -> AnyElement {
    let brand = Tone::Brand.color(cx);
    let leading: AnyElement = project_avatar(
        shell,
        ProjectAvatarSpec {
            url: spec.icon_url.clone(),
            size: 36.,
            radius: radius::MD,
            fallback_icon: Some(spec.fallback_icon),
            icon_size: size::ICON_MD,
            fallback_bg: brand & 0xFFFFFF14,
            fallback_fg: brand,
        },
    );
    let mut parts: Vec<String> = Vec::new();
    if spec.pending {
        parts.push(t!("settings.version.setup.mods.identifyingRow").to_string());
    } else if spec.failed {
        parts.push(t!("settings.version.setup.mods.notIdentified").to_string());
    }
    if let Some(description) = spec.description.filter(|text| !text.trim().is_empty()) {
        parts.push(description);
    } else if spec.title != spec.local_name {
        parts.push(spec.local_name.clone());
    }
    if !spec.meta.is_empty() {
        parts.push(spec.meta.clone());
    }
    let row = resource_row(
        shell,
        ResourceRow::new(spec.id, leading, spec.title)
            .subtitle(parts.join(" · "))
            .selected(spec.selected)
            .tail_width(0.),
        Some(Box::new(on_click)),
        cx,
    );
    if spec.disabled {
        div()
            .w_full()
            .min_w(px(0.))
            .overflow_hidden()
            .opacity(0.62)
            .child(row)
            .into_any_element()
    } else {
        row
    }
}
