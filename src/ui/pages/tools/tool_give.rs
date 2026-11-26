//! 工具箱：物品 NBT 生成面板（对照 Tauri GiveGeneratorTool）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{AuxColorTarget, PopupId, Shell};
use crate::core::tools::give::{
    AttributeInput, EnchantInput, ItemMods, attribute_name, build_give_command, build_trade_item,
    check_fragment, enchant_name, filtered_attributes, filtered_enchantments, hex_to_section_x,
    is_modern, localized, max_version,
};
use crate::core::tools::give_data::{GIVE_ITEMS, VERSION_OPTIONS};
use crate::ui::components::color_picker::color_picker_popup;
use crate::ui::components::combobox::{SearchOption, SearchSelect, search_select};
use crate::ui::components::controls;
use crate::ui::motion::HoverConfig;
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
                self.tools.give_raw_modern.read(cx).value().to_string()
            } else {
                String::new()
            },
            raw_legacy: if is_modern(version) {
                String::new()
            } else {
                self.tools.give_raw_legacy.read(cx).value().to_string()
            },
        }
    }

    pub(crate) fn tool_give_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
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

        let label = |text: String| {
            div()
                .w(px(80.))
                .flex_none()
                .text_size(px(font::BASE))
                .text_color(rgba(palette.text_secondary))
                .child(text)
                .into_any_element()
        };
        let row = |children: Vec<AnyElement>| {
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .mb(px(spacing::N8))
                .flex_wrap()
                .children(children)
                .into_any_element()
        };

        let selected_item = GIVE_ITEMS.get(self.tools.give_item.unwrap_or(usize::MAX));
        let selected_item_id = self
            .tools
            .give_item
            .and_then(|index| GIVE_ITEMS.get(index))
            .map(|item| item.id);
        let options: Vec<SearchOption> = GIVE_ITEMS
            .iter()
            .map(|item| SearchOption {
                value: item.id.to_string(),
                label: item.name.to_string(),
                desc: item.id.to_string(),
            })
            .collect();
        let open = self.tools.give_item_open;
        let closing = self.tools.give_item_closing;
        let item_picker = search_select(
            self,
            SearchSelect {
                id: SharedString::from("give-item"),
                input: self.tools.give_item_query.clone(),
                open,
                closing,
                options,
                selected: selected_item_id.map(str::to_string),
                allow_custom: false,
                on_open: std::rc::Rc::new(|this, cx| {
                    if !this.open_popup(PopupId::GiveItemPicker, cx) {
                        return;
                    }
                    this.tools.give_item_open = true;
                    this.tools.give_item_closing = false;
                    cx.notify();
                }),
                on_close: std::rc::Rc::new(|this, cx| this.close_give_items(cx)),
                on_pick: std::rc::Rc::new(|value, this, cx| {
                    if let Some(index) = GIVE_ITEMS.iter().position(|item| item.id == value) {
                        this.tools.give_item = Some(index);
                    }
                    this.close_give_items(cx);
                }),
            },
            cx,
        );
        let item_section = div()
            .mb(px(spacing::N8))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(label(t!("tools.give.item").to_string()))
                    .child(
                        div()
                            .flex_1()
                            .max_w(px(360.))
                            .min_w(px(0.))
                            .child(item_picker),
                    ),
            )
            .into_any_element();
        let mut sections: Vec<AnyElement> = vec![item_section];

        if let Some(item) = selected_item {
            // 名称颜色
            let mut color_chips: Vec<AnyElement> = vec![
                div()
                    .id("give-color-none")
                    .h(px(22.))
                    .px(px(spacing::N8))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(if self.tools.give_color.is_empty() {
                        rgba(palette.brand)
                    } else {
                        rgba(palette.border_default)
                    })
                    .bg(rgba(palette.surface_page))
                    .text_size(px(font::XS))
                    .text_color(if self.tools.give_color.is_empty() {
                        rgba(palette.brand)
                    } else {
                        rgba(palette.text_secondary)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.tools.give_color.clear();
                        cx.notify();
                    }))
                    .child(t!("tools.give.noColor").to_string())
                    .into_any_element(),
            ];
            for (code, color) in MC_COLORS {
                let active = self.tools.give_color == format!("§{code}");
                let mut chip = div()
                    .id(SharedString::from(format!("give-color-{code}")))
                    .size(px(size::ICON_XL))
                    .rounded(px(radius::XXS))
                    .bg(rgba(color))
                    .border_color(if active {
                        rgba(palette.brand)
                    } else {
                        rgba(palette.border_strong)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tools.give_color = format!("§{code}");
                        cx.notify();
                    }));
                chip = if active {
                    chip.border_2()
                } else {
                    chip.border_1()
                };
                color_chips.push(chip.into_any_element());
            }
            let hex_apply = div()
                .id("give-hex-apply")
                .px(px(spacing::N8))
                .py(px(spacing::N3))
                .rounded(px(radius::SM))
                .border_1()
                .border_color(rgba(palette.border_default))
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_secondary))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    let hex = this.tools.give_hex.read(cx).value().to_string();
                    if let Some(code) = hex_to_section_x(&hex) {
                        this.tools.give_color = code;
                    }
                    cx.notify();
                }))
                .child(t!("tools.give.applyColor").to_string());
            let color_row = if max >= 16.0 {
                row(vec![
                    label(t!("tools.give.nameColor").to_string()),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N6))
                        .flex_wrap()
                        .children(color_chips)
                        .child({
                            let anchor = std::rc::Rc::new(std::cell::Cell::new(Bounds::default()));
                            let anchor_canvas = canvas(
                                {
                                    let anchor = anchor.clone();
                                    move |bounds, _, _| anchor.set(bounds)
                                },
                                |_, _, _, _| {},
                            )
                            .size_full();
                            let trigger = div()
                                .relative()
                                .id("give-color-picker")
                                .size(px(size::ICON_XL))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(radius::XS))
                                .border_1()
                                .border_color(rgba(palette.border_default))
                                .bg(rgba(palette.surface_page))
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
                                        let raw = this.tools.give_hex.read(cx).value().to_string();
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
                ])
            } else {
                row(vec![
                    label(t!("tools.give.nameColor").to_string()),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N6))
                        .flex_wrap()
                        .children(color_chips)
                        .into_any_element(),
                ])
            };
            sections.push(color_row);

            // 名称 + lore
            sections.push(row(vec![
                label(t!("tools.give.customName").to_string()),
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(controls::text_field(self, &self.tools.give_name))
                    .into_any_element(),
            ]));
            let preview_name = self.tools.give_name.read(cx).value().trim().to_string();
            let preview_name = if preview_name.is_empty() {
                localized(item.name, item.name_en).to_string()
            } else {
                preview_name
            };
            let preview_color =
                section_color(&self.tools.give_color).unwrap_or(self.palette.text_primary);
            sections.push(row(vec![
                label(t!("tools.give.namePreview").to_string()),
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .text_size(px(font::LG))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(preview_color))
                    .child(preview_name)
                    .into_any_element(),
            ]));
            sections.push(
                div()
                    .flex()
                    .items_start()
                    .gap(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .child(label(t!("tools.give.lore").to_string()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Textarea::new(&self.tools.give_lore).h(px(56.))),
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
                    div()
                        .mb(px(spacing::N8))
                        .text_size(px(font::SM))
                        .text_color(rgba(palette.text_tertiary))
                        .child(t!("tools.give.oldVersionHint").to_string())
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
            let add_enchant = div()
                .id("give-enchant-add")
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .h(px(30.))
                .px(px(spacing::N10))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(palette.border_default))
                .cursor_pointer()
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_secondary))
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
                }))
                .child(Icon::new(IconName::Plus).size(px(size::ICON_SM)))
                .child(t!("tools.give.add").to_string());
            let mut enchant_section = div()
                .flex()
                .flex_col()
                .gap(px(spacing::N6))
                .pt(px(spacing::N10))
                .mb(px(spacing::N12))
                .border_t_1()
                .border_color(rgba(palette.border_default))
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.text_primary))
                        .child(t!("tools.give.enchantments").to_string()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .child(div().w(px(180.)).child(enchant_select))
                        .child(
                            div()
                                .w(px(80.))
                                .child(Input::new(&self.tools.give_enchant_level).h(px(30.))),
                        )
                        .child(add_enchant),
                );
            if !self.tools.give_enchantments.is_empty() {
                let tags: Vec<AnyElement> = self
                    .tools
                    .give_enchantments
                    .iter()
                    .enumerate()
                    .map(|(index, (id, level))| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N4))
                            .px(px(spacing::N10))
                            .py(px(spacing::N3))
                            .rounded(px(radius::FULL))
                            .bg(rgba(palette.surface_page))
                            .border_1()
                            .border_color(rgba(palette.border_default))
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.text_secondary))
                            .child(format!("{} {}", enchant_name(id), level))
                            .child(
                                self.hoverable(
                                    SharedString::from(format!("give-ench-del-{index}")),
                                    HoverConfig::new()
                                        .fg(palette.text_tertiary, palette.danger)
                                        .radius(radius::SM),
                                    cx,
                                )
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.tools.give_enchantments.remove(index);
                                    cx.notify();
                                }))
                                .child(Icon::new(IconName::Trash).size(px(size::ICON_XS))),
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
            let add_attr = div()
                .id("give-attr-add")
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .h(px(30.))
                .px(px(spacing::N10))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(palette.border_default))
                .cursor_pointer()
                .text_size(px(font::SM))
                .text_color(rgba(palette.text_secondary))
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
                }))
                .child(Icon::new(IconName::Plus).size(px(size::ICON_SM)))
                .child(t!("tools.give.add").to_string());
            let mut attr_section = div()
                .flex()
                .flex_col()
                .gap(px(spacing::N6))
                .pt(px(spacing::N10))
                .mb(px(spacing::N12))
                .border_t_1()
                .border_color(rgba(palette.border_default))
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.text_primary))
                        .child(t!("tools.give.attributes").to_string()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .child(div().w(px(180.)).child(attr_select))
                        .child(
                            div()
                                .w(px(80.))
                                .child(Input::new(&self.tools.give_attribute_amount).h(px(30.))),
                        )
                        .child(add_attr),
                );
            if !self.tools.give_attributes.is_empty() {
                let tags: Vec<AnyElement> = self
                    .tools
                    .give_attributes
                    .iter()
                    .enumerate()
                    .map(|(index, (id, amount))| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N4))
                            .px(px(spacing::N10))
                            .py(px(spacing::N3))
                            .rounded(px(radius::FULL))
                            .bg(rgba(palette.surface_page))
                            .border_1()
                            .border_color(rgba(palette.border_default))
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.text_secondary))
                            .child(format!("{} +{}", attribute_name(id), amount))
                            .child(
                                self.hoverable(
                                    SharedString::from(format!("give-attr-del-{index}")),
                                    HoverConfig::new()
                                        .fg(palette.text_tertiary, palette.danger)
                                        .radius(radius::SM),
                                    cx,
                                )
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.tools.give_attributes.remove(index);
                                    cx.notify();
                                }))
                                .child(Icon::new(IconName::Trash).size(px(size::ICON_XS))),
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
            let copy_fragment = fragment.clone();
            let copy_command = command.clone();
            sections.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .pt(px(spacing::N10))
                    .border_t_1()
                    .border_color(rgba(palette.border_default))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(font::BASE))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(palette.text_primary))
                                    .child(
                                        t!(
                                            "tools.give.stackFragment",
                                            range = VERSION_OPTIONS[self.tools.give_version].range
                                        )
                                        .to_string(),
                                    ),
                            )
                            .child(
                                div()
                                    .id("give-copy-fragment")
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N4))
                                    .h(px(26.))
                                    .px(px(spacing::N8))
                                    .rounded(px(radius::SM))
                                    .border_1()
                                    .border_color(rgba(palette.border_default))
                                    .cursor_pointer()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(palette.text_secondary))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                            copy_fragment.clone(),
                                        ));
                                        this.push_sys_log(t!("tools.give.stackCopied").to_string());
                                        cx.notify();
                                    }))
                                    .child(Icon::new(IconName::Copy).size(px(size::ICON_SM)))
                                    .child(t!("common.action.copy").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(spacing::N8))
                            .child(
                                div()
                                    .w(px(80.))
                                    .flex_none()
                                    .pt(px(spacing::N4))
                                    .text_size(px(font::BASE))
                                    .text_color(rgba(palette.text_secondary))
                                    .child(t!("tools.give.rawNbt").to_string()),
                            )
                            .child(div().flex_1().min_w(px(0.)).child(raw_area.h(px(52.)))),
                    )
                    .child(if let Some(error) = raw_error {
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(palette.danger))
                            .child(error)
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .child(
                        div()
                            .px(px(spacing::N12))
                            .py(px(spacing::N10))
                            .rounded(px(radius::SM))
                            .bg(rgba(color::OVERLAY_35))
                            .font_family("Consolas")
                            .text_size(px(font::SM))
                            .line_height(relative(font::LH_RELAXED))
                            .text_color(rgba(palette.text_primary))
                            .child(fragment.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .mt(px(spacing::N4))
                            .child(
                                div()
                                    .text_size(px(font::BASE))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(palette.text_primary))
                                    .child(
                                        t!(
                                            "tools.give.fullCommand",
                                            range = VERSION_OPTIONS[self.tools.give_version].range
                                        )
                                        .to_string(),
                                    ),
                            )
                            .child(
                                div()
                                    .id("give-copy-command")
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N4))
                                    .h(px(26.))
                                    .px(px(spacing::N8))
                                    .rounded(px(radius::SM))
                                    .border_1()
                                    .border_color(rgba(palette.border_default))
                                    .cursor_pointer()
                                    .text_size(px(font::SM))
                                    .text_color(rgba(palette.text_secondary))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                            copy_command.clone(),
                                        ));
                                        this.push_sys_log(
                                            t!("tools.give.commandCopied").to_string(),
                                        );
                                        cx.notify();
                                    }))
                                    .child(Icon::new(IconName::Copy).size(px(size::ICON_SM)))
                                    .child(t!("common.action.copy").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .px(px(spacing::N12))
                            .py(px(spacing::N10))
                            .rounded(px(radius::SM))
                            .bg(rgba(color::OVERLAY_35))
                            .font_family("Consolas")
                            .text_size(px(font::SM))
                            .line_height(relative(font::LH_RELAXED))
                            .text_color(rgba(palette.text_primary))
                            .child(if command.is_empty() {
                                t!("tools.give.outputEmpty").to_string()
                            } else {
                                command
                            }),
                    )
                    .child(hint(t!("tools.give.pasteHint").to_string(), &palette))
                    .child(if !modern {
                        hint(t!("tools.give.legacyTagHint").to_string(), &palette)
                    } else {
                        div().into_any_element()
                    })
                    .child(if max < 13.0 {
                        hint(t!("tools.give.legacyItemHint").to_string(), &palette)
                    } else {
                        div().into_any_element()
                    })
                    .child(if !self.tools.give_attributes.is_empty() {
                        hint(t!("tools.give.attributeHint").to_string(), &palette)
                    } else {
                        div().into_any_element()
                    })
                    .into_any_element(),
            );
        } else {
            sections.push(
                div()
                    .text_size(px(font::SM))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("tools.give.selectItemFirst").to_string())
                    .into_any_element(),
            );
        }

        div()
            .relative()
            .flex()
            .flex_col()
            .child(row(vec![
                label(t!("tools.give.version").to_string()),
                div().w(px(230.)).child(version_select).into_any_element(),
            ]))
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

fn hint(text: String, palette: &Palette) -> AnyElement {
    div()
        .text_size(px(font::XS))
        .line_height(relative(font::LH_NORMAL))
        .text_color(rgba(palette.text_tertiary))
        .child(text)
        .into_any_element()
}
