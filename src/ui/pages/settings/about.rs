//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::components::controls;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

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

        let quick_btn = |id: &'static str,
                         label: String,
                         icon: Option<IconName>,
                         cx: &Context<Shell>|
         -> Stateful<Div> {
            let mut button = ui_button(
                self,
                SharedString::from(format!("ab-quick-{id}")),
                ButtonTone::Secondary,
                false,
                cx,
            )
            .gap(px(spacing::N5))
            .h(px(size::ROW_H))
            .px(px(spacing::N10));
            if let Some(icon) = icon {
                button = button.child(Icon::new(icon).size(px(size::ICON_SM)));
            }
            button.child(label)
        };
        let copy_info = format!("Elytra Launcher {version}");
        let update_status: AnyElement = match self.update_state {
            crate::app::settings::update::UpdateState::Checking => div()
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_tertiary))
                .child(t!("settings.about.checkingUpdate").to_string())
                .into_any_element(),
            crate::app::settings::update::UpdateState::Available => {
                if let Some(info) = &self.update_info {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .child(
                            div()
                                .text_size(px(font::SM))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba(palette.danger))
                                .child(
                                    t!(
                                        "settings.about.newVersion",
                                        version = info.latest_version.clone()
                                    )
                                    .to_string(),
                                ),
                        )
                        .child(
                            div()
                                .id("ab-update-download")
                                .cursor_pointer()
                                .rounded(px(radius::SM))
                                .border_1()
                                .border_color(rgba(palette.danger))
                                .px(px(spacing::N8))
                                .py(px(spacing::N2))
                                .text_size(px(font::SM))
                                .text_color(rgba(palette.danger))
                                .child(t!("settings.about.downloadUpdate").to_string())
                                .on_click(cx.listener({
                                    let url = info.url.clone();
                                    move |_this, _, _, cx| {
                                        cx.open_url(&url);
                                        cx.notify();
                                    }
                                })),
                        )
                        .into_any_element()
                } else {
                    div().into_any_element()
                }
            }
            crate::app::settings::update::UpdateState::Latest => div()
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .text_size(px(font::SM))
                .text_color(rgba(palette.success))
                .child(Icon::new(IconName::Check).size(px(size::ICON_XS)))
                .child(t!("settings.about.upToDate").to_string())
                .into_any_element(),
            crate::app::settings::update::UpdateState::None => div()
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_tertiary))
                .child(t!("settings.about.noRelease").to_string())
                .into_any_element(),
            crate::app::settings::update::UpdateState::Error => div()
                .text_size(px(font::SM))
                .text_color(rgba(palette.danger))
                .child(
                    self.update_error
                        .clone()
                        .unwrap_or_else(|| t!("settings.about.checkFailed").to_string()),
                )
                .into_any_element(),
            crate::app::settings::update::UpdateState::Idle => div().into_any_element(),
        };
        let update_notify = controls::check_toggle(
            self,
            SharedString::from("about-update-notify"),
            self.settings.update_notifications,
            t!("settings.about.updateNotifications").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.settings.update_notifications = !this.settings.update_notifications;
            this.settings.save();
            cx.notify();
        }));
        let hero = div()
            .flex()
            .items_center()
            .gap(px(spacing::N16))
            .px(px(spacing::N24))
            .py(px(spacing::N20))
            .bg(rgba(palette.surface_card))
            .border_1()
            .border_color(rgba(palette.border_default))
            .rounded(px(radius::LG))
            .child(
                img(std::path::Path::new("assets/icon.png"))
                    .size(px(size::HERO_ICON))
                    .rounded(px(radius::XL)),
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
                            .gap(px(spacing::N10))
                            .child(
                                div()
                                    .text_size(px(font::XXXL))
                                    .text_color(rgba(palette.text_primary))
                                    .child("Elytra Launcher"),
                            )
                            .child(
                                div()
                                    .px(px(spacing::N8))
                                    .py(px(spacing::N2))
                                    .rounded(px(radius::FULL))
                                    .bg(rgba(palette.surface_hover))
                                    .text_size(px(font::SM))
                                    .text_color(rgba(palette.text_secondary))
                                    .child(
                                        t!("settings.about.version", version = version).to_string(),
                                    ),
                            )
                            .child(update_status),
                    )
                    .child(
                        div()
                            .mt(px(spacing::N4))
                            .mb(px(spacing::N10))
                            .text_size(px(font::BASE))
                            .text_color(rgba(palette.text_secondary))
                            .child(t!("settings.about.tagline").to_string()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .w_full()
                            .gap(px(spacing::N6))
                            .child(
                                quick_btn("repo", t!("settings.about.repo").to_string(), None, cx)
                                    .activate(cx, move |_this, _, cx| {
                                        cx.open_url(repo);
                                        cx.notify();
                                    }),
                            )
                            .child(
                                quick_btn(
                                    "issues",
                                    t!("settings.about.issues").to_string(),
                                    None,
                                    cx,
                                )
                                .activate(
                                    cx,
                                    move |_this, _, cx| {
                                        cx.open_url(issues);
                                        cx.notify();
                                    },
                                ),
                            )
                            .child(
                                quick_btn(
                                    "releases",
                                    t!("settings.about.releases").to_string(),
                                    None,
                                    cx,
                                )
                                .activate(
                                    cx,
                                    move |_this, _, cx| {
                                        cx.open_url(releases);
                                        cx.notify();
                                    },
                                ),
                            )
                            .child(
                                quick_btn(
                                    "copy",
                                    t!("settings.about.copyVersion").to_string(),
                                    Some(IconName::Copy),
                                    cx,
                                )
                                .activate(
                                    cx,
                                    move |_this, _, cx| {
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                            copy_info.clone(),
                                        ));
                                        cx.notify();
                                    },
                                ),
                            )
                            .child(
                                quick_btn(
                                    "update",
                                    if self.update_state
                                        == crate::app::settings::update::UpdateState::Checking
                                    {
                                        t!("settings.about.checkingUpdate").to_string()
                                    } else {
                                        t!("settings.about.checkUpdate").to_string()
                                    },
                                    Some(IconName::RefreshCw),
                                    cx,
                                )
                                .activate(cx, |this, _, cx| {
                                    this.check_launcher_update(cx);
                                }),
                            ),
                    )
                    .child(div().mt(px(spacing::N8)).child(update_notify))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N10))
                            .h(px(size::HINT_ROW_H))
                            .mt(px(spacing::N6))
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.text_tertiary))
                            .child(t!("settings.about.updateHint").to_string()),
                    ),
            );

        let section_title = |title: String| {
            div()
                .text_size(px(font::MD))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(palette.text_primary))
                .child(title)
        };
        let section_note = |note: String| {
            div()
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_tertiary))
                .child(note)
        };
        let link_btn = |label: String, url: &'static str, cx: &mut Context<Shell>| -> AnyElement {
            div()
                .id(SharedString::from(format!("ab-link-{url}-{label}")))
                .flex()
                .items_center()
                .gap(px(spacing::N3))
                .cursor_pointer()
                .text_size(px(font::SM))
                .text_color(rgba(palette.brand))
                .on_click(cx.listener(move |_this, _, _, cx| {
                    cx.open_url(url);
                    cx.notify();
                }))
                .child(label)
                .child(Icon::new(IconName::ExternalLink).size(px(size::ICON_XS)))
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
            let icon_size = if featured {
                size::CARD_ICON_FEATURED
            } else {
                size::CARD_ICON
            };
            let link_row: Vec<AnyElement> = links
                .into_iter()
                .map(|(label, url)| link_btn(label, url, cx))
                .collect();
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N10))
                .px(px(spacing::N18))
                .py(px(spacing::N16))
                .bg(rgba(palette.surface_card))
                .border_1()
                .border_color(if featured {
                    rgba(palette.brand)
                } else {
                    rgba(palette.border_default)
                })
                .rounded(px(radius::LG))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(spacing::N12))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(icon_size))
                                .flex_none()
                                .p(px(spacing::N4))
                                .rounded(px(radius::LG))
                                .bg(rgba(palette.surface_card))
                                .child(img(std::path::Path::new(icon)).size(px(icon_size - 8.))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .mb(px(spacing::N4))
                                        .text_size(px(font::LG))
                                        .text_color(rgba(palette.text_primary))
                                        .child(name),
                                )
                                .child(
                                    div()
                                        .text_size(px(font::BASE))
                                        .line_height(relative(font::LH_RELAXED))
                                        .text_color(rgba(palette.text_secondary))
                                        .child(desc),
                                ),
                        ),
                )
                .child(
                    div()
                        .px(px(spacing::N10))
                        .py(px(spacing::N8))
                        .rounded(px(radius::SM))
                        .bg(rgba(palette.surface_hover))
                        .text_size(px(font::BASE))
                        .line_height(relative(font::LH_RELAXED))
                        .text_color(rgba(palette.text_primary))
                        .child(recommend),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .line_height(relative(font::LH_NORMAL))
                        .text_color(rgba(palette.text_tertiary))
                        .child(note),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(spacing::N10))
                        .children(link_row),
                )
                .into_any_element()
        };

        let credit_card = |name: String,
                           icon: Option<&'static str>,
                           desc: String,
                           url: &'static str,
                           cx: &mut Context<Shell>|
         -> AnyElement {
            let card = self
                .hoverable(
                    SharedString::from(format!("ab-credit-{name}")),
                    HoverConfig::new()
                        .bg(palette.surface_card, palette.surface_hover)
                        .border(palette.border_default, palette.brand)
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_start()
                .gap(px(spacing::N10))
                .px(px(spacing::N12))
                .py(px(spacing::N10))
                .border_1()
                .border_color(rgba(palette.border_default))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .on_click(cx.listener(move |_this, _, _, cx| {
                    cx.open_url(url);
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(size::CREDIT_ICON_BOX))
                        .flex_none()
                        .p(px(spacing::N3))
                        .rounded(px(radius::MD))
                        .bg(rgba(palette.surface_card))
                        .child(match icon {
                            Some(path) => img(std::path::Path::new(path))
                                .size(px(size::ICON_BOX_MD))
                                .into_any_element(),
                            None => Icon::new(IconName::Waypoints)
                                .size(px(size::ICON_BOX))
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
                                .text_size(px(font::BASE))
                                .text_color(rgba(palette.text_primary))
                                .child(name),
                        )
                        .child(
                            div()
                                .mt(px(spacing::N2))
                                .text_size(px(font::XS))
                                .line_height(relative(font::LH_NORMAL))
                                .text_color(rgba(palette.text_tertiary))
                                .child(desc),
                        ),
                );
            card.into_any_element()
        };

        let grid = |cards: Vec<AnyElement>| {
            div()
                .grid()
                .grid_cols(3)
                .gap(px(spacing::N8))
                .children(cards)
        };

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
            .gap(px(spacing::N8))
            .px(px(spacing::N18))
            .py(px(spacing::N16))
            .bg(rgba(palette.surface_card))
            .border_1()
            .border_color(rgba(palette.border_default))
            .rounded(px(radius::LG))
            .child(section_title(
                t!("settings.about.license.title").to_string(),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_baseline()
                    .gap(px(spacing::N10))
                    .text_size(px(font::BASE))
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
                    .gap(px(spacing::N10))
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
                    .text_size(px(font::XS))
                    .line_height(relative(font::LH_NORMAL))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("settings.about.license.icons").to_string()),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .line_height(relative(font::LH_NORMAL))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("settings.about.license.disclaimer").to_string()),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N18))
            .pb(px(spacing::N8))
            .child(hero)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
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
                    .gap(px(spacing::N8))
                    .child(section_title(t!("settings.about.dataMirrors").to_string()))
                    .child(grid(data_cards)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .child(section_title(t!("settings.about.networking").to_string()))
                    .child(grid(network_cards)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .child(section_title(t!("settings.about.loaders").to_string()))
                    .child(grid(loader_cards)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .child(section_title(t!("settings.about.runtime").to_string()))
                    .child(grid(runtime_cards)),
            )
            .child(license_card)
            .into_any_element()
    }
}
