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
use crate::mc::give_data::{GIVE_ITEMS, GiveItem, VERSION_OPTIONS};
use crate::ui::components::color::color_swatch;
use crate::ui::components::color_picker::color_picker_popup;
use crate::ui::components::controls;
use crate::ui::components::output::{OutputBlock, copy_button, output_block};
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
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

mod helpers;

use helpers::section_color;

mod color_section;
mod output;

impl Shell {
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
            sections.push(self.give_color_section(max, cx));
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
                            .w(px(80.))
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
                        .child(div().w(px(180.)).child(enchant_select))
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
                        .child(div().w(px(180.)).child(attr_select))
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

            sections.push(self.give_output_section(item, version, modern, max, cx));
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
                    div().w(px(230.)).child(version_select).into_any_element(),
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
