//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::theme::*;

use crate::ui::controls;
use crate::ui::motion::HoverConfig;

use super::theme_copy;

impl Shell {
    pub(crate) fn settings_appearance_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let themes: Vec<AnyElement> = ThemeKind::all()
            .into_iter()
            .map(|kind| {
                let active = self.theme_kind == kind;
                let (label, desc) = theme_copy(kind);
                let colors = kind.palette();
                self.hoverable(
                    SharedString::from(format!("theme-card-{}", kind.key())),
                    HoverConfig::new()
                        .bg(
                            if active {
                                self.palette.brand_bg
                            } else {
                                self.palette.surface_card
                            },
                            self.palette.surface_hover,
                        )
                        .border(
                            if active {
                                self.palette.brand
                            } else {
                                self.palette.border_default
                            },
                            self.palette.brand,
                        )
                        .radius(16.),
                    cx,
                )
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .aspect_ratio(1.0)
                .w_full()
                .px(px(12.))
                .py(px(16.))
                .rounded(px(16.))
                .border_1()
                .border_color(if active {
                    rgba(self.palette.brand)
                } else {
                    rgba(self.palette.border_default)
                })
                .bg(if active {
                    rgba(self.palette.brand_bg)
                } else {
                    rgba(self.palette.surface_card)
                })
                .cursor_pointer()
                .child(
                    div()
                        .size(px(64.))
                        .flex_none()
                        .rounded(px(18.))
                        .bg(linear_gradient(
                            135.,
                            linear_color_stop(rgba(colors.brand), 0.),
                            linear_color_stop(rgba(colors.text_primary), 1.),
                        )),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if active {
                            rgba(self.palette.brand)
                        } else {
                            rgba(self.palette.text_primary)
                        })
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(relative(1.4))
                        .text_align(gpui_kit::TextAlign::Center)
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(desc),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply_theme(kind, cx);
                    cx.notify();
                }))
                .into_any_element()
            })
            .collect();
        let add_custom = self
            .hoverable(
                "theme-add",
                HoverConfig::new()
                    .bg(self.palette.surface_card, self.palette.surface_hover)
                    .border(self.palette.border_default, self.palette.brand)
                    .radius(16.),
                cx,
            )
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .aspect_ratio(1.0)
            .w_full()
            .px(px(12.))
            .py(px(16.))
            .rounded(px(16.))
            .border_1()
            .border_dashed()
            .border_color(rgba(self.palette.border_strong))
            .cursor_pointer()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(64.))
                    .flex_none()
                    .rounded(px(18.))
                    .bg(rgba(self.palette.surface_page))
                    .border_1()
                    .border_dashed()
                    .border_color(rgba(self.palette.border_strong))
                    .child(
                        Icon::new(IconName::Plus)
                            .size(px(26.))
                            .text_color(rgba(self.palette.text_tertiary)),
                    ),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(self.palette.text_secondary))
                    .child(t!("settings.appearance.addCustom").to_string()),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(relative(1.4))
                    .text_align(gpui_kit::TextAlign::Center)
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.appearance.addCustomDesc").to_string()),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.push_sys_log("自定义主题编辑器迁移中".into());
                cx.notify();
            }))
            .into_any_element();
        let theme_card = self.settings_card(
            t!("settings.appearance.title").to_string(),
            t!("settings.appearance.subtitle").to_string(),
            div()
                .grid()
                .grid_cols(4)
                .gap(px(12.))
                .children(themes)
                .child(add_custom)
                .into_any_element(),
        );

        let locale_setting = self.settings.locale.clone();
        let effective = if locale_setting.as_deref() == Some("en-US") {
            t!("common.language.enUS").to_string()
        } else {
            t!("common.language.zhCN").to_string()
        };
        let auto_label = t!("common.language.autoCurrent", locale = effective.as_str()).to_string();
        let lang_current = match locale_setting.as_deref() {
            Some(_) => effective,
            None => auto_label.clone(),
        };
        let lang_select = controls::select_field_desc(
            self,
            "lang-select",
            lang_current,
            vec![
                (auto_label, t!("common.language.desc").to_string()),
                (t!("common.language.zhCN").to_string(), String::new()),
                (t!("common.language.enUS").to_string(), String::new()),
            ],
            std::rc::Rc::new(|index, this, cx| {
                match index {
                    1 => {
                        this.settings.set_locale("zh-CN");
                        rust_i18n::set_locale("zh-CN");
                    }
                    2 => {
                        this.settings.set_locale("en-US");
                        rust_i18n::set_locale("en-US");
                    }
                    _ => {
                        this.settings.locale = None;
                        rust_i18n::set_locale("zh-CN");
                    }
                }
                this.settings.save();
                cx.notify();
            }),
            cx,
        );
        let lang_card = self.settings_card(
            t!("common.language.title").to_string(),
            t!("common.language.desc").to_string(),
            div().w(px(320.)).child(lang_select).into_any_element(),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .overflow_hidden()
            .child(theme_card)
            .child(lang_card)
            .into_any_element()
    }
}
