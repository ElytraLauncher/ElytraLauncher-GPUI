use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::ActivateExt;
use crate::ui::ds::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::ds::icon::IconName;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

use super::update::AboutUpdate;

impl Shell {
    pub(crate) fn about_hero(
        &self,
        update: AboutUpdate,
        copy_info: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let repo = "https://github.com/ElytraLauncher/ElytraLauncher-GPUI";
        let issues = "https://github.com/ElytraLauncher/ElytraLauncher-GPUI/issues";
        let releases = "https://github.com/ElytraLauncher/ElytraLauncher-GPUI/releases";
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
                            .child(update.version_label),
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
                                    "ab-quick-releases",
                                    None,
                                    t!("settings.about.releases").to_string(),
                                    ButtonTone::Secondary,
                                    ButtonSize::Sm,
                                    false,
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
                                action_button(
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
                            )
                            .child(update.check_update),
                    ),
            )
            .child(update.update_side);
        hero.into_any_element()
    }
}
