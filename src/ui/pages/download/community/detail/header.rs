//! 详情页项目信息卡：图标、名称、来源、简介与外部操作。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::model::community::CommunityDetailState;
use crate::ui::components::badge::{Badge, BadgeStyle, BadgeTone, badge};
use crate::ui::components::button::{ButtonSize, ButtonTone, button_sized};
use crate::ui::format::fmt_count;
use crate::ui::pages::download::DownloadTab;
use crate::ui::theme::*;

pub(super) fn card(
    shell: &Shell,
    detail: &CommunityDetailState,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let palette = shell.palette;
    let project = &detail.project;
    let show_zh = shell.settings.download.translate_mode == "zh";
    let title = if show_zh {
        project
            .title_zh
            .clone()
            .unwrap_or_else(|| project.title.clone())
    } else {
        project.title.clone()
    };
    let english = (show_zh && project.title_zh.is_some()).then(|| project.title.clone());
    let description = if show_zh {
        project
            .translated
            .clone()
            .unwrap_or_else(|| project.description.clone())
    } else {
        project.description.clone()
    };
    let source_label = if detail.source == "modrinth" {
        "Modrinth"
    } else {
        "CurseForge"
    };
    let source_color = if detail.source == "modrinth" {
        palette.brand
    } else {
        palette.warning
    };
    let downloads = t!(
        "download.detail.downloads",
        count = fmt_count(project.downloads)
    )
    .to_string();

    let icon = if let Some(url) = &project.icon_url {
        if let Some(image) = shell.community_icon(url) {
            img(ImageSource::Render(image.clone()))
                .size(px(44.))
                .rounded(px(radius::SM))
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        } else {
            placeholder_icon()
        }
    } else {
        placeholder_icon()
    };

    let source_url = project.page_url.clone();
    let source_button = (!source_url.is_empty()).then(|| {
        detail_action_button(shell, "cd-goto-source", cx)
            .on_click(cx.listener(move |_this, _, _, cx| {
                cx.open_url(&source_url);
            }))
            .child(t!("download.detail.gotoSource", source = source_label).to_string())
    });
    let mcmod = (detail.tab != DownloadTab::Shaderpack && detail.tab != DownloadTab::Worlds)
        .then(|| mcmod_url(project.mcmod_id, &project.title))
        .flatten();
    let mcmod_button = mcmod.map(|url| {
        detail_action_button(shell, "cd-goto-mcmod", cx)
            .on_click(cx.listener(move |_this, _, _, cx| {
                cx.open_url(&url);
            }))
            .child(t!("download.detail.gotoMcmod").to_string())
    });
    let copy_text = if show_zh {
        project
            .title_zh
            .as_ref()
            .map(|title_zh| format!("{title_zh} | {}", project.title))
            .unwrap_or_else(|| project.title.clone())
    } else {
        project.title.clone()
    };
    let copy_button = detail_action_button(shell, "cd-copy-name", cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(copy_text.clone()));
            this.show_toast(t!("download.detail.copiedName").to_string(), cx);
        }))
        .child(t!("download.detail.copyName").to_string());

    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w(px(0.))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(rgba(palette.border_default))
        .bg(rgba(palette.surface_card))
        .p(px(spacing::N14))
        .px(px(spacing::N16))
        .gap(px(spacing::N12))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N12))
                .w_full()
                .min_w(px(0.))
                .child(icon)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(spacing::N8))
                        .child(
                            div()
                                .flex_none()
                                .max_w(relative(0.52))
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(font::MD))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba(palette.text_primary))
                                .child(title),
                        )
                        .children(english.map(|english| {
                            div()
                                .flex_none()
                                .max_w(relative(0.3))
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(font::XS))
                                .text_color(rgba(palette.text_tertiary))
                                .child(format!("| {english}"))
                        }))
                        .child(badge(
                            shell,
                            Badge::new(source_label, BadgeTone::Color(source_color))
                                .style(BadgeStyle::Solid)
                                .tiny(),
                        ))
                        .child(div().flex_1())
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(font::XS))
                                .text_color(rgba(palette.text_tertiary))
                                .child(downloads),
                        ),
                ),
        )
        .child(
            div()
                .w_full()
                .pt(px(spacing::N12))
                .border_t_1()
                .border_color(rgba(palette.border_default))
                .text_size(px(font::SM))
                .line_height(relative(font::LH_RELAXED))
                .text_color(rgba(palette.text_secondary))
                .child(description),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .w_full()
                .pt(px(spacing::N12))
                .border_t_1()
                .border_color(rgba(palette.border_default))
                .children(source_button)
                .children(mcmod_button)
                .child(copy_button),
        )
        .into_any_element()
}

fn detail_action_button(shell: &Shell, id: &'static str, cx: &Context<Shell>) -> Stateful<Div> {
    button_sized(shell, id, ButtonTone::Secondary, ButtonSize::Md, false, cx)
        .flex_1()
        .h(px(34.))
        .rounded(px(radius::MD))
        .text_size(px(font::BASE))
}

fn placeholder_icon() -> AnyElement {
    div()
        .flex_none()
        .size(px(44.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::SM))
        .bg(rgba(0x9CA3AF33))
        .child(
            Icon::new(IconName::Box)
                .size(px(24.))
                .text_color(rgba(0x9CA3AFFF)),
        )
        .into_any_element()
}

fn mcmod_url(id: Option<u32>, title: &str) -> Option<String> {
    if let Some(id) = id {
        return Some(format!("https://www.mcmod.cn/class/{id}.html"));
    }
    if title.is_empty() {
        return None;
    }
    Some(format!(
        "https://search.mcmod.cn/s?key={}&mold=0",
        percent_encode(title)
    ))
}

/// 仅用于查询串的 UTF-8 百分号编码，避免引入额外 URL 依赖。
fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len() * 3);
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
