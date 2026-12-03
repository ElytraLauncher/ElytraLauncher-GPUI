//! 工具箱：生物 NBT 生成面板（对照 Tauri EntityNbtTool）。

use crate::ui::ds::icon::IconName;
use crate::ui::ds::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::mc::give::{check_fragment, localized, max_version};
use crate::mc::give_data::VERSION_OPTIONS;
use crate::mc::nbt::{
    EntityFlags, VillagerOptions, VillagerTrade, build_entity_command, build_entity_fragment,
    villager_profession_name, villager_type_name,
};
use crate::mc::nbt_data::{NamedEntry, SUMMON_ENTITIES, VILLAGER_PROFESSIONS, VILLAGER_TYPES};
use crate::ui::components::controls;
use crate::ui::components::output::{OutputBlock, output_block};
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::ds::combobox::{Combobox, ComboboxOption};
use crate::ui::ds::divider::Divider;
use crate::ui::ds::field::{FieldRow, field_row, number_input};
use crate::ui::ds::state::empty_hint;
use crate::ui::ds::surface::page_container;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::theme::*;

impl Shell {
    fn entity_entry(&self) -> Option<&'static NamedEntry> {
        self.tools
            .entity_id
            .and_then(|index| SUMMON_ENTITIES.get(index))
    }

    fn entity_flag_values(&self) -> EntityFlags {
        EntityFlags {
            no_ai: self.tools.entity_flags[0],
            invulnerable: self.tools.entity_flags[1],
            silent: self.tools.entity_flags[2],
            persist: self.tools.entity_flags[3],
            glowing: self.tools.entity_flags[4],
            no_gravity: self.tools.entity_flags[5],
        }
    }

    fn entity_villager_options(&self, cx: &Context<Self>) -> Option<VillagerOptions> {
        if self.entity_entry()?.id != "villager" {
            return None;
        }
        let profession = self
            .tools
            .entity_profession
            .and_then(|index| VILLAGER_PROFESSIONS.get(index))
            .map(|entry| entry.id.to_string())
            .unwrap_or_else(|| "none".to_string());
        let villager_type = self
            .tools
            .entity_vtype
            .and_then(|index| VILLAGER_TYPES.get(index))
            .map(|entry| entry.id.to_string())
            .unwrap_or_else(|| "plains".to_string());
        let level = self
            .tools
            .entity_level
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(2);
        Some(VillagerOptions {
            era_modern: self.tools.entity_era_modern,
            profession,
            villager_type,
            level,
            trades: self.tools.entity_trades.clone(),
        })
    }

    pub(crate) fn tool_entity_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let version = VERSION_OPTIONS[self.tools.entity_version].value;
        let max = max_version(version);

        let version_select = controls::select_field(
            self,
            "entity-version",
            VERSION_OPTIONS[self.tools.entity_version].label.to_string(),
            VERSION_OPTIONS
                .iter()
                .map(|option| (option.value.to_string(), option.label.to_string()))
                .collect(),
            std::rc::Rc::new(|index, this, cx| {
                this.tools.entity_version = index;
                cx.notify();
            }),
            cx,
        );

        let selected_entity = self.entity_entry().map(|entry| entry.id);
        let options: Vec<ComboboxOption> = SUMMON_ENTITIES
            .iter()
            .map(|entry| {
                ComboboxOption::new(entry.id, localized(entry.name, entry.name_en), entry.id)
            })
            .collect();
        let shell = cx.entity();
        let entity_picker = Combobox::new(
            "entity-item",
            &self.tools.entity_query,
            options,
            selected_entity.map(SharedString::from),
        )
        .empty_label(t!("tools.search.empty").to_string())
        .on_pick(move |value, _window, cx| {
            shell.update(cx, |this, cx| {
                if let Some(index) = SUMMON_ENTITIES
                    .iter()
                    .position(|entry| entry.id == value.as_ref())
                {
                    this.tools.entity_id = Some(index);
                }
                cx.notify();
            });
        });
        let entity_section = div()
            .mb(px(spacing::N8))
            .child(field_row(
                self,
                FieldRow::tool(
                    t!("tools.entity.entity").to_string(),
                    div()
                        .flex_1()
                        .max_w(px(360.))
                        .min_w(px(0.))
                        .child(entity_picker)
                        .into_any_element(),
                )
                .label_width(56.),
            ))
            .into_any_element();
        let mut sections: Vec<AnyElement> = vec![entity_section];

        if let Some(entry) = self.entity_entry() {
            // 通用 NBT
            let checkbox_labels = [
                ("tools.entity.noAi", 8.0),
                ("tools.entity.invulnerable", 8.0),
                ("tools.entity.silent", 8.0),
                ("tools.entity.persist", 8.0),
                ("tools.entity.glowing", 9.0),
                ("tools.entity.noGravity", 10.0),
            ];
            let mut checks: Vec<AnyElement> = Vec::new();
            for (index, (key, since)) in checkbox_labels.iter().enumerate() {
                if max < *since {
                    continue;
                }
                let toggle = controls::check_toggle(
                    self,
                    SharedString::from(format!("entity-flag-{index}")),
                    self.tools.entity_flags[index],
                    t!(*key).to_string(),
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.tools.entity_flags[index] = !this.tools.entity_flags[index];
                    cx.notify();
                }));
                checks.push(toggle.into_any_element());
            }
            sections.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .child(Divider::horizontal())
                    .child(
                        Text::new(t!("tools.entity.commonNbt").to_string())
                            .size(TextSize::Base)
                            .weight(FontWeight::SEMIBOLD)
                            .tone(TextTone::Primary)
                            .mb(px(spacing::N2)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(spacing::N12))
                            .children(checks),
                    )
                    .child(if max < 8.0 {
                        empty_hint(self, t!("tools.entity.oldVersionHint").to_string())
                    } else {
                        div().into_any_element()
                    })
                    .into_any_element(),
            );
            sections.push(field_row(
                self,
                FieldRow::tool(
                    t!("tools.entity.customName").to_string(),
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(controls::text_field(self, &self.tools.entity_name))
                        .into_any_element(),
                )
                .label_width(56.),
            ));
            sections.push(field_row(
                self,
                FieldRow::tool(
                    t!("tools.entity.health").to_string(),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .child(number_input(self, &self.tools.entity_health, 64.))
                        .child(empty_hint(self, t!("tools.entity.healthHint").to_string()))
                        .into_any_element(),
                )
                .label_width(56.),
            ));

            // 村民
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
                villager_section =
                    villager_section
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
                                .child(div().flex_1().min_w(px(90.)).child(
                                    Input::new(&self.tools.entity_buy_b).h(px(size::INPUT_H)),
                                ))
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

            // 附加 NBT
            sections.push(
                div()
                    .flex()
                    .items_start()
                    .gap(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.entity.extraNbt").to_string())
                            .flex_none()
                            .min_w(px(56.))
                            .flex_none()
                            .whitespace_nowrap()
                            .size(TextSize::Base)
                            .tone(TextTone::Secondary),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Textarea::new(&self.tools.entity_extra)),
                    )
                    .into_any_element(),
            );

            // 输出
            let flags = self.entity_flag_values();
            let villager = self.entity_villager_options(cx);
            let custom_name = self.tools.entity_name.read(cx).value().to_string();
            let health = self
                .tools
                .entity_health
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(0);
            let extra = self.tools.entity_extra.read(cx).value().to_string();
            let fragment = build_entity_fragment(
                version,
                entry.id,
                flags,
                &custom_name,
                health,
                villager.as_ref(),
                &extra,
            );
            let command = build_entity_command(
                version,
                entry.id,
                flags,
                &custom_name,
                health,
                villager.as_ref(),
                &extra,
            );
            let raw_error = if extra.trim().is_empty() {
                None
            } else {
                check_fragment(&extra)
            };
            sections.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .child(output_block(
                        self,
                        OutputBlock::new(
                            t!("tools.entity.nbtFragment").to_string(),
                            fragment,
                            t!("tools.entity.emptyFragment").to_string(),
                        )
                        .copy(
                            "entity-copy-fragment",
                            Some(t!("tools.entity.nbtCopied").to_string()),
                        )
                        .overlay(),
                        cx,
                    ))
                    .child(if let Some(error) = raw_error {
                        Text::new(error)
                            .size(TextSize::Sm)
                            .tone(TextTone::Danger)
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .child(output_block(
                        self,
                        OutputBlock::new(
                            t!("tools.entity.fullCommand").to_string(),
                            command,
                            t!("tools.entity.outputEmpty").to_string(),
                        )
                        .copy(
                            "entity-copy-command",
                            Some(t!("tools.entity.commandCopied").to_string()),
                        )
                        .overlay()
                        .no_separator(),
                        cx,
                    ))
                    .into_any_element(),
            );
        } else {
            sections.push(empty_hint(self, t!("tools.entity.selectFirst").to_string()));
        }

        div()
            .flex()
            .flex_col()
            .child(field_row(
                self,
                FieldRow::tool(
                    t!("tools.entity.version").to_string(),
                    div()
                        .flex_1()
                        .min_w(px(180.))
                        .max_w(px(280.))
                        .child(version_select)
                        .into_any_element(),
                )
                .label_width(56.),
            ))
            .children(sections)
            .into_any_element()
    }
}
