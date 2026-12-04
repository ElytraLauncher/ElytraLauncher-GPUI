use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::card;
use crate::ui::components::link::text_link;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn about_license_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let license = "https://github.com/nefelibetas/ElytraLauncher/blob/main/LICENSE";
        let third_party =
            "https://github.com/nefelibetas/ElytraLauncher/blob/main/THIRD-PARTY-NOTICES.md";
        let security = "https://github.com/nefelibetas/ElytraLauncher/blob/main/SECURITY.md";
        let section_title = |title: String, desc: Option<String>| {
            card::section_heading(self, title, desc, card::SectionLevel::Section, None)
        };
        let link_btn = |label: String, url: &'static str, cx: &mut Context<Shell>| {
            text_link(
                self,
                SharedString::from(format!("ab-link-{url}-{label}")),
                label,
                url,
                true,
                cx,
            )
        };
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
        license_card.into_any_element()
    }
}
