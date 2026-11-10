//! 工具箱：物品 NBT 生成面板（对照 Tauri GiveGeneratorTool）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::core::give::{
    AttributeInput, EnchantInput, ItemMods, attribute_name, build_give_command, build_trade_item,
    check_fragment, enchant_name, filtered_attributes, filtered_enchantments, hex_to_section_x,
    is_modern, max_version,
};
use crate::core::give_data::{GIVE_ITEMS, GiveItem, VERSION_OPTIONS};
use crate::ui::controls;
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
        let version = VERSION_OPTIONS[self.give_version].value;
        let max = max_version(version);
        ItemMods {
            color_code: self.give_color.clone(),
            custom_name: self.give_name.read(cx).value().to_string(),
            lore: self
                .give_lore
                .read(cx)
                .value()
                .lines()
                .map(|line| line.to_string())
                .collect(),
            unbreakable: self.give_unbreakable && max >= 8.0,
            hide_tooltip: self.give_hide_tooltip && max >= 8.0,
            enchantments: self
                .give_enchantments
                .iter()
                .map(|(id, level)| EnchantInput {
                    id: id.clone(),
                    level: *level,
                })
                .collect(),
            attributes: self
                .give_attributes
                .iter()
                .map(|(id, amount)| AttributeInput {
                    id: id.clone(),
                    amount: *amount,
                })
                .collect(),
            raw_modern: if is_modern(version) {
                self.give_raw_modern.read(cx).value().to_string()
            } else {
                String::new()
            },
            raw_legacy: if is_modern(version) {
                String::new()
            } else {
                self.give_raw_legacy.read(cx).value().to_string()
            },
        }
    }

    fn give_filtered_items(&self, cx: &Context<Self>) -> Vec<&'static GiveItem> {
        let query = self.give_item_query.read(cx).value().trim().to_lowercase();
        GIVE_ITEMS
            .iter()
            .filter(|item| {
                query.is_empty()
                    || item.id.contains(&query)
                    || item.name.contains(&query)
                    || item.name_en.to_lowercase().contains(&query)
            })
            .take(50)
            .collect()
    }

    pub(crate) fn tool_give_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let version = VERSION_OPTIONS[self.give_version].value;
        let max = max_version(version);
        let modern = is_modern(version);

        let version_select = controls::select_field(
            self,
            "give-version",
            VERSION_OPTIONS[self.give_version].label.to_string(),
            VERSION_OPTIONS
                .iter()
                .map(|option| (option.value.to_string(), option.label.to_string()))
                .collect(),
            std::rc::Rc::new(|index, this, cx| {
                this.give_version = index;
                let version = VERSION_OPTIONS[index].value;
                let max = max_version(version);
                this.give_enchantments.retain(|(id, _)| {
                    filtered_enchantments(version)
                        .iter()
                        .any(|enchant| enchant.id == id)
                });
                this.give_attributes.retain(|(id, _)| {
                    filtered_attributes(version)
                        .iter()
                        .any(|attribute| attribute.id == id)
                });
                if this.give_color.starts_with("§x") && max < 16.0 {
                    this.give_color.clear();
                }
                if max < 8.0 {
                    this.give_unbreakable = false;
                    this.give_hide_tooltip = false;
                }
                cx.notify();
            }),
            cx,
        );

        let label = |text: String| {
            div()
                .w(px(64.))
                .flex_none()
                .text_size(px(12.5))
                .text_color(rgba(palette.text_secondary))
                .child(text)
                .into_any_element()
        };
        let row = |children: Vec<AnyElement>| {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .mb(px(8.))
                .flex_wrap()
                .children(children)
                .into_any_element()
        };

        let selected_item = GIVE_ITEMS.get(self.give_item.unwrap_or(usize::MAX));
        let item_input = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .flex_1()
            .min_w(px(0.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .max_w(px(360.))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            if !this.give_item_open {
                                this.give_item_open = true;
                                cx.notify();
                            }
                        }),
                    )
                    .child(controls::text_field(self, &self.give_item_query)),
            )
            .child(
                div()
                    .id("give-item-toggle")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(26.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .cursor_pointer()
                    .text_color(rgba(palette.text_tertiary))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            if this.give_item_open {
                                this.close_give_items(cx);
                            } else {
                                this.give_item_closing = false;
                                this.give_item_open = true;
                                cx.notify();
                            }
                        }),
                    )
                    .child(
                        Icon::new(if self.give_item_open {
                            IconName::ChevronUp
                        } else {
                            IconName::ChevronDown
                        })
                        .size(px(14.)),
                    ),
            )
            .into_any_element();
        let open = self.give_item_open;
        let item_list = if self.give_item_open || self.give_item_closing {
            let items = self.give_filtered_items(cx);
            let rows: Vec<AnyElement> = items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let id = GIVE_ITEMS
                        .iter()
                        .position(|candidate| std::ptr::eq(candidate, *item))
                        .unwrap_or(index);
                    div()
                        .id(SharedString::from(format!("give-item-{id}")))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .px(px(8.))
                        .py(px(5.))
                        .rounded(px(radius::SM))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgba(palette.surface_hover)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.give_item = Some(id);
                            this.give_item_open = false;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(rgba(palette.text_primary))
                                .child(item.name.to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgba(palette.text_tertiary))
                                .child(item.id.to_string()),
                        )
                        .into_any_element()
                })
                .collect();
            deferred(
                div()
                    .id("give-item-popover")
                    .absolute()
                    .top(px(34.))
                    .left(px(64.))
                    .right(px(0.))
                    .max_h(px(200.))
                    .overflow_y_scroll()
                    .p(px(4.))
                    .bg(rgba(palette.surface_card))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .rounded(px(radius::SM))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .children(rows)
                    .with_animation(
                        SharedString::from(if open { "item-pop" } else { "item-pop-out" }),
                        Animation::new(motion::FAST).with_easing(motion::ease),
                        move |el, delta| {
                            if open {
                                el.opacity(delta).mt(px(-4.0 * (1.0 - delta)))
                            } else {
                                el.opacity(1.0 - delta).mt(px(-4.0 * delta))
                            }
                        },
                    ),
            )
            .into_any_element()
        } else {
            div().into_any_element()
        };
        let item_section = div()
            .relative()
            .mb(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(label(t!("tools.give.item").to_string()))
                    .child(item_input),
            )
            .child(item_list)
            .into_any_element();
        let mut sections: Vec<AnyElement> = vec![item_section];

        if let Some(item) = selected_item {
            // 名称颜色
            let mut color_chips: Vec<AnyElement> = vec![
                div()
                    .id("give-color-none")
                    .h(px(22.))
                    .px(px(8.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(if self.give_color.is_empty() {
                        rgba(palette.brand)
                    } else {
                        rgba(palette.border_default)
                    })
                    .bg(rgba(palette.surface_page))
                    .text_size(px(11.))
                    .text_color(if self.give_color.is_empty() {
                        rgba(palette.brand)
                    } else {
                        rgba(palette.text_secondary)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.give_color.clear();
                        cx.notify();
                    }))
                    .child(t!("tools.give.noColor").to_string())
                    .into_any_element(),
            ];
            for (code, color) in MC_COLORS {
                let active = self.give_color == format!("§{code}");
                let mut chip = div()
                    .id(SharedString::from(format!("give-color-{code}")))
                    .size(px(18.))
                    .rounded(px(3.))
                    .bg(rgba(color))
                    .border_color(if active {
                        rgba(palette.brand)
                    } else {
                        rgba(palette.border_strong)
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.give_color = format!("§{code}");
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
                .px(px(8.))
                .py(px(3.))
                .rounded(px(radius::SM))
                .border_1()
                .border_color(rgba(palette.border_default))
                .text_size(px(12.))
                .text_color(rgba(palette.text_secondary))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    let hex = this.give_hex.read(cx).value().to_string();
                    if let Some(code) = hex_to_section_x(&hex) {
                        this.give_color = code;
                    }
                    cx.notify();
                }))
                .child("应用".to_string());
            let color_row = if max >= 16.0 {
                row(vec![
                    label(t!("tools.give.nameColor").to_string()),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .flex_wrap()
                        .children(color_chips)
                        .child(
                            div()
                                .w(px(96.))
                                .child(Input::new(&self.give_hex).h(px(26.))),
                        )
                        .child(hex_apply)
                        .into_any_element(),
                ])
            } else {
                row(vec![
                    label(t!("tools.give.nameColor").to_string()),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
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
                    .child(controls::text_field(self, &self.give_name))
                    .into_any_element(),
            ]));
            sections.push(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .mb(px(8.))
                    .child(label(t!("tools.give.lore").to_string()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Textarea::new(&self.give_lore).h(px(56.))),
                    )
                    .into_any_element(),
            );

            // 复选
            if max >= 8.0 {
                let unbreakable = controls::check_toggle(
                    self,
                    SharedString::from("give-unbreakable"),
                    self.give_unbreakable,
                    t!("tools.give.unbreakable").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.give_unbreakable = !this.give_unbreakable;
                    cx.notify();
                }));
                let hide_tooltip = controls::check_toggle(
                    self,
                    SharedString::from("give-hide-tooltip"),
                    self.give_hide_tooltip,
                    t!("tools.give.hideTooltip").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.give_hide_tooltip = !this.give_hide_tooltip;
                    cx.notify();
                }));
                sections.push(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(16.))
                        .mb(px(8.))
                        .child(unbreakable)
                        .child(hide_tooltip)
                        .into_any_element(),
                );
            } else {
                sections.push(
                    div()
                        .mb(px(8.))
                        .text_size(px(11.5))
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
                    let version = VERSION_OPTIONS[this.give_version].value;
                    if let Some(enchant) = filtered_enchantments(version).get(index) {
                        this.give_enchant_id = Some(enchant.id.to_string());
                    }
                    cx.notify();
                }),
                cx,
            );
            let add_enchant = div()
                .id("give-enchant-add")
                .flex()
                .items_center()
                .gap(px(4.))
                .h(px(30.))
                .px(px(10.))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(palette.border_default))
                .cursor_pointer()
                .text_size(px(12.))
                .text_color(rgba(palette.text_secondary))
                .on_click(cx.listener(|this, _, _, cx| {
                    let Some(id) = this.give_enchant_id.clone() else {
                        return;
                    };
                    let level = this
                        .give_enchant_level
                        .read(cx)
                        .value()
                        .trim()
                        .parse::<u32>()
                        .unwrap_or(1)
                        .clamp(1, 255);
                    this.give_enchantments.push((id, level));
                    this.give_enchant_id = None;
                    cx.notify();
                }))
                .child(Icon::new(IconName::Plus).size(px(13.)))
                .child(t!("tools.give.add").to_string());
            let mut enchant_section = div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .pt(px(10.))
                .mb(px(12.))
                .border_t_1()
                .border_color(rgba(palette.border_default))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.text_primary))
                        .child(t!("tools.give.enchantments").to_string()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().w(px(180.)).child(enchant_select))
                        .child(
                            div()
                                .w(px(64.))
                                .child(Input::new(&self.give_enchant_level).h(px(30.))),
                        )
                        .child(add_enchant),
                );
            if !self.give_enchantments.is_empty() {
                let tags: Vec<AnyElement> = self
                    .give_enchantments
                    .iter()
                    .enumerate()
                    .map(|(index, (id, level))| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .px(px(10.))
                            .py(px(3.))
                            .rounded(px(radius::FULL))
                            .bg(rgba(palette.surface_page))
                            .border_1()
                            .border_color(rgba(palette.border_default))
                            .text_size(px(12.))
                            .text_color(rgba(palette.text_secondary))
                            .child(format!("{} {}", enchant_name(id), level))
                            .child(
                                div()
                                    .id(SharedString::from(format!("give-ench-del-{index}")))
                                    .cursor_pointer()
                                    .text_color(rgba(palette.text_tertiary))
                                    .hover(|style| style.text_color(rgba(palette.danger)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.give_enchantments.remove(index);
                                        cx.notify();
                                    }))
                                    .child(Icon::new(IconName::Trash).size(px(12.))),
                            )
                            .into_any_element()
                    })
                    .collect();
                enchant_section =
                    enchant_section.child(div().flex().flex_wrap().gap(px(6.)).children(tags));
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
                    let version = VERSION_OPTIONS[this.give_version].value;
                    if let Some(attribute) = filtered_attributes(version).get(index) {
                        this.give_attribute_id = Some(attribute.id.to_string());
                    }
                    cx.notify();
                }),
                cx,
            );
            let add_attr = div()
                .id("give-attr-add")
                .flex()
                .items_center()
                .gap(px(4.))
                .h(px(30.))
                .px(px(10.))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(palette.border_default))
                .cursor_pointer()
                .text_size(px(12.))
                .text_color(rgba(palette.text_secondary))
                .on_click(cx.listener(|this, _, _, cx| {
                    let Some(id) = this.give_attribute_id.clone() else {
                        return;
                    };
                    let amount = this
                        .give_attribute_amount
                        .read(cx)
                        .value()
                        .trim()
                        .parse::<f32>()
                        .unwrap_or(1.0);
                    this.give_attributes.push((id, amount));
                    this.give_attribute_id = None;
                    cx.notify();
                }))
                .child(Icon::new(IconName::Plus).size(px(13.)))
                .child(t!("tools.give.add").to_string());
            let mut attr_section = div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .pt(px(10.))
                .mb(px(12.))
                .border_t_1()
                .border_color(rgba(palette.border_default))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(palette.text_primary))
                        .child(t!("tools.give.attributes").to_string()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().w(px(180.)).child(attr_select))
                        .child(
                            div()
                                .w(px(64.))
                                .child(Input::new(&self.give_attribute_amount).h(px(30.))),
                        )
                        .child(add_attr),
                );
            if !self.give_attributes.is_empty() {
                let tags: Vec<AnyElement> = self
                    .give_attributes
                    .iter()
                    .enumerate()
                    .map(|(index, (id, amount))| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .px(px(10.))
                            .py(px(3.))
                            .rounded(px(radius::FULL))
                            .bg(rgba(palette.surface_page))
                            .border_1()
                            .border_color(rgba(palette.border_default))
                            .text_size(px(12.))
                            .text_color(rgba(palette.text_secondary))
                            .child(format!("{} +{}", attribute_name(id), amount))
                            .child(
                                div()
                                    .id(SharedString::from(format!("give-attr-del-{index}")))
                                    .cursor_pointer()
                                    .text_color(rgba(palette.text_tertiary))
                                    .hover(|style| style.text_color(rgba(palette.danger)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.give_attributes.remove(index);
                                        cx.notify();
                                    }))
                                    .child(Icon::new(IconName::Trash).size(px(12.))),
                            )
                            .into_any_element()
                    })
                    .collect();
                attr_section =
                    attr_section.child(div().flex().flex_wrap().gap(px(6.)).children(tags));
            }
            sections.push(attr_section.into_any_element());

            // 输出
            let mods = self.give_mods(cx);
            let fragment = build_trade_item(item.id, 1, &mods, version, "");
            let command = build_give_command(item.id, 1, &mods, version);
            let raw_value = if modern {
                self.give_raw_modern.read(cx).value().to_string()
            } else {
                self.give_raw_legacy.read(cx).value().to_string()
            };
            let raw_error = if raw_value.trim().is_empty() {
                None
            } else {
                check_fragment(&raw_value)
            };
            let raw_area = if modern {
                Textarea::new(&self.give_raw_modern)
            } else {
                Textarea::new(&self.give_raw_legacy)
            };
            let copy_fragment = fragment.clone();
            let copy_command = command.clone();
            sections.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .pt(px(10.))
                    .border_t_1()
                    .border_color(rgba(palette.border_default))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(palette.text_primary))
                                    .child(
                                        t!(
                                            "tools.give.stackFragment",
                                            range = VERSION_OPTIONS[self.give_version].range
                                        )
                                        .to_string(),
                                    ),
                            )
                            .child(
                                div()
                                    .id("give-copy-fragment")
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .h(px(26.))
                                    .px(px(8.))
                                    .rounded(px(radius::SM))
                                    .border_1()
                                    .border_color(rgba(palette.border_default))
                                    .cursor_pointer()
                                    .text_size(px(12.))
                                    .text_color(rgba(palette.text_secondary))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                            copy_fragment.clone(),
                                        ));
                                        this.push_sys_log(t!("tools.give.stackCopied").to_string());
                                        cx.notify();
                                    }))
                                    .child(Icon::new(IconName::Copy).size(px(13.)))
                                    .child(t!("common.action.copy").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(8.))
                            .child(
                                div()
                                    .w(px(64.))
                                    .flex_none()
                                    .pt(px(4.))
                                    .text_size(px(12.5))
                                    .text_color(rgba(palette.text_secondary))
                                    .child(t!("tools.give.rawNbt").to_string()),
                            )
                            .child(div().flex_1().min_w(px(0.)).child(raw_area.h(px(52.)))),
                    )
                    .child(if let Some(error) = raw_error {
                        div()
                            .text_size(px(11.5))
                            .text_color(rgba(palette.danger))
                            .child(error)
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .child(
                        div()
                            .px(px(12.))
                            .py(px(10.))
                            .rounded(px(radius::SM))
                            .bg(rgba(0x00000059))
                            .font_family("Consolas")
                            .text_size(px(12.))
                            .line_height(relative(1.6))
                            .text_color(rgba(palette.text_primary))
                            .child(fragment.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .mt(px(4.))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgba(palette.text_primary))
                                    .child(
                                        t!(
                                            "tools.give.fullCommand",
                                            range = VERSION_OPTIONS[self.give_version].range
                                        )
                                        .to_string(),
                                    ),
                            )
                            .child(
                                div()
                                    .id("give-copy-command")
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .h(px(26.))
                                    .px(px(8.))
                                    .rounded(px(radius::SM))
                                    .border_1()
                                    .border_color(rgba(palette.border_default))
                                    .cursor_pointer()
                                    .text_size(px(12.))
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
                                    .child(Icon::new(IconName::Copy).size(px(13.)))
                                    .child(t!("common.action.copy").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .px(px(12.))
                            .py(px(10.))
                            .rounded(px(radius::SM))
                            .bg(rgba(0x00000059))
                            .font_family("Consolas")
                            .text_size(px(12.))
                            .line_height(relative(1.6))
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
                    .child(if !self.give_attributes.is_empty() {
                        hint(t!("tools.give.attributeHint").to_string(), &palette)
                    } else {
                        div().into_any_element()
                    })
                    .into_any_element(),
            );
        } else {
            sections.push(
                div()
                    .text_size(px(12.))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("tools.give.selectItemFirst").to_string())
                    .into_any_element(),
            );
        }

        div()
            .flex()
            .flex_col()
            .child(row(vec![
                label(t!("tools.give.version").to_string()),
                div().w(px(230.)).child(version_select).into_any_element(),
            ]))
            .children(sections)
            .into_any_element()
    }
}

fn hint(text: String, palette: &Palette) -> AnyElement {
    div()
        .text_size(px(11.))
        .line_height(relative(1.5))
        .text_color(rgba(palette.text_tertiary))
        .child(text)
        .into_any_element()
}
