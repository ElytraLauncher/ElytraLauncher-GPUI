use super::helpers::*;
use super::*;

const LABEL_MIN_W: f32 = 64.0;
const VERSION_MAX_W: f32 = 280.0;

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
                        .max_w(px(size::FIELD_MAX_W_XL))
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
                            .flex_none()
                            .min_w(px(LABEL_MIN_W))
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

            sections.push(self.give_enchant_section(version, cx));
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
                                .min_w(px(size::FIELD_MIN_W))
                                .max_w(px(size::FIELD_MAX_W))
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

            sections.push(self.give_attribute_section(version, cx));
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
                                    .min_w(px(LABEL_MIN_W))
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
                        .min_w(px(size::FIELD_MIN_W_MD))
                        .max_w(px(VERSION_MAX_W))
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
