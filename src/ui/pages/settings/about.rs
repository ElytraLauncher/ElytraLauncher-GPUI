//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;

impl Shell {
    pub(crate) fn settings_about_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let version = env!("CARGO_PKG_VERSION");
        let repo = "https://github.com/nefelibetas/ElytraLauncher";
        let issues = "https://github.com/nefelibetas/ElytraLauncher/issues";
        let releases = "https://github.com/nefelibetas/ElytraLauncher/releases";
        let license = "https://github.com/nefelibetas/ElytraLauncher/blob/main/LICENSE";
        let third_party =
            "https://github.com/nefelibetas/ElytraLauncher/blob/main/THIRD-PARTY-NOTICES.md";
        let security = "https://github.com/nefelibetas/ElytraLauncher/blob/main/SECURITY.md";

        let quick_btn =
            |id: &'static str, label: String, icon: Option<IconName>| -> Stateful<Div> {
                let mut button = div()
                    .id(SharedString::from(format!("ab-quick-{id}")))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .h(px(28.))
                    .px(px(10.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .bg(rgba(palette.surface_card))
                    .cursor_pointer()
                    .text_size(px(12.))
                    .text_color(rgba(palette.text_secondary))
                    .hover(|style| {
                        style
                            .text_color(rgba(palette.brand))
                            .border_color(rgba(palette.brand))
                    });
                if let Some(icon) = icon {
                    button = button.child(Icon::new(icon).size(px(13.)));
                }
                button.child(label)
            };
        let open_link = |url: &'static str| {
            cx.listener(move |_this: &mut Shell, _, _, cx| {
                cx.open_url(url);
                cx.notify();
            })
        };
        let copy_version = {
            let info = format!("Elytra Launcher {version}");
            cx.listener(move |_this: &mut Shell, _, _, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(info.clone()));
                cx.notify();
            })
        };
        let hero = div()
            .flex()
            .items_center()
            .gap(px(16.))
            .px(px(24.))
            .py(px(20.))
            .bg(rgba(palette.surface_card))
            .border_1()
            .border_color(rgba(palette.border_default))
            .rounded(px(12.))
            .child(
                img(std::path::Path::new("assets/icon.png"))
                    .size(px(64.))
                    .rounded(px(14.)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w(px(0.))
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(10.))
                            .child(
                                div()
                                    .text_size(px(20.))
                                    .text_color(rgba(palette.text_primary))
                                    .child("Elytra Launcher"),
                            )
                            .child(
                                div()
                                    .px(px(8.))
                                    .py(px(2.))
                                    .rounded(px(999.))
                                    .bg(rgba(palette.surface_hover))
                                    .text_size(px(11.5))
                                    .text_color(rgba(palette.text_secondary))
                                    .child(
                                        t!("settings.about.version", version = version).to_string(),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .mb(px(10.))
                            .text_size(px(12.5))
                            .text_color(rgba(palette.text_secondary))
                            .child(t!("settings.about.tagline").to_string()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.))
                            .child(
                                quick_btn("repo", t!("settings.about.repo").to_string(), None)
                                    .on_click(open_link(repo)),
                            )
                            .child(
                                quick_btn("issues", t!("settings.about.issues").to_string(), None)
                                    .on_click(open_link(issues)),
                            )
                            .child(
                                quick_btn(
                                    "releases",
                                    t!("settings.about.releases").to_string(),
                                    None,
                                )
                                .on_click(open_link(releases)),
                            )
                            .child(
                                quick_btn(
                                    "copy",
                                    t!("settings.about.copyVersion").to_string(),
                                    Some(IconName::Copy),
                                )
                                .on_click(copy_version),
                            )
                            .child(quick_btn(
                                "update",
                                t!("settings.about.checkUpdate").to_string(),
                                Some(IconName::RefreshCw),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .h(px(26.))
                            .mt(px(6.))
                            .text_size(px(12.))
                            .text_color(rgba(palette.text_tertiary))
                            .child(t!("settings.about.updateHint").to_string()),
                    ),
            );

        let section_title = |title: String| {
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(palette.text_primary))
                .child(title)
        };
        let section_note = |note: String| {
            div()
                .text_size(px(11.5))
                .text_color(rgba(palette.text_tertiary))
                .child(note)
        };
        let link_btn = |label: String, url: &'static str, cx: &mut Context<Shell>| -> AnyElement {
            div()
                .id(SharedString::from(format!("ab-link-{url}-{label}")))
                .flex()
                .items_center()
                .gap(px(3.))
                .cursor_pointer()
                .text_size(px(12.))
                .text_color(rgba(palette.brand))
                .on_click(cx.listener(move |_this, _, _, cx| {
                    cx.open_url(url);
                    cx.notify();
                }))
                .child(label)
                .child(Icon::new(IconName::ExternalLink).size(px(11.)))
                .into_any_element()
        };
        let feature_card = |name: &'static str,
                            icon: &'static str,
                            desc: String,
                            recommend: String,
                            note: String,
                            links: Vec<(String, &'static str)>,
                            featured: bool,
                            cx: &mut Context<Shell>|
         -> AnyElement {
            let icon_size = if featured { 60. } else { 52. };
            let link_row: Vec<AnyElement> = links
                .into_iter()
                .map(|(label, url)| link_btn(label, url, cx))
                .collect();
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .px(px(18.))
                .py(px(16.))
                .bg(rgba(palette.surface_card))
                .border_1()
                .border_color(if featured {
                    rgba(palette.brand)
                } else {
                    rgba(palette.border_default)
                })
                .rounded(px(12.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(12.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(icon_size))
                                .flex_none()
                                .p(px(4.))
                                .rounded(px(12.))
                                .bg(rgba(palette.surface_card))
                                .child(img(std::path::Path::new(icon)).size(px(icon_size - 8.))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .mb(px(4.))
                                        .text_size(px(15.))
                                        .text_color(rgba(palette.text_primary))
                                        .child(name),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .line_height(relative(1.6))
                                        .text_color(rgba(palette.text_secondary))
                                        .child(desc),
                                ),
                        ),
                )
                .child(
                    div()
                        .px(px(10.))
                        .py(px(8.))
                        .rounded(px(6.))
                        .bg(rgba(palette.surface_hover))
                        .text_size(px(12.5))
                        .line_height(relative(1.6))
                        .text_color(rgba(palette.text_primary))
                        .child(recommend),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(relative(1.5))
                        .text_color(rgba(palette.text_tertiary))
                        .child(note),
                )
                .child(div().flex().flex_wrap().gap(px(10.)).children(link_row))
                .into_any_element()
        };

        let credit_card = |name: String,
                           icon: Option<&'static str>,
                           desc: String,
                           url: &'static str,
                           cx: &mut Context<Shell>|
         -> AnyElement {
            let card = div()
                .id(SharedString::from(format!("ab-credit-{name}")))
                .flex()
                .items_start()
                .gap(px(10.))
                .px(px(12.))
                .py(px(10.))
                .bg(rgba(palette.surface_card))
                .border_1()
                .border_color(rgba(palette.border_default))
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|style| {
                    style
                        .bg(rgba(palette.surface_hover))
                        .border_color(rgba(palette.brand))
                })
                .on_click(cx.listener(move |_this, _, _, cx| {
                    cx.open_url(url);
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(32.))
                        .flex_none()
                        .p(px(3.))
                        .rounded(px(8.))
                        .bg(rgba(palette.surface_card))
                        .child(match icon {
                            Some(path) => img(std::path::Path::new(path))
                                .size(px(26.))
                                .into_any_element(),
                            None => Icon::new(IconName::Waypoints)
                                .size(px(20.))
                                .text_color(rgba(palette.text_secondary))
                                .into_any_element(),
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(rgba(palette.text_primary))
                                .child(name),
                        )
                        .child(
                            div()
                                .mt(px(2.))
                                .text_size(px(11.))
                                .line_height(relative(1.5))
                                .text_color(rgba(palette.text_tertiary))
                                .child(desc),
                        ),
                );
            card.into_any_element()
        };

        let grid = |cards: Vec<AnyElement>| div().grid().grid_cols(3).gap(px(8.)).children(cards);

        let data_cards = vec![
            credit_card(
                "MCIM".into(),
                Some("assets/thanks/mcim.png"),
                t!("settings.about.credits.mcim").to_string(),
                "https://www.mcimirror.top/",
                cx,
            ),
            credit_card(
                t!("settings.about.credits.mcmodName").to_string(),
                Some("assets/thanks/mcmod.png"),
                t!("settings.about.credits.mcmod").to_string(),
                "https://www.mcmod.cn/",
                cx,
            ),
            credit_card(
                "BMCLAPI".into(),
                Some("assets/thanks/bmclapi.png"),
                t!("settings.about.credits.bmclapi").to_string(),
                "https://bmclapi2.bangbang93.com/",
                cx,
            ),
            credit_card(
                "Modrinth".into(),
                Some("assets/thanks/modrinth.png"),
                t!("settings.about.credits.modrinth").to_string(),
                "https://modrinth.com/",
                cx,
            ),
            credit_card(
                "CurseForge".into(),
                Some("assets/thanks/curseforge.svg"),
                t!("settings.about.credits.curseforge").to_string(),
                "https://www.curseforge.com/minecraft",
                cx,
            ),
        ];
        let network_cards = vec![
            credit_card(
                "EasyTier".into(),
                Some("assets/thanks/easytier.png"),
                t!("settings.about.credits.easytier").to_string(),
                "https://github.com/EasyTier/EasyTier",
                cx,
            ),
            credit_card(
                t!("settings.about.credits.terracottaName").to_string(),
                None,
                t!("settings.about.credits.terracotta").to_string(),
                "https://github.com/burningtnt/Terracotta",
                cx,
            ),
        ];
        let loader_cards = vec![
            credit_card(
                "Fabric".into(),
                Some("assets/loader/fabric.png"),
                t!("settings.about.credits.fabric").to_string(),
                "https://fabricmc.net/",
                cx,
            ),
            credit_card(
                "Quilt".into(),
                Some("assets/loader/quilt.png"),
                t!("settings.about.credits.quilt").to_string(),
                "https://quiltmc.org/",
                cx,
            ),
            credit_card(
                "Forge".into(),
                Some("assets/loader/forge.png"),
                t!("settings.about.credits.forge").to_string(),
                "https://files.minecraftforge.net/",
                cx,
            ),
            credit_card(
                "NeoForge".into(),
                Some("assets/loader/neoforge.png"),
                t!("settings.about.credits.neoforge").to_string(),
                "https://neoforged.net/",
                cx,
            ),
            credit_card(
                "OptiFine".into(),
                Some("assets/loader/optifine.png"),
                t!("settings.about.credits.optifine").to_string(),
                "https://optifine.net/",
                cx,
            ),
        ];
        let runtime_cards = vec![
            credit_card(
                "Mojang".into(),
                Some("assets/thanks/minecraft.png"),
                t!("settings.about.credits.mojang").to_string(),
                "https://www.minecraft.net/",
                cx,
            ),
            credit_card(
                "Azul".into(),
                Some("assets/thanks/azul.png"),
                t!("settings.about.credits.azul").to_string(),
                "https://www.azul.com/downloads/",
                cx,
            ),
        ];

        let pcl2 = feature_card(
            "PCL2",
            "assets/thanks/pcl2.png",
            t!("settings.about.credits.pcl2.desc").to_string(),
            t!("settings.about.credits.pcl2.recommend").to_string(),
            t!("settings.about.credits.pcl2.note").to_string(),
            vec![
                (
                    t!("settings.about.credits.pcl2.repo").to_string(),
                    "https://github.com/Meloong-Git/PCL",
                ),
                (
                    t!("settings.about.credits.pcl2.license").to_string(),
                    "https://github.com/Meloong-Git/PCL/blob/ade6e04c6eab65e945b0fc51faae1ba8e714245c/LICENCE",
                ),
            ],
            true,
            cx,
        );
        let hmcl = feature_card(
            "HMCL",
            "assets/thanks/hmcl.png",
            t!("settings.about.credits.hmcl.desc").to_string(),
            t!("settings.about.credits.hmcl.recommend").to_string(),
            t!("settings.about.credits.hmcl.note").to_string(),
            vec![
                (
                    t!("settings.about.credits.hmcl.repo").to_string(),
                    "https://github.com/HMCL-dev/HMCL",
                ),
                (
                    t!("settings.about.credits.hmcl.download").to_string(),
                    "https://github.com/HMCL-dev/HMCL/releases",
                ),
            ],
            false,
            cx,
        );

        let license_card = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(18.))
            .py(px(16.))
            .bg(rgba(palette.surface_card))
            .border_1()
            .border_color(rgba(palette.border_default))
            .rounded(px(12.))
            .child(section_title(
                t!("settings.about.license.title").to_string(),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_baseline()
                    .gap(px(10.))
                    .text_size(px(12.5))
                    .text_color(rgba(palette.text_secondary))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(palette.text_primary))
                            .child(t!("settings.about.license.gpl").to_string()),
                    )
                    .child(t!("settings.about.license.copyright").to_string()),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(10.))
                    .child(link_btn(
                        t!("settings.about.license.licenseLink").to_string(),
                        license,
                        cx,
                    ))
                    .child(link_btn(
                        t!("settings.about.license.thirdParty").to_string(),
                        third_party,
                        cx,
                    ))
                    .child(link_btn(
                        t!("settings.about.license.security").to_string(),
                        security,
                        cx,
                    )),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(relative(1.5))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("settings.about.license.icons").to_string()),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(relative(1.5))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("settings.about.license.disclaimer").to_string()),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .pb(px(8.))
            .child(hero)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(section_title(
                        t!("settings.about.specialThanks").to_string(),
                    ))
                    .child(section_note(
                        t!("settings.about.specialThanksNote").to_string(),
                    ))
                    .child(pcl2)
                    .child(hmcl),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(section_title(t!("settings.about.dataMirrors").to_string()))
                    .child(grid(data_cards)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(section_title(t!("settings.about.networking").to_string()))
                    .child(grid(network_cards)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(section_title(t!("settings.about.loaders").to_string()))
                    .child(grid(loader_cards)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(section_title(t!("settings.about.runtime").to_string()))
                    .child(grid(runtime_cards)),
            )
            .child(license_card)
            .into_any_element()
    }
}
