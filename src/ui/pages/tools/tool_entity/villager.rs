use super::*;

impl Shell {
    pub(super) fn entity_villager_section(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(entry) = self.entity_entry() else {
            return div().into_any_element();
        };
        let mut sections: Vec<AnyElement> = Vec::new();
        if entry.id == "villager" {
            let era_current = if self.tools.entity_era_modern {
                t!("tools.entity.eraModern").to_string()
            } else {
                t!("tools.entity.eraPre").to_string()
            };
            let era_select = controls::select_field(
                self,
                "entity-era",
                era_current,
                vec![
                    (
                        "modern".to_string(),
                        t!("tools.entity.eraModern").to_string(),
                    ),
                    ("pre".to_string(), t!("tools.entity.eraPre").to_string()),
                ],
                std::rc::Rc::new(|index, this, cx| {
                    this.tools.entity_era_modern = index == 0;
                    cx.notify();
                }),
                cx,
            );
            let mut villager_section = div()
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .mb(px(spacing::N12))
                .child(Divider::horizontal())
                .child(
                    Text::new(t!("tools.entity.villager").to_string())
                        .size(TextSize::Base)
                        .weight(FontWeight::SEMIBOLD)
                        .tone(TextTone::Primary)
                        .mb(px(spacing::N2)),
                )
                .child(field_row(
                    self,
                    FieldRow::tool(
                        t!("tools.entity.era").to_string(),
                        div()
                            .flex_1()
                            .min_w(px(150.))
                            .max_w(px(260.))
                            .child(era_select)
                            .into_any_element(),
                    )
                    .label_width(56.),
                ));
            if self.tools.entity_era_modern {
                let profession_current = self
                    .tools
                    .entity_profession
                    .and_then(|index| VILLAGER_PROFESSIONS.get(index))
                    .map(|entry| villager_profession_name(entry.id))
                    .unwrap_or_else(|| "—".to_string());
                let profession_select = controls::select_field(
                    self,
                    "entity-profession",
                    profession_current,
                    VILLAGER_PROFESSIONS
                        .iter()
                        .map(|entry| (entry.id.to_string(), villager_profession_name(entry.id)))
                        .collect(),
                    std::rc::Rc::new(|index, this, cx| {
                        this.tools.entity_profession = Some(index);
                        cx.notify();
                    }),
                    cx,
                );
                let type_current = self
                    .tools
                    .entity_vtype
                    .and_then(|index| VILLAGER_TYPES.get(index))
                    .map(|entry| villager_type_name(entry.id))
                    .unwrap_or_else(|| "—".to_string());
                let type_select = controls::select_field(
                    self,
                    "entity-vtype",
                    type_current,
                    VILLAGER_TYPES
                        .iter()
                        .map(|entry| (entry.id.to_string(), villager_type_name(entry.id)))
                        .collect(),
                    std::rc::Rc::new(|index, this, cx| {
                        this.tools.entity_vtype = Some(index);
                        cx.notify();
                    }),
                    cx,
                );
                villager_section = villager_section.child(field_row(
                    self,
                    FieldRow::tool(
                        t!("tools.entity.profession").to_string(),
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(120.))
                                    .max_w(px(180.))
                                    .child(profession_select)
                                    .into_any_element(),
                            )
                            .child(
                                Text::new(t!("tools.entity.type").to_string())
                                    .size(TextSize::Base)
                                    .tone(TextTone::Secondary)
                                    .into_any_element(),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(90.))
                                    .child(type_select)
                                    .into_any_element(),
                            )
                            .child(
                                Text::new(t!("tools.entity.level").to_string())
                                    .size(TextSize::Base)
                                    .tone(TextTone::Secondary)
                                    .into_any_element(),
                            )
                            .child(number_input(self, &self.tools.entity_level, 64.))
                            .into_any_element(),
                    )
                    .label_width(56.),
                ));
            }

            // 交易列表 + 添加行
            let trade_rows: Vec<AnyElement> = self
                .tools
                .entity_trades
                .iter()
                .enumerate()
                .map(|(index, trade)| {
                    page_container(format!("entity-trade-{index}"), cx)
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .px(px(spacing::N8))
                        .py(px(spacing::N4))
                        .rounded(px(radius::SM))
                        .child(
                            Text::new(format!(
                                "{} ×{}{} → {} ×{}",
                                trade.buy_id,
                                trade.buy_count,
                                if trade.buy_b_id.is_empty() {
                                    String::new()
                                } else {
                                    format!(" + {} ×{}", trade.buy_b_id, trade.buy_b_count)
                                },
                                trade.sell_id,
                                trade.sell_count
                            ))
                            .size(TextSize::Sm)
                            .tone(TextTone::Secondary),
                        )
                        .child(div().flex_1())
                        .child(
                            icon_action(
                                self,
                                SharedString::from(format!("entity-trade-del-{index}")),
                                IconName::X,
                                IconActionTone::Danger,
                                size::ICON_BOX,
                                cx,
                            )
                            .tip(t!("common.action.delete"))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.tools.entity_trades.remove(index);
                                    cx.notify();
                                },
                            )),
                        )
                        .into_any_element()
                })
                .collect();
            let add_trade = action_button(
                "entity-trade-add",
                Some(IconName::Plus),
                t!("tools.entity.addTrade").to_string(),
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                let buy_id = this.tools.entity_buy.read(cx).value().trim().to_string();
                let sell_id = this.tools.entity_sell.read(cx).value().trim().to_string();
                if buy_id.is_empty() || sell_id.is_empty() {
                    return;
                }
                let buy_count = this
                    .tools
                    .entity_buy_count
                    .read(cx)
                    .value()
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(1);
                let buy_b_id = this.tools.entity_buy_b.read(cx).value().trim().to_string();
                let buy_b_count = this
                    .tools
                    .entity_buy_b_count
                    .read(cx)
                    .value()
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(1);
                let sell_count = this
                    .tools
                    .entity_sell_count
                    .read(cx)
                    .value()
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(1);
                let max_uses = this
                    .tools
                    .entity_max_uses
                    .read(cx)
                    .value()
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(8);
                this.tools.entity_trades.push(VillagerTrade {
                    buy_id,
                    buy_count,
                    buy_b_id,
                    buy_b_count,
                    sell_id,
                    sell_count,
                    max_uses,
                    reward_exp: this.tools.entity_reward_exp,
                });
                this.tools
                    .entity_buy
                    .update(cx, |state, cx| state.set_value("", window, cx));
                this.tools
                    .entity_buy_b
                    .update(cx, |state, cx| state.set_value("", window, cx));
                this.tools
                    .entity_sell
                    .update(cx, |state, cx| state.set_value("", window, cx));
                cx.notify();
            }));
            let reward_toggle = controls::check_toggle(
                self,
                SharedString::from("entity-reward"),
                self.tools.entity_reward_exp,
                t!("tools.entity.rewardExp").to_string(),
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.tools.entity_reward_exp = !this.tools.entity_reward_exp;
                cx.notify();
            }));
            villager_section = villager_section
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N4))
                        .children(trade_rows),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .mb(px(spacing::N8))
                        .flex_wrap()
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(90.))
                                .child(Input::new(&self.tools.entity_buy).h(px(30.))),
                        )
                        .child(number_input(self, &self.tools.entity_buy_count, 56.))
                        .child(
                            Text::new("+".to_string())
                                .size(TextSize::Sm)
                                .tone(TextTone::Tertiary),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(90.))
                                .child(Input::new(&self.tools.entity_buy_b).h(px(size::INPUT_H))),
                        )
                        .child(number_input(self, &self.tools.entity_buy_b_count, 56.))
                        .child(
                            Text::new("→".to_string())
                                .size(TextSize::Sm)
                                .tone(TextTone::Tertiary),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(90.))
                                .child(Input::new(&self.tools.entity_sell).h(px(30.))),
                        )
                        .child(number_input(self, &self.tools.entity_sell_count, 56.))
                        .child(number_input(self, &self.tools.entity_max_uses, 56.))
                        .child(reward_toggle)
                        .child(add_trade),
                );
            sections.push(villager_section.into_any_element());
        }

        sections.pop().unwrap_or_else(|| div().into_any_element())
    }
}
