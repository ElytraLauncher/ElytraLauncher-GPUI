//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::settings::appearance::{ThemeField, hex_color};
use crate::platform::tray;
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, button_sized, icon_action,
};
use crate::ui::components::color_picker::{ColorApply, ColorClose, color_picker_popup};
use crate::ui::components::controls;
use crate::ui::components::dialog;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

use super::theme_copy;

impl Shell {
    pub(crate) fn settings_appearance_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let themes: Vec<AnyElement> = ThemeKind::all()
            .into_iter()
            .map(|kind| {
                let active = self.custom_theme_id.is_none() && self.theme_kind == kind;
                let (label, desc) = theme_copy(kind);
                let colors = kind.palette(self.effective_theme_mode());
                theme_tile(
                    self,
                    ThemeTileSpec {
                        id: SharedString::from(format!("theme-card-{}", kind.key())),
                        label,
                        desc,
                        colors: (colors.brand, colors.text_primary),
                        active,
                        ops: None,
                    },
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply_theme(kind, cx);
                    cx.notify();
                }))
                .into_any_element()
            })
            .collect();
        let customs: Vec<AnyElement> = self
            .settings
            .custom_themes
            .clone()
            .into_iter()
            .map(|theme| {
                let active = self.custom_theme_id.as_deref() == Some(theme.id.as_str());
                let palette = theme.palette(self.effective_theme_mode());
                let id = theme.id.clone();
                let edit_id = theme.id.clone();
                let delete_id = theme.id.clone();
                let desc = if theme.desc.is_empty() {
                    t!("settings.appearance.customDesc").to_string()
                } else {
                    theme.desc.clone()
                };
                let edit = icon_action(
                    self,
                    format!("theme-edit-{edit_id}"),
                    IconName::Pencil,
                    IconActionTone::Brand,
                    20.,
                    cx,
                )
                .tip(t!("common.action.edit"))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.open_theme_editor(Some(&edit_id), window, cx);
                }));
                let delete = icon_action(
                    self,
                    format!("theme-delete-{delete_id}"),
                    IconName::Trash,
                    IconActionTone::Danger,
                    20.,
                    cx,
                )
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.theme_delete_target = Some(delete_id.clone());
                    cx.notify();
                }));
                let ops = div()
                    .absolute()
                    .right(px(spacing::N8))
                    .bottom(px(spacing::N6))
                    .flex()
                    .gap(px(spacing::N2))
                    .child(edit)
                    .child(delete)
                    .into_any_element();
                theme_tile(
                    self,
                    ThemeTileSpec {
                        id: SharedString::from(format!("theme-card-{}", theme.id)),
                        label: theme.name,
                        desc,
                        colors: (palette.brand, palette.text_primary),
                        active,
                        ops: Some(ops),
                    },
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply_custom_theme(&id, cx);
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
                    .radius(radius::XL),
                cx,
            )
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(spacing::N10))
            .aspect_ratio(1.0)
            .w_full()
            .px(px(spacing::N12))
            .py(px(spacing::N16))
            .rounded(px(radius::XL))
            .border_1()
            .border_dashed()
            .border_color(rgba(self.palette.border_strong))
            .cursor_pointer()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(size::HERO_ICON))
                    .flex_none()
                    .rounded(px(radius::XL))
                    .bg(rgba(self.palette.surface_page))
                    .border_1()
                    .border_dashed()
                    .border_color(rgba(self.palette.border_strong))
                    .child(
                        Icon::new(IconName::Plus)
                            .size(px(size::ICON_BOX_MD))
                            .text_color(rgba(self.palette.text_tertiary)),
                    ),
            )
            .child(
                div()
                    .text_size(px(font::BASE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(self.palette.text_secondary))
                    .child(t!("settings.appearance.addCustom").to_string()),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .line_height(relative(font::LH_TIGHT))
                    .text_align(gpui_kit::TextAlign::Center)
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.appearance.addCustomDesc").to_string()),
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.open_theme_editor(None, window, cx);
            }))
            .into_any_element();
        let mode_button = |mode: ThemeMode, label: String, cx: &Context<Shell>| -> Stateful<Div> {
            let active = self.theme_mode == mode;
            self.hoverable(
                SharedString::from(format!("theme-mode-{}", mode.key())),
                HoverConfig::new()
                    .bg(
                        if active {
                            self.palette.brand_bg
                        } else {
                            color::TRANSPARENT
                        },
                        self.palette.surface_hover,
                    )
                    .fg(
                        if active {
                            self.palette.brand
                        } else {
                            self.palette.text_secondary
                        },
                        self.palette.brand,
                    )
                    .radius(radius::XS),
                cx,
            )
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .px(px(spacing::N12))
            .py(px(spacing::N5))
            .rounded(px(radius::XS))
            .cursor_pointer()
            .text_size(px(font::SM))
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                if mode == ThemeMode::System {
                    this.system_dark = matches!(
                        window.appearance(),
                        gpui_kit::WindowAppearance::Dark | gpui_kit::WindowAppearance::VibrantDark
                    );
                }
                this.apply_theme_mode(mode, cx);
            }))
            .child(label)
        };
        let mode_group = div()
            .flex()
            .gap(px(spacing::N2))
            .p(px(spacing::N2))
            .rounded(px(radius::SM))
            .bg(rgba(self.palette.surface_page))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .child(mode_button(
                ThemeMode::Light,
                t!("settings.appearance.modeLight").to_string(),
                cx,
            ))
            .child(mode_button(
                ThemeMode::Dark,
                t!("settings.appearance.modeDark").to_string(),
                cx,
            ))
            .child(mode_button(
                ThemeMode::System,
                t!("settings.appearance.modeSystem").to_string(),
                cx,
            ));
        let mode_row = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(spacing::N10))
            .child(
                div()
                    .text_size(px(font::BASE))
                    .text_color(rgba(self.palette.text_secondary))
                    .child(t!("settings.appearance.modeTitle").to_string()),
            )
            .child(mode_group);
        let custom_hint = self.custom_theme_id.is_some().then(|| {
            div()
                .text_size(px(font::XS))
                .text_color(rgba(self.palette.text_tertiary))
                .child(t!("settings.appearance.modeCustomHint").to_string())
        });
        let theme_grid = div()
            .grid()
            .grid_cols(4)
            .gap(px(spacing::N12))
            .children(themes)
            .children(customs)
            .child(add_custom);
        let theme_card = self.settings_card(
            t!("settings.appearance.title").to_string(),
            t!("settings.appearance.subtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N14))
                .child(mode_row)
                .children(custom_hint)
                .child(theme_grid)
                .into_any_element(),
        );

        let locale_setting = self.settings.locale.clone();
        let effective = if locale_setting.as_deref() == Some("en-US") {
            t!("common.language.enUS").to_string()
        } else {
            t!("common.language.zhCN").to_string()
        };
        let auto_label =
            t!("common.language.autoCurrent", current = effective.as_str()).to_string();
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
                tray::refresh_labels();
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
            .gap(px(spacing::N16))
            .overflow_hidden()
            .child(theme_card)
            .child(lang_card)
            .into_any_element()
    }

    pub(crate) fn custom_theme_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(editor) = self.theme_editor.as_ref() else {
            return div().into_any_element();
        };
        let draft = editor.draft.palette(editor.mode);
        let current = editor.field.get(draft);
        let current_hex = hex_color(current);
        let mode_button = |mode: ThemeMode, label: String, cx: &Context<Shell>| -> Stateful<Div> {
            let active = editor.mode == mode;
            self.hoverable(
                SharedString::from(format!("theme-editor-mode-{}", mode.key())),
                HoverConfig::new()
                    .bg(
                        if active {
                            self.palette.brand_bg
                        } else {
                            color::TRANSPARENT
                        },
                        self.palette.surface_hover,
                    )
                    .fg(
                        if active {
                            self.palette.brand
                        } else {
                            self.palette.text_secondary
                        },
                        self.palette.brand,
                    )
                    .radius(radius::XS),
                cx,
            )
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .py(px(spacing::N5))
            .rounded(px(radius::XS))
            .cursor_pointer()
            .text_size(px(font::SM))
            .font_weight(FontWeight::SEMIBOLD)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.theme_editor_set_mode(mode, cx);
            }))
            .child(label)
        };
        let mode_group = div()
            .flex()
            .gap(px(spacing::N2))
            .p(px(spacing::N2))
            .rounded(px(radius::SM))
            .bg(rgba(self.palette.surface_page))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .child(mode_button(
                ThemeMode::Light,
                t!("settings.appearance.editor.light").to_string(),
                cx,
            ))
            .child(mode_button(
                ThemeMode::Dark,
                t!("settings.appearance.editor.dark").to_string(),
                cx,
            ));
        let fields: Vec<AnyElement> = ThemeField::ALL
            .into_iter()
            .map(|field| {
                let color = field.get(draft);
                let active = editor.field == field;
                self.hoverable(
                    SharedString::from(format!("theme-field-{}", field.label_key())),
                    HoverConfig::new()
                        .bg(
                            if active {
                                self.palette.brand_bg
                            } else {
                                self.palette.surface_page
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
                        .radius(radius::SM),
                    cx,
                )
                .h(px(size::INPUT_H))
                .flex()
                .relative()
                .items_center()
                .gap(px(spacing::N6))
                .px(px(spacing::N8))
                .rounded(px(radius::SM))
                .border_1()
                .border_color(rgba(if active {
                    self.palette.brand
                } else {
                    self.palette.border_default
                }))
                .cursor_pointer()
                .child(
                    div()
                        .size(px(size::ICON_SM))
                        .flex_none()
                        .rounded(px(radius::XXS))
                        .bg(rgba(color))
                        .border_1()
                        .border_color(rgba(self.palette.border_strong)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(font::XS))
                        .text_color(rgba(if active {
                            self.palette.brand
                        } else {
                            self.palette.text_secondary
                        }))
                        .child(t!(field.label_key()).to_string()),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.theme_editor_select_field(field, cx);
                }))
                .into_any_element()
            })
            .collect();
        let field_grid = div()
            .grid()
            .grid_cols(2)
            .gap(px(spacing::N6))
            .children(fields);
        let reset = icon_action(
            self,
            "theme-field-reset",
            IconName::RotateCcw,
            IconActionTone::Neutral,
            22.,
            cx,
        )
        .tip(t!("settings.appearance.editor.reset"))
        .on_click(cx.listener(|this, _, _, cx| {
            this.theme_editor_reset_field(cx);
        }));
        let palette_body = if editor.picker_open {
            let on_apply: ColorApply = Rc::new(|this, _, cx, color| {
                this.theme_editor_apply_picker(color, cx);
            });
            let on_close: ColorClose = Rc::new(|this, cx| this.theme_editor_close_picker(cx));
            div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .overflow_y_scrollbar()
                .child(
                    div()
                        .w_full()
                        .flex()
                        .justify_center()
                        .child(color_picker_popup(
                            self,
                            &editor.picker,
                            on_apply,
                            on_close,
                            cx,
                        )),
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .items_center()
                .justify_center()
                .text_align(gpui_kit::TextAlign::Center)
                .text_size(px(font::XS))
                .line_height(relative(font::LH_NORMAL))
                .text_color(rgba(self.palette.text_tertiary))
                .child(t!("settings.appearance.editor.pickHint").to_string())
                .into_any_element()
        };
        let palette_area = div()
            .flex_1()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .bg(rgba(self.palette.surface_page))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .size(px(size::ICON_BOX_LG))
                            .flex_none()
                            .rounded(px(radius::XXS))
                            .bg(rgba(current))
                            .border_1()
                            .border_color(rgba(self.palette.border_strong)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N2))
                            .child(
                                div()
                                    .text_size(px(font::BASE))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(self.palette.text_primary))
                                    .child(t!(editor.field.label_key()).to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(font::XS))
                                    .text_color(rgba(self.palette.text_tertiary))
                                    .child(current_hex),
                            ),
                    )
                    .child(reset),
            )
            .child(palette_body);
        let name_input = div()
            .w_full()
            .h(px(size::INPUT_H))
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(controls::text_field(self, &editor.name)),
            );
        let desc_input = div()
            .w_full()
            .h(px(size::INPUT_H))
            .flex()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(controls::text_field(self, &editor.desc)),
            );
        let meta = div()
            .flex()
            .items_end()
            .gap(px(spacing::N10))
            .p(px(spacing::N12))
            .rounded(px(radius::MD))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N6))
                    .child(name_input)
                    .child(desc_input),
            )
            .child(
                button_sized(
                    self,
                    "theme-editor-save",
                    ButtonTone::Primary,
                    ButtonSize::Md,
                    false,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.save_theme_editor(cx);
                }))
                .child(t!("common.action.save").to_string()),
            );
        let mut right = div()
            .flex_none()
            .w(relative(0.32))
            .min_w(px(size::THEME_EDITOR_RAIL_MIN_W))
            .max_w(px(size::THEME_EDITOR_RAIL_MAX_W))
            .h_full()
            .flex()
            .flex_col()
            .gap(px(spacing::N10))
            .child(mode_group);
        if !editor.picker_open {
            right = right.child(field_grid);
        }
        let right = right.child(palette_area).child(meta);
        let preview = theme_editor_preview(draft);
        div()
            .relative()
            .flex()
            .flex_1()
            .w_full()
            .min_h_0()
            .h_full()
            .bg(rgba(self.palette.surface_page))
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .h_full()
                    .gap(px(spacing::N20))
                    .p(px(spacing::N20))
                    .child(preview)
                    .child(right),
            )
            .into_any_element()
    }

    pub(crate) fn theme_delete_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(id) = self.theme_delete_target.as_deref() else {
            return div().into_any_element();
        };
        let name = self
            .settings
            .custom_theme(id)
            .map(|theme| theme.name.clone())
            .unwrap_or_default();
        let body = div()
            .text_size(px(font::SM))
            .line_height(relative(font::LH_NORMAL))
            .text_color(rgba(self.palette.text_secondary))
            .child(t!("settings.appearance.deleteConfirm", name = name).to_string());
        dialog::overlay(
            "theme-delete",
            self.dialog_closing == Some("theme-delete"),
            dialog::DialogSpec {
                title: t!("common.action.delete").to_string().into(),
                body: body.into_any_element(),
                footer: vec![
                    dialog::cancel_button(
                        t!("common.action.cancel").to_string(),
                        &self.palette,
                        cx.listener(|this, _, _, cx| {
                            this.close_dialog("theme-delete", cx);
                        }),
                    ),
                    dialog::confirm_button(
                        t!("common.action.delete").to_string(),
                        &self.palette,
                        cx.listener(|this, _, _, cx| {
                            if let Some(id) = this.theme_delete_target.clone() {
                                let active = this.custom_theme_id.as_deref() == Some(id.as_str());
                                this.settings.remove_custom_theme(&id);
                                this.settings.save();
                                if active {
                                    this.apply_theme(ThemeKind::Grass, cx);
                                }
                            }
                            this.close_dialog("theme-delete", cx);
                        }),
                    ),
                ],
            },
            window,
            &self.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("theme-delete", cx);
            }),
        )
    }
}

struct ThemeTileSpec {
    id: SharedString,
    label: String,
    desc: String,
    colors: (u32, u32),
    active: bool,
    ops: Option<AnyElement>,
}

fn theme_tile(shell: &Shell, spec: ThemeTileSpec, cx: &mut Context<Shell>) -> Stateful<Div> {
    let ThemeTileSpec {
        id,
        label,
        desc,
        colors,
        active,
        ops,
    } = spec;
    let tile = shell
        .hoverable(
            id,
            HoverConfig::new()
                .bg(
                    if active {
                        shell.palette.brand_bg
                    } else {
                        shell.palette.surface_card
                    },
                    shell.palette.surface_hover,
                )
                .border(
                    if active {
                        shell.palette.brand
                    } else {
                        shell.palette.border_default
                    },
                    shell.palette.brand,
                )
                .radius(radius::XL),
            cx,
        )
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(spacing::N10))
        .aspect_ratio(1.0)
        .w_full()
        .px(px(spacing::N12))
        .py(px(spacing::N14))
        .rounded(px(radius::XL))
        .border_1()
        .border_color(rgba(if active {
            shell.palette.brand
        } else {
            shell.palette.border_default
        }))
        .bg(rgba(if active {
            shell.palette.brand_bg
        } else {
            shell.palette.surface_card
        }))
        .cursor_pointer()
        .child(
            div()
                .size(px(size::HERO_ICON))
                .flex_none()
                .rounded(px(radius::XL))
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(rgba(colors.0), 0.),
                    linear_color_stop(rgba(colors.1), 1.),
                )),
        )
        .child(
            div()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis()
                .text_size(px(font::BASE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(if active {
                    shell.palette.brand
                } else {
                    shell.palette.text_primary
                }))
                .child(label),
        )
        .child(
            div()
                .text_size(px(font::XS))
                .line_height(relative(font::LH_TIGHT))
                .text_align(gpui_kit::TextAlign::Center)
                .text_color(rgba(shell.palette.text_tertiary))
                .child(desc),
        );
    match ops {
        Some(ops) => tile.child(ops),
        None => tile,
    }
}

fn theme_editor_preview(palette: Palette) -> AnyElement {
    let bar = |width: f32, height: f32, color: u32| {
        div()
            .w(relative(width))
            .h(px(height))
            .rounded(px(radius::XXS))
            .bg(rgba(color))
    };
    let nav_item = |icon: IconName, label: String, active: bool| {
        let fg = if active {
            palette.titlebar_fg
        } else {
            palette.titlebar_fg_dim
        };
        div()
            .h(px(spacing::N28))
            .px(px(spacing::N8))
            .flex()
            .items_center()
            .gap(px(spacing::N4))
            .rounded(px(radius::SM))
            .bg(rgba(if active {
                palette.titlebar_active
            } else {
                color::TRANSPARENT
            }))
            .child(Icon::new(icon).size(px(size::ICON_XS)).text_color(rgba(fg)))
            .child(
                div()
                    .text_size(px(font::XXS))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(fg))
                    .child(label),
            )
    };
    let window_button = |icon: IconName, close: bool| {
        div()
            .size(px(spacing::N24))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::SM))
            .bg(rgba(if close {
                palette.danger_bg
            } else {
                color::TRANSPARENT
            }))
            .child(
                Icon::new(icon)
                    .size(px(size::ICON_XS))
                    .text_color(rgba(palette.titlebar_fg_dim)),
            )
    };
    let auth_tab = |active: bool| {
        div()
            .flex_1()
            .h(px(spacing::N24))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(spacing::N4))
            .rounded(px(radius::XS))
            .bg(rgba(if active {
                palette.brand_bg
            } else {
                color::TRANSPARENT
            }))
            .border_1()
            .border_color(rgba(if active {
                palette.brand
            } else {
                color::TRANSPARENT
            }))
            .child(
                div()
                    .size(px(spacing::N8))
                    .rounded(px(radius::XXS))
                    .bg(rgba(if active {
                        palette.brand
                    } else {
                        palette.text_tertiary
                    })),
            )
            .child(bar(
                0.5,
                3.,
                if active {
                    palette.brand
                } else {
                    palette.text_tertiary
                },
            ))
    };
    let shortcut = |icon: IconName| {
        div()
            .flex_1()
            .h(px(spacing::N32))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(spacing::N6))
            .rounded(px(radius::SM))
            .bg(rgba(palette.surface_page))
            .border_1()
            .border_color(rgba(palette.border_default))
            .child(
                Icon::new(icon)
                    .size(px(size::ICON_XS))
                    .text_color(rgba(palette.text_secondary)),
            )
            .child(bar(0.45, 4., palette.text_secondary))
    };
    let rail_item = |active: bool| {
        div()
            .size(px(spacing::N28))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::SM))
            .bg(rgba(if active {
                palette.brand_bg
            } else {
                color::TRANSPARENT
            }))
            .child(
                div()
                    .size(px(spacing::N10))
                    .rounded(px(radius::XXS))
                    .bg(rgba(if active {
                        palette.brand
                    } else {
                        palette.text_tertiary
                    })),
            )
    };
    let version_row = |active: bool| {
        div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .p(px(spacing::N8))
            .rounded(px(radius::SM))
            .bg(rgba(if active {
                palette.brand_bg
            } else {
                palette.surface_hover
            }))
            .child(
                div()
                    .size(px(spacing::N24))
                    .flex_none()
                    .rounded(px(radius::XS))
                    .bg(rgba(if active {
                        palette.brand
                    } else {
                        palette.border_strong
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .child(bar(0.62, 5., palette.text_primary))
                    .child(bar(0.38, 4., palette.text_tertiary)),
            )
            .child(
                div()
                    .w(px(spacing::N28))
                    .h(px(spacing::N10))
                    .rounded(px(radius::FULL))
                    .bg(rgba(if active {
                        palette.brand
                    } else {
                        palette.surface_card
                    }))
                    .border_1()
                    .border_color(rgba(palette.border_default)),
            )
    };
    let rows: Vec<AnyElement> = (0..7)
        .map(|index| version_row(index == 0).into_any_element())
        .collect();
    div()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .flex()
        .flex_col()
        .rounded(px(radius::LG))
        .border_1()
        .border_color(rgba(palette.border_default))
        .overflow_hidden()
        .bg(rgba(palette.surface_page))
        .child(
            div()
                .h(px(size::TITLEBAR))
                .flex_none()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .px(px(spacing::N12))
                .rounded_tl(px(radius::LG))
                .rounded_tr(px(radius::LG))
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(rgba(palette.brand_dark), 0.),
                    linear_color_stop(rgba(palette.brand), 1.),
                ))
                .child(
                    div().flex().flex_1().min_w(px(0.)).items_center().child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N6))
                            .h(px(size::LOGO_H))
                            .px(px(spacing::N10))
                            .rounded(px(radius::SM))
                            .bg(rgba(palette.logo_bg))
                            .child(
                                Icon::new(IconName::Feather)
                                    .size(px(size::LOGO_ICON))
                                    .text_color(rgba(palette.logo_fg)),
                            )
                            .child(
                                div()
                                    .text_size(px(font::XXL))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgba(palette.logo_fg))
                                    .child("Elytra"),
                            ),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(spacing::N4))
                        .child(nav_item(IconName::Play, t!("nav.launch").to_string(), true))
                        .child(nav_item(
                            IconName::Download,
                            t!("nav.download").to_string(),
                            false,
                        ))
                        .child(nav_item(
                            IconName::ListChecks,
                            t!("nav.downloadDetail").to_string(),
                            false,
                        ))
                        .child(nav_item(
                            IconName::Settings,
                            t!("nav.settings").to_string(),
                            false,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w(px(0.))
                        .items_center()
                        .justify_end()
                        .gap(px(spacing::N2))
                        .child(window_button(IconName::Minus, false))
                        .child(window_button(IconName::Square, false))
                        .child(window_button(IconName::X, true)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .child(
                    div()
                        .w(relative(size::LAUNCH_SIDEBAR_RATIO))
                        .min_w(px(size::LAUNCH_SIDEBAR_MIN_W))
                        .max_w(px(size::LAUNCH_SIDEBAR_MAX_W))
                        .flex_none()
                        .h_full()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N16))
                        .p(px(spacing::N20))
                        .bg(rgba(palette.surface_card))
                        .border_r_1()
                        .border_color(rgba(palette.border_default))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(spacing::N4))
                                .child(auth_tab(true))
                                .child(auth_tab(false))
                                .child(auth_tab(false)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_h(px(0.))
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(spacing::N12))
                                .child(div().size(px(size::AVATAR)).flex_none().rounded_full().bg(
                                    linear_gradient(
                                        135.,
                                        linear_color_stop(rgba(palette.brand), 0.),
                                        linear_color_stop(rgba(palette.brand_light), 1.),
                                    ),
                                ))
                                .child(bar(0.46, 7., palette.text_primary))
                                .child(
                                    div()
                                        .w(relative(0.78))
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap(px(spacing::N6))
                                        .child(bar(0.9, 4., palette.text_secondary))
                                        .child(bar(0.56, 4., palette.text_tertiary)),
                                )
                                .child(
                                    div()
                                        .h(px(spacing::N28))
                                        .px(px(spacing::N14))
                                        .flex()
                                        .items_center()
                                        .rounded(px(radius::SM))
                                        .bg(rgba(palette.brand))
                                        .child(bar(0.5, 4., palette.text_inverse)),
                                ),
                        )
                        .child(
                            div()
                                .flex_none()
                                .p(px(spacing::N12))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(spacing::N4))
                                .rounded(px(radius::LG))
                                .bg(linear_gradient(
                                    135.,
                                    linear_color_stop(rgba(palette.brand), 0.),
                                    linear_color_stop(rgba(palette.brand_light), 1.),
                                ))
                                .child(bar(0.36, 7., palette.text_inverse))
                                .child(bar(0.56, 4., palette.text_inverse)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .gap(px(spacing::N8))
                                .child(shortcut(IconName::LayoutGrid))
                                .child(shortcut(IconName::Wrench)),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .p(px(spacing::N16))
                        .bg(rgba(palette.surface_page))
                        .child(
                            div()
                                .flex_1()
                                .min_h(px(0.))
                                .flex()
                                .flex_col()
                                .rounded(px(radius::MD))
                                .bg(rgba(palette.surface_card))
                                .border_1()
                                .border_color(rgba(palette.border_default))
                                .overflow_hidden()
                                .child(
                                    div()
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .gap(px(spacing::N10))
                                        .p(px(spacing::N12))
                                        .border_b_1()
                                        .border_color(rgba(palette.border_default))
                                        .child(
                                            div()
                                                .size(px(size::CARD_ICON))
                                                .flex_none()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded(px(radius::SM))
                                                .bg(rgba(palette.brand_bg))
                                                .child(
                                                    div()
                                                        .size(px(spacing::N20))
                                                        .rounded(px(radius::XS))
                                                        .bg(rgba(palette.brand)),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w(px(0.))
                                                .flex()
                                                .flex_col()
                                                .gap(px(spacing::N5))
                                                .child(bar(0.48, 7., palette.text_primary))
                                                .child(bar(0.72, 4., palette.text_tertiary)),
                                        )
                                        .child(div().flex().gap(px(spacing::N4)).children(
                                            (0..3).map(|_| {
                                                div()
                                                    .size(px(spacing::N24))
                                                    .rounded(px(radius::XS))
                                                    .bg(rgba(palette.surface_page))
                                                    .border_1()
                                                    .border_color(rgba(palette.border_default))
                                                    .into_any_element()
                                            }),
                                        )),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_h(px(0.))
                                        .flex()
                                        .child(
                                            div()
                                                .w(px(size::DETAIL_RAIL_W))
                                                .flex_none()
                                                .flex()
                                                .flex_col()
                                                .items_center()
                                                .gap(px(spacing::N6))
                                                .py(px(spacing::N8))
                                                .bg(rgba(palette.surface_page))
                                                .border_r_1()
                                                .border_color(rgba(palette.border_default))
                                                .child(rail_item(true))
                                                .child(rail_item(false))
                                                .child(rail_item(false))
                                                .child(rail_item(false))
                                                .child(div().flex_1())
                                                .child(rail_item(false)),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w(px(0.))
                                                .min_h(px(0.))
                                                .flex()
                                                .flex_col()
                                                .gap(px(spacing::N6))
                                                .p(px(spacing::N12))
                                                .child(
                                                    div()
                                                        .flex_none()
                                                        .flex()
                                                        .items_center()
                                                        .gap(px(spacing::N6))
                                                        .h(px(spacing::N28))
                                                        .px(px(spacing::N10))
                                                        .rounded(px(radius::SM))
                                                        .bg(rgba(palette.surface_page))
                                                        .border_1()
                                                        .border_color(rgba(palette.border_default))
                                                        .child(
                                                            div()
                                                                .size(px(spacing::N10))
                                                                .rounded(px(radius::XXS))
                                                                .bg(rgba(palette.text_tertiary)),
                                                        )
                                                        .child(bar(
                                                            0.35,
                                                            4.,
                                                            palette.text_tertiary,
                                                        )),
                                                )
                                                .children(rows)
                                                .child(div().flex_1())
                                                .child(
                                                    div()
                                                        .flex_none()
                                                        .flex()
                                                        .items_center()
                                                        .gap(px(spacing::N6))
                                                        .child(
                                                            div()
                                                                .size(px(spacing::N6))
                                                                .rounded_full()
                                                                .bg(rgba(palette.success)),
                                                        )
                                                        .child(bar(0.4, 4., palette.text_tertiary))
                                                        .child(div().flex_1())
                                                        .child(
                                                            div()
                                                                .w(px(spacing::N32))
                                                                .h(px(spacing::N12))
                                                                .rounded(px(radius::FULL))
                                                                .bg(rgba(palette.brand)),
                                                        ),
                                                ),
                                        ),
                                ),
                        ),
                ),
        )
        .into_any_element()
}
