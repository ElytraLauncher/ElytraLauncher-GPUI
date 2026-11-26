//! 社区资源条目：图标、标题、来源、下载量、简介、Loader 与版本范围。
//! 所有社区分类共用；点击行为由调用方传入。

use elytra_domain::game::community::CommunitySearchResult;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::format::fmt_count;
use crate::ui::theme::*;

fn loader_color(name: &str, dark: bool) -> Option<u32> {
    match (name, dark) {
        ("fabric", false) => Some(0xD97706FF),
        ("fabric", true) => Some(0xFBBF24FF),
        ("forge", false) => Some(0xDC2626FF),
        ("forge", true) => Some(0xF87171FF),
        ("neoforge", false) => Some(0x16A34AFF),
        ("neoforge", true) => Some(0x34D399FF),
        ("quilt", false) => Some(0x7C3AEDFF),
        ("quilt", true) => Some(0xC4B5FDFF),
        ("optifine", false) => Some(0x0284C7FF),
        ("optifine", true) => Some(0x38BDF8FF),
        _ => None,
    }
}

pub(crate) fn community_item(
    shell: &Shell,
    id: SharedString,
    project: &CommunitySearchResult,
    source: &'static str,
    show_source: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let palette = shell.palette;
    let title = project
        .title_zh
        .clone()
        .unwrap_or_else(|| project.title.clone());
    let english = project.title_zh.as_ref().map(|_| project.title.clone());
    let description = project
        .translated
        .clone()
        .unwrap_or_else(|| project.description.clone());
    let dark = shell.effective_theme_mode() == ThemeMode::Dark;
    let mut loaders = div().flex().items_center().gap(px(spacing::N4));
    for loader in &project.loaders {
        let color = loader_color(loader, dark).unwrap_or(palette.brand);
        loaders = loaders.child(
            div()
                .px(px(spacing::N4))
                .py(px(1.))
                .rounded(px(radius::XS))
                .bg(rgba(color & 0xFFFFFF3A))
                .text_size(px(font::XXS))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(color))
                .child(loader.clone()),
        );
    }

    div()
        .id(id)
        .flex()
        .items_center()
        .w_full()
        .min_w(px(0.))
        .overflow_hidden()
        .gap(px(spacing::N12))
        .px(px(spacing::N14))
        .py(px(spacing::N8))
        .border_b_1()
        .border_color(rgba(palette.border_default))
        .cursor_pointer()
        .hover(|style| style.bg(rgba(palette.surface_hover)))
        .on_click(on_click)
        .child(if let Some(url) = &project.icon_url {
            if let Some(image) = shell.community_icons.get(url) {
                img(ImageSource::Render(image.clone()))
                    .size(px(32.))
                    .rounded(px(radius::SM))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else {
                div()
                    .size(px(32.))
                    .rounded(px(radius::SM))
                    .bg(rgba(palette.border_default))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::Box)
                            .size(px(20.))
                            .text_color(rgba(palette.text_tertiary)),
                    )
                    .into_any_element()
            }
        } else {
            div()
                .size(px(32.))
                .rounded(px(radius::SM))
                .bg(rgba(palette.border_default))
                .into_any_element()
        })
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .w_full()
                        .gap(px(spacing::N8))
                        .min_w(px(0.))
                        .overflow_hidden()
                        .child(
                            div()
                                .flex_none()
                                .max_w(relative(0.5))
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(font::BASE))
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
                                .child(format!(" | {english}"))
                        }))
                        .children(if show_source {
                            let curseforge = source != "modrinth";
                            Some(
                                div()
                                    .flex_none()
                                    .rounded(px(radius::XS))
                                    .bg(rgba(if curseforge {
                                        palette.warning
                                    } else {
                                        palette.brand
                                    }))
                                    .px(px(spacing::N5))
                                    .py(px(1.))
                                    .text_size(px(font::XXS))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(palette.text_inverse))
                                    .child(if curseforge { "CurseForge" } else { "Modrinth" }),
                            )
                        } else {
                            None
                        })
                        .child(div().flex_1())
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(font::XS))
                                .text_color(rgba(palette.text_tertiary))
                                .child(
                                    t!(
                                        "download.search.downloads",
                                        count = fmt_count(project.downloads)
                                    )
                                    .to_string(),
                                ),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .max_w(relative(1.0))
                        .min_w(px(0.))
                        .overflow_hidden()
                        .truncate()
                        .text_size(px(font::SM))
                        .text_color(rgba(palette.text_secondary))
                        .child(description),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .w_full()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .gap(px(spacing::N6))
                        .child(loaders)
                        .child(div().flex_1())
                        .children(project.game_version_range.clone().map(|range| {
                            div()
                                .flex_none()
                                .px(px(spacing::N5))
                                .py(px(1.))
                                .rounded(px(radius::XS))
                                .bg(rgba(palette.surface_hover))
                                .text_size(px(font::XXS))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba(palette.text_secondary))
                                .child(range)
                        })),
                ),
        )
        .into_any_element()
}
