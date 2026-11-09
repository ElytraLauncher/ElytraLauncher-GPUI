use gpui_kit::component::button::Button;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::theme::*;
use crate::ui::motion::HoverConfig;

impl Shell {
    pub(crate) fn theme_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.theme_kind;
        div()
            .flex()
            .items_center()
            .justify_between()
            .p(px(spacing::MD))
            .rounded(px(radius::MD))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .child(
                div()
                    .text_size(px(font::BASE))
                    .text_color(rgba(self.palette.text_primary))
                    .child(t!("settings.theme").to_string()),
            )
            .child(
                div()
                    .flex()
                    .gap(px(spacing::XS))
                    .children(ThemeKind::all().map(|kind| {
                        let active = current == kind;
                        self.hoverable(
                            SharedString::from(format!("theme-{}", kind.key())),
                            HoverConfig::new()
                                .bg(
                                    if active {
                                        self.palette.brand_bg
                                    } else {
                                        0x00000000
                                    },
                                    self.palette.surface_hover,
                                )
                                .radius(radius::SM)
                                .duration(motion::FAST),
                            cx,
                        )
                        .px(px(spacing::SM))
                        .py(px(spacing::XS))
                        .rounded(px(radius::SM))
                        .cursor_pointer()
                        .text_size(px(font::SM))
                        .text_color(if active {
                            rgba(self.palette.brand)
                        } else {
                            rgba(self.palette.text_tertiary)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.apply_theme(kind, cx);
                        }))
                        .child(match kind {
                            ThemeKind::Grass => "Grass",
                            ThemeKind::End => "End",
                            ThemeKind::Nether => "Nether",
                            ThemeKind::Ice => "Ice",
                        })
                    })),
            )
    }

    pub(crate) fn language_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.settings.locale().to_string();
        div()
            .flex()
            .items_center()
            .justify_between()
            .p(px(14.))
            .rounded(px(8.))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgba(self.palette.text_primary))
                    .child(t!("settings.language").to_string()),
            )
            .child(
                div()
                    .flex()
                    .gap(px(6.))
                    .child(
                        Button::new("lang-zh")
                            .label(t!("settings.languageZh").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                rust_i18n::set_locale("zh-CN");
                                this.settings.set_locale("zh-CN");
                                this.settings.save();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("lang-en")
                            .label(t!("settings.languageEn").to_string())
                            .on_click(cx.listener(|this, _, _, cx| {
                                rust_i18n::set_locale("en-US");
                                this.settings.set_locale("en-US");
                                this.settings.save();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(current),
                    ),
            )
    }
}
