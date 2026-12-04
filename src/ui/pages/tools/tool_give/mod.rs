//! 工具箱：物品 NBT 生成面板（对照 Tauri GiveGeneratorTool）。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::input::Textarea;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{AuxColorTarget, Shell};
use crate::mc::give::{
    AttributeInput, EnchantInput, ItemMods, attribute_name, build_give_command, build_trade_item,
    check_fragment, enchant_name, filtered_attributes, filtered_enchantments, hex_to_section_x,
    is_modern, localized, max_version,
};
use crate::mc::give_data::{GIVE_ITEMS, VERSION_OPTIONS};
use crate::mc::{firework, potion};
use crate::ui::components::color::color_swatch;
use crate::ui::components::color_picker::color_picker_popup;
use crate::ui::components::controls;
use crate::ui::components::output::{OutputBlock, copy_button, output_block};
use crate::ui::ds::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, button as ui_button, icon_action,
};
use crate::ui::ds::combobox::{Combobox, ComboboxOption};
use crate::ui::ds::divider::Divider;
use crate::ui::ds::field::{FieldRow, field_row, number_input};
use crate::ui::ds::state::empty_hint;
use crate::ui::ds::surface::{Surface, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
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

impl Shell {}

mod attributes;
mod color_section;
mod editor;
mod enchant;
mod firework_editor;
mod helpers;
mod panel;
mod potion_editor;
