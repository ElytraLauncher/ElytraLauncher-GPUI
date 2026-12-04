use crate::app::Shell;
use crate::app::update::UpdateState;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::controls;
use crate::ui::ds::button::{ButtonSize, ButtonTone, button_sized};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::spinner::Spinner;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::theme::*;
use gpui_kit::*;
use rust_i18n::t;

pub(crate) struct AboutUpdate {
    pub version_label: AnyElement,
    pub check_update: AnyElement,
    pub update_side: AnyElement,
}

impl Shell {
    pub(crate) fn about_update(&self, cx: &mut Context<Self>) -> AboutUpdate {
        let version = env!("CARGO_PKG_VERSION");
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

        let has_update = self.update.state == UpdateState::Available && self.update.info.is_some();
        let version_text =
            Text::new(t!("settings.about.version", version = version)).size(TextSize::Sm);
        let mut version_label = Surface::muted()
            .px(px(spacing::N8))
            .py(px(spacing::N2))
            .rounded(px(radius::FULL));
        version_label = if has_update {
            version_label
                .border_color(rgba(Tone::Danger.color(cx)))
                .child(version_text.tone(TextTone::Danger))
        } else {
            version_label.child(version_text.tone(TextTone::Secondary))
        };

        let checking = self.update.state == UpdateState::Checking;
        let check_label = if checking {
            t!("settings.about.checkingUpdate")
        } else {
            t!("settings.about.checkUpdate")
        }
        .to_string();
        let check_icon: AnyElement = if checking {
            Spinner::new()
                .size(px(size::ICON_SM))
                .tone(TextTone::Secondary)
                .into_any_element()
        } else {
            Icon::new(IconName::RefreshCw)
                .size(px(size::ICON_SM))
                .into_any_element()
        };
        let check_update = button_sized(
            "ab-quick-check-update",
            ButtonTone::Secondary,
            ButtonSize::Sm,
            checking,
            cx,
        )
        .child(check_icon)
        .child(check_label)
        .activate(cx, |this, _, cx| this.check_launcher_update(cx));

        let update_status: AnyElement = match self.update.state {
            UpdateState::Available => match self.update.info.as_ref() {
                Some(info) => div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .min_w(px(0.))
                    .child(
                        Text::new(t!(
                            "settings.about.newVersion",
                            version = info.latest_version.clone()
                        ))
                        .tone(TextTone::Danger)
                        .size(TextSize::Sm)
                        .weight(FontWeight::SEMIBOLD)
                        .max_w(px(size::UPDATE_NOTICE_MAX_W))
                        .truncate(),
                    )
                    .child(
                        button_sized(
                            "ab-update-download",
                            ButtonTone::Secondary,
                            ButtonSize::Sm,
                            false,
                            cx,
                        )
                        .flat()
                        .h(px(size::BUTTON_H_SM))
                        .px(px(spacing::N8))
                        .border_1()
                        .border_color(rgba(Tone::Danger.color(cx)))
                        .text_color(rgba(Tone::Danger.color(cx)))
                        .child(t!("settings.about.downloadUpdate").to_string())
                        .activate(cx, |this, _, cx| {
                            this.open_update_download_dialog(cx);
                        }),
                    )
                    .into_any_element(),
                None => div().into_any_element(),
            },
            UpdateState::Latest => div()
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .child(
                    Icon::new(IconName::CircleCheck)
                        .size(px(size::ICON_SM))
                        .tone(TextTone::Success),
                )
                .child(
                    Text::new(t!("settings.about.upToDate"))
                        .tone(TextTone::Success)
                        .size(TextSize::Sm),
                )
                .into_any_element(),
            UpdateState::None => Text::new(t!("settings.about.noRelease"))
                .tone(TextTone::Tertiary)
                .size(TextSize::Sm)
                .into_any_element(),
            UpdateState::Error => {
                let detail = self
                    .update
                    .error
                    .clone()
                    .filter(|detail| !detail.is_empty())
                    .unwrap_or_else(|| t!("settings.about.updateHint").to_string());
                div()
                    .id("ab-update-error")
                    .max_w(px(size::UPDATE_NOTICE_MAX_W))
                    .truncate()
                    .child(
                        Text::new(t!("settings.about.checkFailed"))
                            .tone(TextTone::Danger)
                            .size(TextSize::Sm),
                    )
                    .tip(detail)
                    .into_any_element()
            }
            UpdateState::Idle | UpdateState::Checking => div().into_any_element(),
        };
        let update_side = div()
            .flex()
            .flex_col()
            .items_end()
            .gap(px(spacing::N6))
            .flex_none()
            .min_w(px(0.))
            .child(update_status)
            .child(update_notify);

        AboutUpdate {
            version_label: version_label.into_any_element(),
            check_update: check_update.into_any_element(),
            update_side: update_side.into_any_element(),
        }
    }
}
