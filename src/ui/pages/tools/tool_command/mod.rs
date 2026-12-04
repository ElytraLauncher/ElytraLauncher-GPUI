//! 工具箱：指令生成器面板（对照 Tauri CommandGeneratorTool）。

use crate::ui::ds::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::mc::command::{self, COMMANDS, CommandDef, CommandField, FieldKind, build};
use crate::mc::give::{enchant_name, localized};
use crate::mc::give_data::{ENCHANTMENTS, GIVE_ITEMS};
use crate::mc::target;
use crate::ui::components::controls;
use crate::ui::components::output::{OutputBlock, output_block};
use crate::ui::ds::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::ds::combobox::{Combobox, ComboboxOption};
use crate::ui::ds::field::{FieldRow, field_row, number_input};
use crate::ui::ds::icon::IconName;
use crate::ui::ds::segmented::{SegmentedControl, SegmentedItem, SegmentedStyle, segmented};
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

impl Shell {}

mod helpers;
mod panel;
mod search;
mod target_field;
