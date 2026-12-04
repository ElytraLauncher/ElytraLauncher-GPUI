//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use std::rc::Rc;

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::settings::appearance::{ThemeField, hex_color};
use crate::platform::tray;
use crate::ui::components::color_picker::{ColorApply, ColorClose, color_picker_popup};
use crate::ui::components::controls;
use crate::ui::components::dialog;
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, button_sized, icon_action};
use crate::ui::ds::segmented::{Segmented, SegmentedItem};
use crate::ui::ds::surface::{Surface, color_swatch, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::theme_preview::{ThemeTileSpec, theme_editor_preview, theme_tile};
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::theme::*;

use super::theme_copy;

const LANGUAGE_MAX_W: f32 = 420.0;

impl Shell {
    pub(crate) fn settings_appearance_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let themes: Vec<AnyElement> = ThemeKind::all()
            .into_iter()
            .map(|kind| {
                let active = self.theme.custom_id.is_none() && self.theme.kind == kind;
                let (label, desc) = theme_copy(kind);
                let colors = kind.palette(self.effective_theme_mode());
                theme_tile(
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
                let active = self.theme.custom_id.as_deref() == Some(theme.id.as_str());
                let colors = theme.palette(self.effective_theme_mode());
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
                    this.theme.delete_target = Some(delete_id.clone());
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
                    ThemeTileSpec {
                        id: SharedString::from(format!("theme-card-{}", theme.id)),
                        label: theme.name,
                        desc,
                        colors: (colors.brand, colors.text_primary),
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
        let add_custom = selectable_card("theme-add", false, cx)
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
            .border_dashed()
            .cursor_pointer()
            .child(
                Surface::outline()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(size::HERO_ICON))
                    .flex_none()
                    .rounded(px(radius::XL))
                    .border_dashed()
                    .child(Icon::new(IconName::Plus).size(px(size::ICON_BOX_MD))),
            )
            .child(
                Text::new(t!("settings.appearance.addCustom"))
                    .tone(TextTone::Secondary)
                    .size(TextSize::Base)
                    .weight(FontWeight::SEMIBOLD),
            )
            .child(
                Text::new(t!("settings.appearance.addCustomDesc"))
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs)
                    .line_height(font::LH_TIGHT)
                    .text_align(gpui_kit::TextAlign::Center),
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.open_theme_editor(None, window, cx);
            }))
            .into_any_element();
        let mode_items = vec![
            SegmentedItem {
                label: t!("settings.appearance.modeLight").to_string(),
                active: self.theme.mode == ThemeMode::Light,
            },
            SegmentedItem {
                label: t!("settings.appearance.modeDark").to_string(),
                active: self.theme.mode == ThemeMode::Dark,
            },
            SegmentedItem {
                label: t!("settings.appearance.modeSystem").to_string(),
                active: self.theme.mode == ThemeMode::System,
            },
        ];
        let shell = cx.entity();
        let mode_group =
            Segmented::new("theme-mode", mode_items).on_select(move |index, window, cx| {
                let mode = match index {
                    1 => ThemeMode::Dark,
                    2 => ThemeMode::System,
                    _ => ThemeMode::Light,
                };
                shell.update(cx, |this, cx| {
                    if mode == ThemeMode::System {
                        this.theme.system_dark = matches!(
                            window.appearance(),
                            gpui_kit::WindowAppearance::Dark
                                | gpui_kit::WindowAppearance::VibrantDark
                        );
                    }
                    this.apply_theme_mode(mode, cx);
                });
            });
        let mode_row = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(spacing::N10))
            .child(
                Text::new(t!("settings.appearance.modeTitle"))
                    .tone(TextTone::Secondary)
                    .size(TextSize::Base),
            )
            .child(mode_group);
        let custom_hint = self.theme.custom_id.is_some().then(|| {
            Text::new(t!("settings.appearance.modeCustomHint"))
                .tone(TextTone::Tertiary)
                .size(TextSize::Xs)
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
            div()
                .w_full()
                .max_w(px(LANGUAGE_MAX_W))
                .min_w(px(0.))
                .child(lang_select)
                .into_any_element(),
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
        let Some(editor) = self.theme.editor.as_ref() else {
            return div().into_any_element();
        };
        let draft = editor.draft.palette(editor.mode);
        let current = editor.field.get(draft);
        let current_hex = hex_color(current);
        let mode_items = vec![
            SegmentedItem {
                label: t!("settings.appearance.editor.light").to_string(),
                active: editor.mode == ThemeMode::Light,
            },
            SegmentedItem {
                label: t!("settings.appearance.editor.dark").to_string(),
                active: editor.mode == ThemeMode::Dark,
            },
        ];
        let shell = cx.entity();
        let mode_group =
            Segmented::new("theme-editor-mode", mode_items).on_select(move |index, _, cx| {
                let mode = if index == 1 {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                };
                shell.update(cx, |this, cx| this.theme_editor_set_mode(mode, cx));
            });
        let fields: Vec<AnyElement> = ThemeField::ALL
            .into_iter()
            .map(|field| {
                let color = field.get(draft);
                let active = editor.field == field;
                selectable_card(format!("theme-field-{}", field.label_key()), active, cx)
                    .h(px(size::INPUT_H))
                    .flex()
                    .relative()
                    .items_center()
                    .gap(px(spacing::N6))
                    .px(px(spacing::N8))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .child(color_swatch(color, size::ICON_SM, cx))
                    .child(
                        Text::new(t!(field.label_key()))
                            .tone(if active {
                                TextTone::Brand
                            } else {
                                TextTone::Secondary
                            })
                            .size(TextSize::Xs)
                            .flex_1()
                            .min_w(px(0.)),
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
            Text::new(t!("settings.appearance.editor.pickHint"))
                .tone(TextTone::Tertiary)
                .size(TextSize::Xs)
                .line_height(font::LH_NORMAL)
                .flex_1()
                .min_h(px(0.))
                .flex()
                .items_center()
                .justify_center()
                .text_align(gpui_kit::TextAlign::Center)
                .into_any_element()
        };
        let palette_area = Surface::page()
            .flex_1()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(color_swatch(current, size::ICON_BOX_LG, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N2))
                            .child(
                                Text::new(t!(editor.field.label_key()))
                                    .tone(TextTone::Primary)
                                    .size(TextSize::Base)
                                    .weight(FontWeight::SEMIBOLD),
                            )
                            .child(
                                Text::new(current_hex)
                                    .tone(TextTone::Tertiary)
                                    .size(TextSize::Xs),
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
        let meta = Surface::card()
            .flex()
            .items_end()
            .gap(px(spacing::N10))
            .p(px(spacing::N12))
            .rounded(px(radius::MD))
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
        Surface::page()
            .border_0()
            .relative()
            .flex()
            .flex_1()
            .w_full()
            .min_h_0()
            .h_full()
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
        let Some(id) = self.theme.delete_target.as_deref() else {
            return div().into_any_element();
        };
        let name = self
            .settings
            .custom_theme(id)
            .map(|theme| theme.name.clone())
            .unwrap_or_default();
        let body = Text::new(t!("settings.appearance.deleteConfirm", name = name))
            .tone(TextTone::Secondary)
            .size(TextSize::Sm)
            .line_height(font::LH_NORMAL);
        dialog::overlay(
            "theme-delete",
            self.window.dialog_closing == Some("theme-delete"),
            dialog::DialogSpec {
                title: t!("common.action.delete").to_string().into(),
                body: body.into_any_element(),
                footer: vec![
                    dialog::cancel_button(
                        t!("common.action.cancel").to_string(),
                        &self.theme.palette,
                        cx.listener(|this, _, _, cx| {
                            this.close_dialog("theme-delete", cx);
                        }),
                    ),
                    dialog::confirm_button(
                        t!("common.action.delete").to_string(),
                        &self.theme.palette,
                        cx.listener(|this, _, _, cx| {
                            if let Some(id) = this.theme.delete_target.clone() {
                                let active = this.theme.custom_id.as_deref() == Some(id.as_str());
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
            &self.theme.palette,
            cx.listener(|this, _, _, cx| {
                this.close_dialog("theme-delete", cx);
            }),
        )
    }
}
