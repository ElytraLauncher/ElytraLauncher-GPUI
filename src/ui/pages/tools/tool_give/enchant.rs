use super::*;

impl Shell {
    pub(super) fn give_enchant_section(&self, version: &str, cx: &mut Context<Self>) -> AnyElement {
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
                            .min_w(px(size::FIELD_MIN_W))
                            .max_w(px(size::FIELD_MAX_W))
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
            enchant_section =
                enchant_section.child(div().flex().flex_wrap().gap(px(spacing::N6)).children(tags));
        }
        enchant_section.into_any_element()
    }
}
