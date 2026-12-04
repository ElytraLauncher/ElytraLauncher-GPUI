//! 村民交易草稿：三个物品槽的自定义 NBT 输入。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::mc::nbt::TradeItemNbt;
use crate::ui::ds::input::TextareaState;

pub(crate) struct TradeNbtDraft {
    pub(crate) modern: Entity<TextareaState>,
    pub(crate) legacy: Entity<TextareaState>,
}

impl TradeNbtDraft {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        let modern = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 6)
                .placeholder(t!("tools.trade.nbtModernPlaceholder").to_string())
        });
        let legacy = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 6)
                .placeholder(t!("tools.trade.nbtLegacyPlaceholder").to_string())
        });
        Self { modern, legacy }
    }

    pub(crate) fn set(&self, nbt: &TradeItemNbt, window: &mut Window, cx: &mut Context<Shell>) {
        self.modern.update(cx, |state, cx| {
            state.set_value(nbt.modern.clone(), window, cx);
        });
        self.legacy.update(cx, |state, cx| {
            state.set_value(nbt.legacy.clone(), window, cx);
        });
    }

    pub(crate) fn clear(&self, window: &mut Window, cx: &mut Context<Shell>) {
        self.set(&TradeItemNbt::default(), window, cx);
    }

    pub(crate) fn read(&self, cx: &Context<Shell>) -> TradeItemNbt {
        TradeItemNbt {
            modern: self.modern.read(cx).value().to_string(),
            legacy: self.legacy.read(cx).value().to_string(),
        }
    }
}
