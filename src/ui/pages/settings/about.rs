//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::settings::update::UpdateState;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::components::card;
use crate::ui::components::controls;
use crate::ui::components::link::text_link;
use crate::ui::ds::surface::{Surface, interactive_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn settings_about_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let version = env!("CARGO_PKG_VERSION");
        let repo = "https://github.com/nefelibetas/ElytraLauncher";
        let issues = "https://github.com/nefelibetas/ElytraLauncher/issues";
        let license = "https://github.com/nefelibetas/ElytraLauncher/blob/main/LICENSE";
        let third_party =
            "https://github.com/nefelibetas/ElytraLauncher/blob/main/THIRD-PARTY-NOTICES.md";
        let security = "https://github.com/nefelibetas/ElytraLauncher/blob/main/SECURITY.md";

        let copy_info = format!("Elytra Launcher {version}");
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
        // 更新源尚未接入：当前只展示版本。若后续写入 update_info，则在当前版本
        // label 内划掉旧版本并绿色标出新版本，label 作为更新入口。
        let version_label = if self.update_state == UpdateState::Available
            && let Some(info) = &self.update_info
        {
            Surface::muted()
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .px(px(spacing::N8))
                .py(px(spacing::N2))
                .rounded(px(radius::FULL))
                .child(
                    Text::new(t!("settings.about.versionPrefix"))
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm)
                        .child(
                            Text::new(version)
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Sm)
                                .line_through(),
                        )
                        .child(
                            Text::new(info.latest_version.clone())
                                .tone(TextTone::Success)
                                .size(TextSize::Sm)
                                .weight(FontWeight::SEMIBOLD),
                        ),
                )
        } else {
            Surface::muted()
                .px(px(spacing::N8))
                .py(px(spacing::N2))
                .rounded(px(radius::FULL))
                .child(
                    Text::new(t!("settings.about.version", version = version))
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm),
                )
        };
        let hero = Surface::card()
            .flex()
            .items_start()
            .gap(px(spacing::N16))
            .px(px(spacing::N24))
            .py(px(spacing::N20))
            .rounded(px(radius::LG))
            .child(
                img("assets/icon.png")
                    .size(px(size::HERO_ICON))
                    .rounded(px(radius::XL)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N10))
                            .w_full()
                            .child(
                                Text::new("Elytra Launcher")
                                    .tone(TextTone::Primary)
                                    .size(TextSize::Xxxl),
                            )
                            .child(version_label)
                            .child(div().flex_1())
                            .child(update_notify),
                    )
                    .child(
                        Text::new(t!("settings.about.tagline"))
                            .tone(TextTone::Secondary)
                            .size(TextSize::Base)
                            .mt(px(spacing::N4))
                            .mb(px(spacing::N10)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .w_full()
                            .gap(px(spacing::N6))
                            .child(
                                action_button(
                                    self,
                                    "ab-quick-repo",
                                    None,
                                    t!("settings.about.repo").to_string(),
                                    ButtonTone::Secondary,
                                    ButtonSize::Sm,
                                    false,
                                    cx,
                                )
                                .activate(
                                    cx,
                                    move |_this, _, cx| {
                                        cx.open_url(repo);
                                        cx.notify();
                                    },
                                ),
                            )
                            .child(
                                action_button(
                                    self,
                                    "ab-quick-issues",
                                    None,
                                    t!("settings.about.issues").to_string(),
                                    ButtonTone::Secondary,
                                    ButtonSize::Sm,
                                    false,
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
                                action_button(
                                    self,
                                    "ab-quick-copy",
                                    Some(IconName::Copy),
                                    t!("settings.about.copyVersion").to_string(),
                                    ButtonTone::Secondary,
                                    ButtonSize::Sm,
                                    false,
                                    cx,
                                )
                                .activate(
                                    cx,
                                    move |this, _, cx| {
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                            copy_info.clone(),
                                        ));
                                        this.show_toast(
                                            t!("settings.about.copied").to_string(),
                                            cx,
                                        );
                                        cx.notify();
                                    },
                                ),
                            ),
                    ),
            );

        let section_title = |title: String, desc: Option<String>| {
            card::section_heading(self, title, desc, card::SectionLevel::Section, None)
        };
        let link_btn = |label: String, url: &'static str, cx: &mut Context<Shell>| -> AnyElement {
            text_link(
                self,
                SharedString::from(format!("ab-link-{url}-{label}")),
                label,
                url,
                true,
                cx,
            )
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
            let card = if featured {
                Surface::featured_card()
            } else {
                Surface::card()
            };
            card.flex()
                .flex_col()
                .gap(px(spacing::N10))
                .px(px(spacing::N18))
                .py(px(spacing::N16))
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
                                .child(img(icon).size(px(icon_size - 8.))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    Text::new(name)
                                        .tone(TextTone::Primary)
                                        .size(TextSize::Lg)
                                        .mb(px(spacing::N4)),
                                )
                                .child(
                                    Text::new(desc)
                                        .tone(TextTone::Secondary)
                                        .size(TextSize::Base)
                                        .line_height(font::LH_RELAXED),
                                ),
                        ),
                )
                .child(
                    Surface::muted()
                        .px(px(spacing::N10))
                        .py(px(spacing::N8))
                        .rounded(px(radius::SM))
                        .child(
                            Text::new(recommend)
                                .tone(TextTone::Primary)
                                .size(TextSize::Base)
                                .line_height(font::LH_RELAXED),
                        ),
                )
                .child(
                    Text::new(note)
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs)
                        .line_height(font::LH_NORMAL),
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
            let card = interactive_card(format!("ab-credit-{name}"), cx)
                .flex()
                .items_start()
                .gap(px(spacing::N10))
                .px(px(spacing::N12))
                .py(px(spacing::N10))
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
                        .child(match icon {
                            Some(path) => img(path).size(px(size::ICON_BOX_MD)).into_any_element(),
                            None => Icon::new(IconName::Waypoints)
                                .size(px(size::ICON_BOX))
                                .into_any_element(),
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w(px(0.))
                        .child(Text::new(name).tone(TextTone::Primary).size(TextSize::Base))
                        .child(
                            Text::new(desc)
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Xs)
                                .line_height(font::LH_NORMAL)
                                .mt(px(spacing::N2)),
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

        let license_card = Surface::card()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .px(px(spacing::N18))
            .py(px(spacing::N16))
            .rounded(px(radius::LG))
            .child(section_title(
                t!("settings.about.license.title").to_string(),
                None,
            ))
            .child(
                Text::new(t!("settings.about.license.copyright"))
                    .tone(TextTone::Secondary)
                    .size(TextSize::Base)
                    .flex()
                    .flex_wrap()
                    .items_baseline()
                    .gap(px(spacing::N10))
                    .child(
                        Text::new(t!("settings.about.license.gpl"))
                            .tone(TextTone::Primary)
                            .weight(FontWeight::SEMIBOLD),
                    ),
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
                Text::new(t!("settings.about.license.icons"))
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs)
                    .line_height(font::LH_NORMAL),
            )
            .child(
                Text::new(t!("settings.about.license.disclaimer"))
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs)
                    .line_height(font::LH_NORMAL),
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
                        Some(t!("settings.about.specialThanksNote").to_string()),
                    ))
                    .child(pcl2)
                    .child(hmcl),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .child(section_title(
                        t!("settings.about.dataMirrors").to_string(),
                        None,
                    ))
                    .child(grid(data_cards)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .child(section_title(
                        t!("settings.about.networking").to_string(),
                        None,
                    ))
                    .child(grid(network_cards)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .child(section_title(
                        t!("settings.about.loaders").to_string(),
                        None,
                    ))
                    .child(grid(loader_cards)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .child(section_title(
                        t!("settings.about.runtime").to_string(),
                        None,
                    ))
                    .child(grid(runtime_cards)),
            )
            .child(license_card)
            .into_any_element()
    }
}
