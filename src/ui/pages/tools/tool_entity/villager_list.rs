use super::*;

use crate::mc::give::localized;
use crate::mc::give_data::GIVE_ITEMS;
use crate::mc::nbt::{TradeItemNbt, VillagerTrade};
use crate::mc::villager_trades::VILLAGER_TRADE_PRESETS;
use crate::ui::ds::input::InputState;

fn set_input(
    input: &Entity<InputState>,
    value: &str,
    window: &mut Window,
    cx: &mut Context<Shell>,
) {
    input.update(cx, |state, cx| {
        state.set_value(value.to_string(), window, cx);
    });
}

pub(super) fn trade_item_name(id: &str) -> String {
    GIVE_ITEMS
        .iter()
        .find(|item| item.id == id)
        .map(|item| localized(item.name, item.name_en).to_string())
        .unwrap_or_else(|| id.to_string())
}

impl Shell {
    pub(super) fn entity_trade_rows(&self, cx: &mut Context<Self>) -> AnyElement {
        let rows: Vec<AnyElement> = self
            .tools
            .entity_trades
            .iter()
            .enumerate()
            .map(|(index, trade)| {
                let mut summary = format!(
                    "{} ×{}{} → {} ×{}",
                    trade_item_name(&trade.buy_id),
                    trade.buy_count,
                    if trade.buy_b_id.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " + {} ×{}",
                            trade_item_name(&trade.buy_b_id),
                            trade.buy_b_count
                        )
                    },
                    trade_item_name(&trade.sell_id),
                    trade.sell_count
                );
                if !trade.buy_nbt.is_empty()
                    || !trade.buy_b_nbt.is_empty()
                    || !trade.sell_nbt.is_empty()
                {
                    summary.push_str(&format!(" · {}", t!("tools.trade.nbt")));
                }
                page_container(format!("entity-trade-{index}"), cx)
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .px(px(spacing::N8))
                    .py(px(spacing::N4))
                    .rounded(px(radius::SM))
                    .child(
                        Text::new(summary)
                            .size(TextSize::Sm)
                            .tone(TextTone::Secondary)
                            .flex_1()
                            .min_w(px(0.))
                            .whitespace_normal(),
                    )
                    .child(
                        icon_action(
                            self,
                            SharedString::from(format!("entity-trade-edit-{index}")),
                            IconName::Pencil,
                            IconActionTone::Neutral,
                            size::ICON_BOX,
                            cx,
                        )
                        .tip(t!("common.action.edit"))
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.load_trade(index, window, cx);
                            },
                        )),
                    )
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
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.tools.entity_trades.remove(index);
                            if this.tools.entity_trade_edit == Some(index) {
                                this.tools.entity_trade_edit = None;
                                this.tools.entity_trade_nbt_open = None;
                            } else if let Some(edit) = this.tools.entity_trade_edit
                                && edit > index
                            {
                                this.tools.entity_trade_edit = Some(edit - 1);
                            }
                            cx.notify();
                        })),
                    )
                    .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N4))
            .children(rows)
            .into_any_element()
    }

    pub(super) fn load_trade(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(trade) = self.tools.entity_trades.get(index).cloned() else {
            return;
        };
        set_input(&self.tools.entity_buy, &trade.buy_id, window, cx);
        set_input(
            &self.tools.entity_buy_count,
            &trade.buy_count.to_string(),
            window,
            cx,
        );
        set_input(&self.tools.entity_buy_b, &trade.buy_b_id, window, cx);
        set_input(
            &self.tools.entity_buy_b_count,
            &trade.buy_b_count.to_string(),
            window,
            cx,
        );
        set_input(&self.tools.entity_sell, &trade.sell_id, window, cx);
        set_input(
            &self.tools.entity_sell_count,
            &trade.sell_count.to_string(),
            window,
            cx,
        );
        set_input(
            &self.tools.entity_max_uses,
            &trade.max_uses.to_string(),
            window,
            cx,
        );
        self.tools.entity_reward_exp = trade.reward_exp;
        self.tools.entity_trade_nbt[0].set(&trade.buy_nbt, window, cx);
        self.tools.entity_trade_nbt[1].set(&trade.buy_b_nbt, window, cx);
        self.tools.entity_trade_nbt[2].set(&trade.sell_nbt, window, cx);
        self.tools.entity_trade_edit = Some(index);
        self.tools.entity_trade_nbt_open = None;
        self.tools.entity_trade_preset = None;
        cx.notify();
    }

    pub(super) fn apply_trade_preset(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(preset) = VILLAGER_TRADE_PRESETS.get(index) else {
            return;
        };
        let buy = preset.want.first().copied().unwrap_or(("", 1));
        let buy_b = preset.want.get(1).copied().unwrap_or(("", 1));
        let sell = preset.get.first().copied().unwrap_or(("", 1));
        set_input(&self.tools.entity_buy, buy.0, window, cx);
        set_input(&self.tools.entity_buy_count, &buy.1.to_string(), window, cx);
        set_input(&self.tools.entity_buy_b, buy_b.0, window, cx);
        set_input(
            &self.tools.entity_buy_b_count,
            &buy_b.1.to_string(),
            window,
            cx,
        );
        set_input(&self.tools.entity_sell, sell.0, window, cx);
        set_input(
            &self.tools.entity_sell_count,
            &sell.1.to_string(),
            window,
            cx,
        );
        set_input(
            &self.tools.entity_max_uses,
            &preset.uses.unwrap_or(12).to_string(),
            window,
            cx,
        );
        for draft in &self.tools.entity_trade_nbt {
            draft.clear(window, cx);
        }
        self.tools.entity_trade_edit = None;
        self.tools.entity_trade_nbt_open = None;
        self.tools.entity_trade_preset = Some(index);
        cx.notify();
    }

    pub(super) fn submit_trade(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let buy_id = self.tools.entity_buy.read(cx).value().trim().to_string();
        let sell_id = self.tools.entity_sell.read(cx).value().trim().to_string();
        if buy_id.is_empty() || sell_id.is_empty() {
            self.show_toast(t!("tools.trade.itemRequired").to_string(), cx);
            return;
        }
        let nbt: [TradeItemNbt; 3] =
            std::array::from_fn(|index| self.tools.entity_trade_nbt[index].read(cx));
        for slot in &nbt {
            for raw in [&slot.modern, &slot.legacy] {
                if let Some(error) = check_fragment(raw) {
                    self.show_toast(error, cx);
                    return;
                }
            }
        }
        let count = |input: &Entity<InputState>| {
            input
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(1)
                .clamp(1, 64)
        };
        let trade = VillagerTrade {
            buy_id,
            buy_count: count(&self.tools.entity_buy_count),
            buy_nbt: nbt[0].clone(),
            buy_b_id: self.tools.entity_buy_b.read(cx).value().trim().to_string(),
            buy_b_count: count(&self.tools.entity_buy_b_count),
            buy_b_nbt: nbt[1].clone(),
            sell_id,
            sell_count: count(&self.tools.entity_sell_count),
            sell_nbt: nbt[2].clone(),
            max_uses: self
                .tools
                .entity_max_uses
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(8)
                .clamp(1, 9999),
            reward_exp: self.tools.entity_reward_exp,
        };
        if let Some(index) = self.tools.entity_trade_edit {
            if let Some(slot) = self.tools.entity_trades.get_mut(index) {
                *slot = trade;
            } else {
                self.tools.entity_trades.push(trade);
            }
        } else {
            self.tools.entity_trades.push(trade);
        }
        self.reset_trade_form(window, cx);
    }

    pub(super) fn reset_trade_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [
            &self.tools.entity_buy,
            &self.tools.entity_buy_b,
            &self.tools.entity_sell,
        ] {
            set_input(input, "", window, cx);
        }
        for input in [
            &self.tools.entity_buy_count,
            &self.tools.entity_buy_b_count,
            &self.tools.entity_sell_count,
        ] {
            set_input(input, "1", window, cx);
        }
        set_input(&self.tools.entity_max_uses, "8", window, cx);
        self.tools.entity_reward_exp = true;
        for draft in &self.tools.entity_trade_nbt {
            draft.clear(window, cx);
        }
        self.tools.entity_trade_edit = None;
        self.tools.entity_trade_nbt_open = None;
        self.tools.entity_trade_preset = None;
        cx.notify();
    }
}
