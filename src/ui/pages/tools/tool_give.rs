//! 工具箱：物品 NBT 生成面板（对照 Tauri GiveGeneratorTool）。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::input::Textarea;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{AuxColorTarget, Shell};
use crate::mc::give::{
    AttributeInput, EnchantInput, ItemMods, attribute_name, build_give_command, build_trade_item,
    check_fragment, enchant_name, filtered_attributes, filtered_enchantments, hex_to_section_x,
    is_modern, localized, max_version,
};
use crate::mc::give_data::{GIVE_ITEMS, VERSION_OPTIONS};
use crate::mc::{firework, potion};
use crate::ui::components::color::color_swatch;
use crate::ui::components::color_picker::color_picker_popup;
use crate::ui::components::controls;
use crate::ui::components::output::{OutputBlock, copy_button, output_block};
use crate::ui::ds::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, button as ui_button, icon_action,
};
use crate::ui::ds::combobox::{Combobox, ComboboxOption};
use crate::ui::ds::divider::Divider;
use crate::ui::ds::field::{FieldRow, field_row, number_input};
use crate::ui::ds::state::empty_hint;
use crate::ui::ds::surface::{Surface, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

/// Minecraft 16 色写讲码与颜色值。
const MC_COLORS: [(&str, u32); 16] = [
    ("0", 0x000000FF),
    ("1", 0x0000AAFF),
    ("2", 0x00AA00FF),
    ("3", 0x00AAAAFF),
    ("4", 0xAA0000FF),
    ("5", 0xAA00AAFF),
    ("6", 0xFFAA00FF),
    ("7", 0xAAAAAAFF),
    ("8", 0x555555FF),
    ("9", 0x5555FFFF),
    ("a", 0x55FF55FF),
    ("b", 0x55FFFFFF),
    ("c", 0xFF5555FF),
    ("d", 0xFF55FFFF),
    ("e", 0xFFFF55FF),
    ("f", 0xFFFFFFFF),
];

impl Shell {
    fn give_mods(&self, cx: &Context<Self>) -> ItemMods {
        let version = VERSION_OPTIONS[self.tools.give_version].value;
        let max = max_version(version);
        let editor_inner = self
            .tools
            .give_item
            .and_then(|index| GIVE_ITEMS.get(index))
            .map(|item| self.give_editor_inner(item.id, version, cx))
            .unwrap_or_default();
        let raw_modern = if is_modern(version) {
            self.tools.give_raw_modern.read(cx).value().to_string()
        } else {
            String::new()
        };
        let raw_legacy = if is_modern(version) {
            String::new()
        } else {
            self.tools.give_raw_legacy.read(cx).value().to_string()
        };
        ItemMods {
            color_code: self.tools.give_color.clone(),
            custom_name: self.tools.give_name.read(cx).value().to_string(),
            lore: self
                .tools
                .give_lore
                .read(cx)
                .value()
                .lines()
                .map(|line| line.to_string())
                .collect(),
            unbreakable: self.tools.give_unbreakable && max >= 8.0,
            hide_tooltip: self.tools.give_hide_tooltip && max >= 8.0,
            enchantments: self
                .tools
                .give_enchantments
                .iter()
                .map(|(id, level)| EnchantInput {
                    id: id.clone(),
                    level: *level,
                })
                .collect(),
            attributes: self
                .tools
                .give_attributes
                .iter()
                .map(|(id, amount)| AttributeInput {
                    id: id.clone(),
                    amount: *amount,
                })
                .collect(),
            raw_modern: if is_modern(version) {
                merge_fragments(editor_inner.clone(), raw_modern)
            } else {
                String::new()
            },
            raw_legacy: if is_modern(version) {
                String::new()
            } else {
                merge_fragments(editor_inner, raw_legacy)
            },
        }
    }

    fn give_editor_inner(&self, item_id: &str, version: &str, cx: &Context<Self>) -> String {
        if item_id == "firework_rocket" || item_id == "firework_star" {
            let flight = self
                .tools
                .give_firework_flight
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(2);
            return firework::raw_inner(
                item_id,
                flight,
                &self.tools.give_firework_explosions,
                version,
            );
        }
        if matches!(
            item_id,
            "potion" | "splash_potion" | "lingering_potion" | "tipped_arrow"
        ) {
            let custom_color = if self.tools.give_potion_custom {
                let hex = self.tools.give_potion_color.read(cx).value().to_string();
                potion::parse_rgb(&hex)
            } else {
                None
            };
            return potion::raw_inner(
                &self.tools.give_potion_base,
                &self.tools.give_potion_effects,
                custom_color,
                version,
            );
        }
        String::new()
    }

    fn give_firework_editor(&self, item_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let is_rocket = item_id == "firework_rocket";
        let shape_options: Vec<(String, String)> = firework::SHAPES
            .iter()
            .map(|shape| {
                (
                    shape.id.to_string(),
                    localized(shape.name, shape.name_en).to_string(),
                )
            })
            .collect();
        let shape = controls::select_field(
            self,
            "give-fw-shape",
            firework::shape_name(&self.tools.give_firework_shape),
            shape_options,
            std::rc::Rc::new(|index, this, cx| {
                if let Some(shape) = firework::SHAPES.get(index) {
                    this.tools.give_firework_shape = shape.id.to_string();
                }
                cx.notify();
            }),
            cx,
        );
        let flight = if is_rocket {
            Some(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.firework.flight").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(number_input(self, &self.tools.give_firework_flight, 64.))
                    .child(empty_hint(self, "1–3".to_string()))
                    .into_any_element(),
            )
        } else {
            None
        };
        let mut primary_colors: Vec<AnyElement> = Vec::new();
        let mut fade_colors: Vec<AnyElement> = Vec::new();
        for (code, color) in MC_COLORS {
            let rgb = color >> 8;
            let active = self.tools.give_firework_colors.contains(&rgb);
            primary_colors.push(
                color_swatch(
                    SharedString::from(format!("give-fw-color-{code}")),
                    color,
                    active,
                    size::ICON_MD,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    toggle_color(&mut this.tools.give_firework_colors, rgb);
                    cx.notify();
                }))
                .into_any_element(),
            );
            let active = self.tools.give_firework_fades.contains(&rgb);
            fade_colors.push(
                color_swatch(
                    SharedString::from(format!("give-fw-fade-{code}")),
                    color,
                    active,
                    size::ICON_MD,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    toggle_color(&mut this.tools.give_firework_fades, rgb);
                    cx.notify();
                }))
                .into_any_element(),
            );
        }
        let trail = controls::check_toggle(
            self,
            SharedString::from("give-fw-trail"),
            self.tools.give_firework_trail,
            t!("tools.firework.trail").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.tools.give_firework_trail = !this.tools.give_firework_trail;
            cx.notify();
        }));
        let twinkle = controls::check_toggle(
            self,
            SharedString::from("give-fw-twinkle"),
            self.tools.give_firework_twinkle,
            t!("tools.firework.twinkle").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.tools.give_firework_twinkle = !this.tools.give_firework_twinkle;
            cx.notify();
        }));
        let can_add = !self.tools.give_firework_colors.is_empty();
        let add = ui_button("give-fw-add", ButtonTone::Secondary, !can_add, cx)
            .gap(px(spacing::N4))
            .on_click(cx.listener(|this, _, _, cx| {
                if this.tools.give_firework_colors.is_empty() {
                    return;
                }
                this.tools
                    .give_firework_explosions
                    .push(crate::mc::firework::FireworkExplosion {
                        shape: this.tools.give_firework_shape.clone(),
                        colors: std::mem::take(&mut this.tools.give_firework_colors),
                        fade_colors: std::mem::take(&mut this.tools.give_firework_fades),
                        trail: this.tools.give_firework_trail,
                        twinkle: this.tools.give_firework_twinkle,
                    });
                this.tools.give_firework_trail = false;
                this.tools.give_firework_twinkle = false;
                cx.notify();
            }))
            .child(Icon::new(IconName::Plus).size(px(size::ICON_SM)))
            .child(t!("tools.firework.addExplosion").to_string());
        let explosion_rows: Vec<AnyElement> = self
            .tools
            .give_firework_explosions
            .iter()
            .enumerate()
            .map(|(index, explosion)| {
                let mut summary = firework::shape_name(&explosion.shape);
                if explosion.trail {
                    summary.push_str(&format!(" · {}", t!("tools.firework.trail")));
                }
                if explosion.twinkle {
                    summary.push_str(&format!(" · {}", t!("tools.firework.twinkle")));
                }
                Surface::page()
                    .border_0()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .px(px(spacing::N8))
                    .py(px(spacing::N3))
                    .rounded(px(radius::SM))
                    .child(
                        Text::new(summary)
                            .tone(TextTone::Secondary)
                            .size(TextSize::Xs),
                    )
                    .child(div().flex_1())
                    .child(
                        icon_action(
                            self,
                            SharedString::from(format!("give-fw-del-{index}")),
                            IconName::Trash,
                            IconActionTone::Danger,
                            size::ICON_BOX,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.tools.give_firework_explosions.remove(index);
                            cx.notify();
                        })),
                    )
                    .into_any_element()
            })
            .collect();
        let mut section = Surface::page()
            .border_0()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .mb(px(spacing::N8))
            .child(
                Text::new(t!("tools.firework.title").to_string())
                    .tone(TextTone::Primary)
                    .size(TextSize::Base)
                    .weight(FontWeight::SEMIBOLD),
            )
            .children(flight)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.firework.shape").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(div().flex_1().min_w(px(120.)).max_w(px(220.)).child(shape)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.firework.primaryColors").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(spacing::N4))
                            .children(primary_colors),
                    )
                    .children(
                        (self.tools.give_firework_colors.is_empty())
                            .then(|| empty_hint(self, t!("tools.firework.atLeastOne").to_string())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.firework.fadeColors").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(spacing::N4))
                            .children(fade_colors),
                    )
                    .children(
                        (self.tools.give_firework_fades.is_empty())
                            .then(|| empty_hint(self, t!("tools.firework.optional").to_string())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N12))
                    .child(trail)
                    .child(twinkle)
                    .child(add),
            );
        if !explosion_rows.is_empty() {
            section = section.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .children(explosion_rows),
            );
        }
        section.into_any_element()
    }

    fn give_potion_editor(&self, version: &str, cx: &mut Context<Self>) -> AnyElement {
        if max_version(version) < 9.0 {
            return empty_hint(self, t!("tools.give.potionLegacyHint").to_string());
        }
        let mut base_options: Vec<(String, String)> =
            vec![(String::new(), t!("tools.potion.noBase").to_string())];
        base_options.extend(potion::bases_for(version).into_iter().map(|base| {
            (
                base.id.to_string(),
                localized(base.name, base.name_en).to_string(),
            )
        }));
        let base = controls::select_field(
            self,
            "give-potion-base",
            if self.tools.give_potion_base.is_empty() {
                t!("tools.potion.noBase").to_string()
            } else {
                potion::base_name(&self.tools.give_potion_base)
            },
            base_options,
            std::rc::Rc::new(|index, this, cx| {
                this.tools.give_potion_base = if index == 0 {
                    String::new()
                } else {
                    let version = VERSION_OPTIONS[this.tools.give_version].value;
                    potion::bases_for(version)
                        .get(index - 1)
                        .map(|base| base.id.to_string())
                        .unwrap_or_default()
                };
                cx.notify();
            }),
            cx,
        );
        let effect_options: Vec<(String, String)> = potion::effects_for(version)
            .into_iter()
            .map(|effect| (effect.id.to_string(), potion::effect_name(effect.id)))
            .collect();
        let effect = controls::select_field(
            self,
            "give-potion-effect",
            if self.tools.give_potion_effect.is_empty() {
                t!("tools.potion.chooseEffect").to_string()
            } else {
                potion::effect_name(&self.tools.give_potion_effect)
            },
            effect_options,
            std::rc::Rc::new(|index, this, cx| {
                let version = VERSION_OPTIONS[this.tools.give_version].value;
                this.tools.give_potion_effect = potion::effects_for(version)
                    .get(index)
                    .map(|effect| effect.id.to_string())
                    .unwrap_or_default();
                cx.notify();
            }),
            cx,
        );
        let add = ui_button(
            "give-potion-add",
            ButtonTone::Secondary,
            self.tools.give_potion_effect.is_empty(),
            cx,
        )
        .gap(px(spacing::N4))
        .on_click(cx.listener(|this, _, window, cx| {
            if this.tools.give_potion_effect.is_empty() {
                return;
            }
            let amplifier = this
                .tools
                .give_potion_amp
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(1)
                .min(255);
            let seconds = this
                .tools
                .give_potion_duration
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(60)
                .max(1);
            this.tools
                .give_potion_effects
                .push(crate::mc::potion::PotionEffectInput {
                    id: this.tools.give_potion_effect.clone(),
                    amplifier,
                    duration: seconds.saturating_mul(20).clamp(1, 1_000_000),
                });
            this.tools.give_potion_effect.clear();
            this.tools
                .give_potion_amp
                .update(cx, |state, cx| state.set_value("1".to_string(), window, cx));
            this.tools.give_potion_duration.update(cx, |state, cx| {
                state.set_value("60".to_string(), window, cx);
            });
            cx.notify();
        }))
        .child(Icon::new(IconName::Plus).size(px(size::ICON_SM)))
        .child(t!("common.action.add").to_string());
        let effect_rows: Vec<AnyElement> = self
            .tools
            .give_potion_effects
            .iter()
            .enumerate()
            .map(|(index, effect)| {
                Surface::page()
                    .border_0()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .px(px(spacing::N8))
                    .py(px(spacing::N3))
                    .rounded(px(radius::SM))
                    .child(
                        Text::new(format!(
                            "{} {} · {}s",
                            potion::effect_name(&effect.id),
                            effect.amplifier,
                            effect.duration / 20
                        ))
                        .tone(TextTone::Secondary)
                        .size(TextSize::Xs),
                    )
                    .child(div().flex_1())
                    .child(
                        icon_action(
                            self,
                            SharedString::from(format!("give-potion-del-{index}")),
                            IconName::Trash,
                            IconActionTone::Danger,
                            size::ICON_BOX,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.tools.give_potion_effects.remove(index);
                            cx.notify();
                        })),
                    )
                    .into_any_element()
            })
            .collect();
        let custom = controls::check_toggle(
            self,
            SharedString::from("give-potion-custom"),
            self.tools.give_potion_custom,
            t!("tools.potion.custom").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.tools.give_potion_custom = !this.tools.give_potion_custom;
            cx.notify();
        }));
        let color_input = self.tools.give_potion_custom.then(|| {
            div()
                .w(relative(0.16))
                .min_w(px(100.))
                .max_w(px(160.))
                .child(controls::text_field(self, &self.tools.give_potion_color))
                .into_any_element()
        });
        let mut section = Surface::page()
            .border_0()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .mb(px(spacing::N8))
            .child(
                Text::new(t!("tools.potion.title").to_string())
                    .tone(TextTone::Primary)
                    .size(TextSize::Base)
                    .weight(FontWeight::SEMIBOLD),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.potion.base").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(div().flex_1().min_w(px(140.)).max_w(px(240.)).child(base)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(div().flex_1().min_w(px(140.)).max_w(px(240.)).child(effect))
                    .child(
                        Text::new(t!("tools.potion.level").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Xs),
                    )
                    .child(number_input(self, &self.tools.give_potion_amp, 56.))
                    .child(
                        Text::new(t!("tools.potion.duration").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Xs),
                    )
                    .child(number_input(self, &self.tools.give_potion_duration, 64.))
                    .child(add),
            );
        if !effect_rows.is_empty() {
            section = section.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .children(effect_rows),
            );
        }
        section
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.potion.liquidColor").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(custom)
                    .children(color_input)
                    .children((!self.tools.give_potion_custom).then(|| {
                        empty_hint(self, t!("tools.potion.defaultLiquidColor").to_string())
                    })),
            )
            .into_any_element()
    }

    fn give_editor_section(
        &self,
        item_id: &str,
        version: &str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if item_id == "firework_rocket" || item_id == "firework_star" {
            Some(self.give_firework_editor(item_id, cx))
        } else if matches!(
            item_id,
            "potion" | "splash_potion" | "lingering_potion" | "tipped_arrow"
        ) {
            Some(self.give_potion_editor(version, cx))
        } else {
            None
        }
    }

    pub(crate) fn tool_give_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let version = VERSION_OPTIONS[self.tools.give_version].value;
        let max = max_version(version);
        let modern = is_modern(version);

        let version_select = controls::select_field(
            self,
            "give-version",
            VERSION_OPTIONS[self.tools.give_version].label.to_string(),
            VERSION_OPTIONS
                .iter()
                .map(|option| (option.value.to_string(), option.label.to_string()))
                .collect(),
            std::rc::Rc::new(|index, this, cx| {
                this.tools.give_version = index;
                let version = VERSION_OPTIONS[index].value;
                let max = max_version(version);
                this.tools.give_enchantments.retain(|(id, _)| {
                    filtered_enchantments(version)
                        .iter()
                        .any(|enchant| enchant.id == id)
                });
                this.tools.give_attributes.retain(|(id, _)| {
                    filtered_attributes(version)
                        .iter()
                        .any(|attribute| attribute.id == id)
                });
                if this.tools.give_color.starts_with("§x") && max < 16.0 {
                    this.tools.give_color.clear();
                }
                if max < 8.0 {
                    this.tools.give_unbreakable = false;
                    this.tools.give_hide_tooltip = false;
                }
                let bases = potion::bases_for(version);
                if !this.tools.give_potion_base.is_empty()
                    && !bases
                        .iter()
                        .any(|base| base.id == this.tools.give_potion_base)
                {
                    this.tools.give_potion_base.clear();
                }
                let potion_effects = potion::effects_for(version);
                this.tools.give_potion_effects.retain(|effect| {
                    potion_effects
                        .iter()
                        .any(|candidate| candidate.id == effect.id)
                });
                if !this.tools.give_potion_effect.is_empty()
                    && !potion_effects
                        .iter()
                        .any(|effect| effect.id == this.tools.give_potion_effect)
                {
                    this.tools.give_potion_effect.clear();
                }
                cx.notify();
            }),
            cx,
        );

        let selected_item = GIVE_ITEMS.get(self.tools.give_item.unwrap_or(usize::MAX));
        let selected_item_id = self
            .tools
            .give_item
            .and_then(|index| GIVE_ITEMS.get(index))
            .map(|item| item.id);
        let options: Vec<ComboboxOption> = GIVE_ITEMS
            .iter()
            .map(|item| ComboboxOption::new(item.id, item.name, item.id))
            .collect();
        let shell = cx.entity();
        let item_picker = Combobox::new(
            "give-item",
            &self.tools.give_item_query,
            options,
            selected_item_id.map(SharedString::from),
        )
        .empty_label(t!("tools.search.empty").to_string())
        .on_pick(move |value, _window, cx| {
            shell.update(cx, |this, cx| {
                if let Some(index) = GIVE_ITEMS.iter().position(|item| item.id == value.as_ref()) {
                    this.tools.give_item = Some(index);
                }
                cx.notify();
            });
        });
        let item_section = div()
            .mb(px(spacing::N8))
            .child(field_row(
                self,
                FieldRow::tool(
                    t!("tools.give.item").to_string(),
                    div()
                        .flex_1()
                        .max_w(px(360.))
                        .min_w(px(0.))
                        .child(item_picker)
                        .into_any_element(),
                ),
            ))
            .into_any_element();
        let mut sections: Vec<AnyElement> = vec![item_section];

        if let Some(item) = selected_item {
            if let Some(editor) = self.give_editor_section(item.id, version, cx) {
                sections.push(editor);
            }
            // 名称颜色
            let no_color_active = self.tools.give_color.is_empty();
            let mut color_chips: Vec<AnyElement> = vec![
                selectable_card("give-color-none", no_color_active, cx)
                    .h(px(22.))
                    .px(px(spacing::N8))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.tools.give_color.clear();
                        cx.notify();
                    }))
                    .child(
                        Text::new(t!("tools.give.noColor").to_string())
                            .tone(if no_color_active {
                                TextTone::Brand
                            } else {
                                TextTone::Secondary
                            })
                            .size(TextSize::Xs),
                    )
                    .into_any_element(),
            ];
            for (code, color) in MC_COLORS {
                let active = self.tools.give_color == format!("§{code}");
                color_chips.push(
                    color_swatch(
                        SharedString::from(format!("give-color-{code}")),
                        color,
                        active,
                        size::ICON_XL,
                        cx,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tools.give_color = format!("§{code}");
                        cx.notify();
                    }))
                    .into_any_element(),
                );
            }
            let hex_apply = selectable_card("give-hex-apply", false, cx)
                .px(px(spacing::N8))
                .py(px(spacing::N3))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    let hex = this.tools.give_hex.read(cx).value().to_string();
                    if let Some(code) = hex_to_section_x(&hex) {
                        this.tools.give_color = code;
                    }
                    cx.notify();
                }))
                .child(
                    Text::new(t!("tools.give.applyColor").to_string())
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm),
                );
            let color_row = if max >= 16.0 {
                field_row(
                    self,
                    FieldRow::tool(
                        t!("tools.give.nameColor").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N6))
                            .flex_wrap()
                            .children(color_chips)
                            .child({
                                let anchor =
                                    std::rc::Rc::new(std::cell::Cell::new(Bounds::default()));
                                let anchor_canvas = canvas(
                                    {
                                        let anchor = anchor.clone();
                                        move |bounds, _, _| anchor.set(bounds)
                                    },
                                    |_, _, _, _| {},
                                )
                                .size_full();
                                let trigger = selectable_card("give-color-picker", false, cx)
                                    .relative()
                                    .size(px(size::ICON_XL))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(radius::XS))
                                    .cursor_pointer()
                                    .child(
                                        div()
                                            .absolute()
                                            .top_0()
                                            .left_0()
                                            .size_full()
                                            .child(anchor_canvas),
                                    )
                                    .on_click(cx.listener({
                                        let anchor = anchor.clone();
                                        move |this, _, window, cx| {
                                            let raw =
                                                this.tools.give_hex.read(cx).value().to_string();
                                            let hex = raw.trim().trim_start_matches('#');
                                            let current = u32::from_str_radix(hex, 16)
                                                .ok()
                                                .filter(|_| hex.len() == 6)
                                                .map(|rgb| (rgb << 8) | 0xFF)
                                                .unwrap_or(0xFFAA00FF);
                                            if this.tools.aux_picker_target
                                                == Some(AuxColorTarget::GiveColor)
                                            {
                                                this.close_aux_color_picker(cx);
                                            } else {
                                                this.open_aux_color_picker(
                                                    AuxColorTarget::GiveColor,
                                                    current,
                                                    anchor.get(),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        }
                                    }))
                                    .child(Icon::new(IconName::Palette).size(px(size::ICON_SM)))
                                    .into_any_element();
                                div().relative().child(trigger)
                            })
                            .child(hex_apply)
                            .into_any_element(),
                    ),
                )
            } else {
                field_row(
                    self,
                    FieldRow::tool(
                        t!("tools.give.nameColor").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N6))
                            .flex_wrap()
                            .children(color_chips)
                            .into_any_element(),
                    ),
                )
            };
            sections.push(color_row);

            // 名称 + lore
            sections.push(field_row(
                self,
                FieldRow::tool(
                    t!("tools.give.customName").to_string(),
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(controls::text_field(self, &self.tools.give_name))
                        .into_any_element(),
                ),
            ));
            let preview_name = self.tools.give_name.read(cx).value().trim().to_string();
            let preview_name = if preview_name.is_empty() {
                localized(item.name, item.name_en).to_string()
            } else {
                preview_name
            };
            let mut preview = Text::new(preview_name)
                .size(TextSize::Lg)
                .weight(FontWeight::SEMIBOLD);
            if let Some(color) = section_color(&self.tools.give_color) {
                preview = preview.text_color(rgba(color));
            }
            sections.push(field_row(
                self,
                FieldRow::tool(
                    t!("tools.give.namePreview").to_string(),
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(preview)
                        .into_any_element(),
                ),
            ));
            sections.push(
                div()
                    .flex()
                    .items_start()
                    .gap(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.give.lore").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Base)
                            .flex_none()
                            .min_w(px(64.))
                            .flex_none(),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Textarea::new(&self.tools.give_lore)),
                    )
                    .into_any_element(),
            );

            // 复选
            if max >= 8.0 {
                let unbreakable = controls::check_toggle(
                    self,
                    SharedString::from("give-unbreakable"),
                    self.tools.give_unbreakable,
                    t!("tools.give.unbreakable").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.tools.give_unbreakable = !this.tools.give_unbreakable;
                    cx.notify();
                }));
                let hide_tooltip = controls::check_toggle(
                    self,
                    SharedString::from("give-hide-tooltip"),
                    self.tools.give_hide_tooltip,
                    t!("tools.give.hideTooltip").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.tools.give_hide_tooltip = !this.tools.give_hide_tooltip;
                    cx.notify();
                }));
                sections.push(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N16))
                        .mb(px(spacing::N8))
                        .child(unbreakable)
                        .child(hide_tooltip)
                        .into_any_element(),
                );
            } else {
                sections.push(
                    Text::new(t!("tools.give.oldVersionHint").to_string())
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Sm)
                        .mb(px(spacing::N8))
                        .into_any_element(),
                );
            }

            // 附魔
            let enchant_options: Vec<(String, String)> = filtered_enchantments(version)
                .iter()
                .map(|enchant| {
                    (
                        enchant.id.to_string(),
                        t!(
                            "tools.give.enchantOption",
                            name = enchant_name(enchant.id),
                            max = enchant.max.to_string()
                        )
                        .to_string(),
                    )
                })
                .collect();
            let enchant_current = self
                .tools
                .give_enchant_id
                .as_deref()
                .map(enchant_name)
                .unwrap_or_else(|| t!("tools.give.chooseEnchant").to_string());
            let enchant_select = controls::select_field(
                self,
                "give-enchant",
                enchant_current,
                enchant_options,
                std::rc::Rc::new(|index, this, cx| {
                    let version = VERSION_OPTIONS[this.tools.give_version].value;
                    if let Some(enchant) = filtered_enchantments(version).get(index) {
                        this.tools.give_enchant_id = Some(enchant.id.to_string());
                    }
                    cx.notify();
                }),
                cx,
            );
            let add_enchant = action_button(
                "give-enchant-add",
                Some(IconName::Plus),
                t!("tools.give.add").to_string(),
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                let Some(id) = this.tools.give_enchant_id.clone() else {
                    return;
                };
                let level = this
                    .tools
                    .give_enchant_level
                    .read(cx)
                    .value()
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(1)
                    .clamp(1, 255);
                this.tools.give_enchantments.push((id, level));
                this.tools.give_enchant_id = None;
                cx.notify();
            }));
            let mut enchant_section = div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(spacing::N6))
                .pt(px(spacing::N10))
                .mb(px(spacing::N12))
                .child(Divider::horizontal().absolute().top_0().left_0())
                .child(
                    Text::new(t!("tools.give.enchantments").to_string())
                        .tone(TextTone::Primary)
                        .size(TextSize::Base)
                        .weight(FontWeight::SEMIBOLD),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(140.))
                                .max_w(px(220.))
                                .child(enchant_select),
                        )
                        .child(number_input(self, &self.tools.give_enchant_level, 80.))
                        .child(add_enchant),
                );
            if !self.tools.give_enchantments.is_empty() {
                let tags: Vec<AnyElement> = self
                    .tools
                    .give_enchantments
                    .iter()
                    .enumerate()
                    .map(|(index, (id, level))| {
                        Surface::page()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N4))
                            .px(px(spacing::N10))
                            .py(px(spacing::N3))
                            .rounded(px(radius::FULL))
                            .child(
                                Text::new(format!("{} {}", enchant_name(id), level))
                                    .tone(TextTone::Secondary)
                                    .size(TextSize::Sm),
                            )
                            .child(
                                icon_action(
                                    self,
                                    SharedString::from(format!("give-ench-del-{index}")),
                                    IconName::Trash,
                                    IconActionTone::Danger,
                                    size::ICON_BOX,
                                    cx,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.tools.give_enchantments.remove(index);
                                        cx.notify();
                                    },
                                )),
                            )
                            .into_any_element()
                    })
                    .collect();
                enchant_section = enchant_section
                    .child(div().flex().flex_wrap().gap(px(spacing::N6)).children(tags));
            }
            sections.push(enchant_section.into_any_element());

            // 属性
            let attr_options: Vec<(String, String)> = filtered_attributes(version)
                .iter()
                .map(|attribute| {
                    (
                        attribute.id.to_string(),
                        attribute_name(attribute.id).to_string(),
                    )
                })
                .collect();
            let attr_current = self
                .tools
                .give_attribute_id
                .as_deref()
                .map(attribute_name)
                .unwrap_or_else(|| t!("tools.give.chooseAttribute").to_string());
            let attr_select = controls::select_field(
                self,
                "give-attr",
                attr_current,
                attr_options,
                std::rc::Rc::new(|index, this, cx| {
                    let version = VERSION_OPTIONS[this.tools.give_version].value;
                    if let Some(attribute) = filtered_attributes(version).get(index) {
                        this.tools.give_attribute_id = Some(attribute.id.to_string());
                    }
                    cx.notify();
                }),
                cx,
            );
            let add_attr = action_button(
                "give-attr-add",
                Some(IconName::Plus),
                t!("tools.give.add").to_string(),
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                let Some(id) = this.tools.give_attribute_id.clone() else {
                    return;
                };
                let amount = this
                    .tools
                    .give_attribute_amount
                    .read(cx)
                    .value()
                    .trim()
                    .parse::<f32>()
                    .unwrap_or(1.0);
                this.tools.give_attributes.push((id, amount));
                this.tools.give_attribute_id = None;
                cx.notify();
            }));
            let mut attr_section = div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(spacing::N6))
                .pt(px(spacing::N10))
                .mb(px(spacing::N12))
                .child(Divider::horizontal().absolute().top_0().left_0())
                .child(
                    Text::new(t!("tools.give.attributes").to_string())
                        .tone(TextTone::Primary)
                        .size(TextSize::Base)
                        .weight(FontWeight::SEMIBOLD),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(140.))
                                .max_w(px(220.))
                                .child(attr_select),
                        )
                        .child(number_input(self, &self.tools.give_attribute_amount, 80.))
                        .child(add_attr),
                );
            if !self.tools.give_attributes.is_empty() {
                let tags: Vec<AnyElement> = self
                    .tools
                    .give_attributes
                    .iter()
                    .enumerate()
                    .map(|(index, (id, amount))| {
                        Surface::page()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N4))
                            .px(px(spacing::N10))
                            .py(px(spacing::N3))
                            .rounded(px(radius::FULL))
                            .child(
                                Text::new(format!("{} +{}", attribute_name(id), amount))
                                    .tone(TextTone::Secondary)
                                    .size(TextSize::Sm),
                            )
                            .child(
                                icon_action(
                                    self,
                                    SharedString::from(format!("give-attr-del-{index}")),
                                    IconName::Trash,
                                    IconActionTone::Danger,
                                    size::ICON_BOX,
                                    cx,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.tools.give_attributes.remove(index);
                                        cx.notify();
                                    },
                                )),
                            )
                            .into_any_element()
                    })
                    .collect();
                attr_section = attr_section
                    .child(div().flex().flex_wrap().gap(px(spacing::N6)).children(tags));
            }
            sections.push(attr_section.into_any_element());

            // 输出
            let mods = self.give_mods(cx);
            let fragment = build_trade_item(item.id, 1, &mods, version, "");
            let command = build_give_command(item.id, 1, &mods, version);
            let raw_value = if modern {
                self.tools.give_raw_modern.read(cx).value().to_string()
            } else {
                self.tools.give_raw_legacy.read(cx).value().to_string()
            };
            let raw_error = if raw_value.trim().is_empty() {
                None
            } else {
                check_fragment(&raw_value)
            };
            let raw_area = if modern {
                Textarea::new(&self.tools.give_raw_modern)
            } else {
                Textarea::new(&self.tools.give_raw_legacy)
            };
            sections.push(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .pt(px(spacing::N10))
                    .child(Divider::horizontal().absolute().top_0().left_0())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                Text::new(
                                    t!(
                                        "tools.give.stackFragment",
                                        range = VERSION_OPTIONS[self.tools.give_version].range
                                    )
                                    .to_string(),
                                )
                                .tone(TextTone::Primary)
                                .size(TextSize::Base)
                                .weight(FontWeight::SEMIBOLD),
                            )
                            .child(copy_button(
                                self,
                                "give-copy-fragment",
                                t!("common.action.copy").to_string(),
                                fragment.clone(),
                                Some(t!("tools.give.stackCopied").to_string()),
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(spacing::N8))
                            .child(
                                Text::new(t!("tools.give.rawNbt").to_string())
                                    .tone(TextTone::Secondary)
                                    .size(TextSize::Base)
                                    .flex_none()
                                    .min_w(px(64.))
                                    .flex_none()
                                    .pt(px(spacing::N4)),
                            )
                            .child(div().flex_1().min_w(px(0.)).child(raw_area)),
                    )
                    .child(if let Some(error) = raw_error {
                        Text::new(error)
                            .tone(TextTone::Danger)
                            .size(TextSize::Sm)
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .child(
                        Text::new(fragment)
                            .tone(TextTone::Primary)
                            .size(TextSize::Sm)
                            .line_height(font::LH_RELAXED)
                            .px(px(spacing::N12))
                            .py(px(spacing::N10))
                            .rounded(px(radius::SM))
                            .bg(rgba(color::OVERLAY_35))
                            .font_family("Consolas"),
                    )
                    .child(
                        div().mt(px(spacing::N4)).child(output_block(
                            self,
                            OutputBlock::new(
                                t!(
                                    "tools.give.fullCommand",
                                    range = VERSION_OPTIONS[self.tools.give_version].range
                                )
                                .to_string(),
                                command,
                                t!("tools.give.outputEmpty").to_string(),
                            )
                            .copy(
                                "give-copy-command",
                                Some(t!("tools.give.commandCopied").to_string()),
                            )
                            .overlay()
                            .no_separator(),
                            cx,
                        )),
                    )
                    .child(empty_hint(self, t!("tools.give.pasteHint").to_string()))
                    .child(if !modern {
                        empty_hint(self, t!("tools.give.legacyTagHint").to_string())
                    } else {
                        div().into_any_element()
                    })
                    .child(if max < 13.0 {
                        empty_hint(self, t!("tools.give.legacyItemHint").to_string())
                    } else {
                        div().into_any_element()
                    })
                    .child(if !self.tools.give_attributes.is_empty() {
                        empty_hint(self, t!("tools.give.attributeHint").to_string())
                    } else {
                        div().into_any_element()
                    })
                    .into_any_element(),
            );
        } else {
            sections.push(empty_hint(
                self,
                t!("tools.give.selectItemFirst").to_string(),
            ));
        }

        div()
            .relative()
            .flex()
            .flex_col()
            .child(field_row(
                self,
                FieldRow::tool(
                    t!("tools.give.version").to_string(),
                    div()
                        .flex_1()
                        .min_w(px(180.))
                        .max_w(px(280.))
                        .child(version_select)
                        .into_any_element(),
                ),
            ))
            .children(sections)
            .child({
                let root_bounds = self.tools.aux_picker_root.clone();
                div().absolute().top_0().left_0().size_full().child(
                    canvas(move |bounds, _, _| root_bounds.set(bounds), |_, _, _, _| {})
                        .size_full(),
                )
            })
            .children(if self.tools.aux_picker_target.is_some() {
                Some(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| this.close_aux_color_picker(cx)),
                        ),
                )
            } else {
                None
            })
            .children(if self.tools.aux_picker_target.is_some() {
                let pos = self.tools.aux_picker_pos;
                Some(
                    div()
                        .absolute()
                        .left(px(f32::from(pos.x)))
                        .top(px(f32::from(pos.y)))
                        .child(color_picker_popup(
                            self,
                            &self.tools.aux_picker,
                            std::rc::Rc::new(|this, window, cx, color| {
                                this.commit_aux_color(color, window, cx)
                            }),
                            std::rc::Rc::new(|this, cx| this.close_aux_color_picker(cx)),
                            cx,
                        )),
                )
            } else {
                None
            })
            .into_any_element()
    }
}

fn toggle_color(colors: &mut Vec<u32>, color: u32) {
    if let Some(index) = colors.iter().position(|candidate| *candidate == color) {
        colors.remove(index);
    } else {
        colors.push(color);
    }
}

fn merge_fragments(editor: String, raw: String) -> String {
    match (editor.trim(), raw.trim()) {
        ("", "") => String::new(),
        ("", raw) => raw.to_string(),
        (editor, "") => editor.to_string(),
        (editor, raw) => format!("{editor},{raw}"),
    }
}

fn section_color(code: &str) -> Option<u32> {
    if let Some(rest) = code.strip_prefix("§x") {
        let hex: String = rest.chars().filter(|ch| *ch != '§').collect();
        if hex.len() == 6 {
            return u32::from_str_radix(&hex, 16)
                .ok()
                .map(|rgb| (rgb << 8) | 0xFF);
        }
    }
    let key = code.strip_prefix('§')?;
    MC_COLORS
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, color)| *color)
}
