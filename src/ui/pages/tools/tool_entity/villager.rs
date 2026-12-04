use super::*;

const ERA_MIN_W: f32 = 150.0;
const PROFESSION_MAX_W: f32 = 180.0;
const TYPE_MIN_W: f32 = 90.0;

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
                            .min_w(px(ERA_MIN_W))
                            .max_w(px(size::FIELD_MAX_W_MD))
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
                                    .min_w(px(size::FIELD_MIN_W_SM))
                                    .max_w(px(PROFESSION_MAX_W))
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
                                    .min_w(px(TYPE_MIN_W))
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

            let trade_rows = self.entity_trade_rows(cx);
            let trade_form = self.entity_trade_form(cx);
            villager_section = villager_section
                .child(Divider::horizontal())
                .child(
                    Text::new(t!("tools.trade.title").to_string())
                        .size(TextSize::Base)
                        .weight(FontWeight::SEMIBOLD)
                        .tone(TextTone::Primary)
                        .mb(px(spacing::N2)),
                )
                .child(trade_rows)
                .child(trade_form);
            sections.push(villager_section.into_any_element());
        }

        sections.pop().unwrap_or_else(|| div().into_any_element())
    }
}
