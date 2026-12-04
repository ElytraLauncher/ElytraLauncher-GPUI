use super::villager_list::trade_item_name;
use super::*;

use crate::mc::villager_trades::{PresetItem, TradePreset, VILLAGER_TRADE_PRESETS, presets_for};
use crate::ui::ds::input::{InputState, TextareaState};

const FORM_MIN_W: f32 = 220.0;
const FIELD_LABEL_MIN_W: f32 = 72.0;
const FIELD_MAX_W: f32 = 280.0;
const PRESET_MIN_W: f32 = 220.0;
const PRESET_MAX_W: f32 = 520.0;

fn preset_side(items: &[PresetItem]) -> String {
    items
        .iter()
        .map(|(id, count)| format!("{count}×{}", trade_item_name(id)))
        .collect::<Vec<_>>()
        .join(" + ")
}

fn preset_label(preset: &TradePreset) -> String {
    format!(
        "[Lv{}] {} → {}",
        preset.level,
        preset_side(preset.want),
        preset_side(preset.get)
    )
}

impl Shell {
    fn trade_nbt_field(&self, label: String, input: &Entity<TextareaState>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N4))
            .flex_1()
            .min_w(px(FORM_MIN_W))
            .child(Text::new(label).size(TextSize::Xs).tone(TextTone::Tertiary))
            .child(Textarea::new(input))
            .into_any_element()
    }

    fn trade_nbt_panel(&self, index: usize) -> AnyElement {
        let draft = &self.tools.entity_trade_nbt[index];
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N6))
            .w_full()
            .min_w(px(0.))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(spacing::N8))
                    .child(
                        self.trade_nbt_field(
                            t!("tools.trade.nbtModern").to_string(),
                            &draft.modern,
                        ),
                    )
                    .child(
                        self.trade_nbt_field(
                            t!("tools.trade.nbtLegacy").to_string(),
                            &draft.legacy,
                        ),
                    ),
            )
            .child(
                Text::new(t!("tools.trade.nbtHint").to_string())
                    .size(TextSize::Xs)
                    .tone(TextTone::Tertiary),
            )
            .into_any_element()
    }

    fn trade_slot_row(
        &self,
        index: usize,
        label: String,
        input: &Entity<InputState>,
        count: &Entity<InputState>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = self.tools.entity_trade_nbt_open == Some(index);
        let nbt = action_button(
            SharedString::from(format!("entity-trade-nbt-{index}")),
            Some(IconName::SlidersHorizontal),
            t!("tools.trade.nbt").to_string(),
            ButtonTone::Secondary,
            ButtonSize::Sm,
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.tools.entity_trade_nbt_open = if this.tools.entity_trade_nbt_open == Some(index) {
                None
            } else {
                Some(index)
            };
            cx.notify();
        }));
        let mut row = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .flex_wrap()
            .child(
                Text::new(label)
                    .size(TextSize::Sm)
                    .tone(TextTone::Secondary)
                    .flex_none()
                    .min_w(px(FIELD_LABEL_MIN_W)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(size::FIELD_MIN_W_SM))
                    .max_w(px(FIELD_MAX_W))
                    .child(Input::new(input).h(px(size::INPUT_H))),
            )
            .child(
                Text::new("×".to_string())
                    .size(TextSize::Sm)
                    .tone(TextTone::Tertiary),
            )
            .child(number_input(self, count, 56.))
            .child(nbt);
        if open {
            row = row.child(self.trade_nbt_panel(index));
        }
        row.into_any_element()
    }

    pub(super) fn entity_trade_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let profession = self
            .tools
            .entity_profession
            .and_then(|index| VILLAGER_PROFESSIONS.get(index))
            .map(|entry| entry.id)
            .unwrap_or("none");
        let level = self
            .tools
            .entity_level
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(2);
        let preset_indices: Vec<usize> = presets_for(profession, level)
            .map(|(index, _)| index)
            .collect();
        let preset_options: Vec<(String, String)> = presets_for(profession, level)
            .map(|(index, preset)| (index.to_string(), preset_label(preset)))
            .collect();
        let selected_preset = self
            .tools
            .entity_trade_preset
            .filter(|index| preset_indices.contains(index));
        let preset_label = selected_preset
            .and_then(|index| VILLAGER_TRADE_PRESETS.get(index))
            .map(preset_label)
            .unwrap_or_else(|| t!("tools.trade.presetPlaceholder").to_string());
        let preset_callback = {
            let preset_indices = preset_indices.clone();
            std::rc::Rc::new(
                move |index: usize, this: &mut Shell, cx: &mut Context<Shell>| {
                    if let Some(&preset) = preset_indices.get(index) {
                        this.tools.entity_trade_preset = Some(preset);
                    }
                    cx.notify();
                },
            )
        };
        let preset_select = controls::select_field(
            self,
            "entity-trade-preset",
            preset_label,
            preset_options,
            preset_callback,
            cx,
        );
        let apply_preset = action_button(
            "entity-trade-preset-apply",
            Some(IconName::Check),
            t!("tools.trade.applyPreset").to_string(),
            ButtonTone::Secondary,
            ButtonSize::Sm,
            selected_preset.is_none(),
            cx,
        )
        .on_click(cx.listener(|this, _, window, cx| {
            if let Some(index) = this.tools.entity_trade_preset {
                this.apply_trade_preset(index, window, cx);
            }
        }));
        let preset_row = if preset_indices.is_empty() {
            empty_hint(self, t!("tools.trade.noPresets").to_string())
        } else {
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .flex_wrap()
                .child(
                    Text::new(t!("tools.trade.vanilla").to_string())
                        .size(TextSize::Sm)
                        .tone(TextTone::Secondary)
                        .flex_none()
                        .min_w(px(FIELD_LABEL_MIN_W)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(PRESET_MIN_W))
                        .max_w(px(PRESET_MAX_W))
                        .child(preset_select),
                )
                .child(apply_preset)
                .into_any_element()
        };

        let edit_index = self.tools.entity_trade_edit;
        let buy = self.trade_slot_row(
            0,
            t!("tools.trade.buy").to_string(),
            &self.tools.entity_buy,
            &self.tools.entity_buy_count,
            cx,
        );
        let buy_b = self.trade_slot_row(
            1,
            t!("tools.trade.buyB").to_string(),
            &self.tools.entity_buy_b,
            &self.tools.entity_buy_b_count,
            cx,
        );
        let sell = self.trade_slot_row(
            2,
            t!("tools.trade.sell").to_string(),
            &self.tools.entity_sell,
            &self.tools.entity_sell_count,
            cx,
        );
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
        let add = action_button(
            "entity-trade-add",
            Some(if edit_index.is_some() {
                IconName::Check
            } else {
                IconName::Plus
            }),
            if edit_index.is_some() {
                t!("tools.trade.save").to_string()
            } else {
                t!("tools.entity.addTrade").to_string()
            },
            ButtonTone::Primary,
            ButtonSize::Sm,
            false,
            cx,
        )
        .on_click(cx.listener(|this, _, window, cx| this.submit_trade(window, cx)));
        let cancel = edit_index.is_some().then(|| {
            action_button(
                "entity-trade-cancel-edit",
                None,
                t!("common.action.cancel").to_string(),
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .on_click(cx.listener(|this, _, window, cx| this.reset_trade_form(window, cx)))
        });
        let submit_row = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .flex_wrap()
            .child(
                Text::new(t!("tools.trade.maxUses").to_string())
                    .size(TextSize::Sm)
                    .tone(TextTone::Secondary),
            )
            .child(number_input(self, &self.tools.entity_max_uses, 64.))
            .child(reward_toggle)
            .child(add)
            .children(cancel)
            .children(edit_index.map(|_| {
                Text::new(t!("tools.trade.editing").to_string())
                    .size(TextSize::Xs)
                    .tone(TextTone::Brand)
                    .into_any_element()
            }));

        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .w_full()
            .min_w(px(0.))
            .child(preset_row)
            .child(buy)
            .child(buy_b)
            .child(sell)
            .child(submit_row)
            .into_any_element()
    }
}
