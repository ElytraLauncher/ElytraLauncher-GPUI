use super::*;

impl Shell {
    pub(super) fn give_attribute_section(
        &self,
        version: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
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
            attr_section =
                attr_section.child(div().flex().flex_wrap().gap(px(spacing::N6)).children(tags));
        }
        attr_section.into_any_element()
    }
}
