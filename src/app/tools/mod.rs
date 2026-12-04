use super::*;

use crate::app::shell::popups::place_popup;
use crate::mc::give::{enchant_name, hex_to_section_x, localized};
use crate::mc::{command, give_data, nbt, nbt_data};
use crate::ui::components::color_picker::AuxColorPicker;

/// 地图类页签下标；与 `src/ui/pages/tools` 的 `TOOLS` 顺序一致。
pub(crate) const SEEDMAP_TAB: usize = 6;
pub(crate) const WORLD_MAP_TAB: usize = 7;

/// 占位文案没有布局宽度信息，按字符显示宽度做保守换行/截断。
fn placeholder_units(ch: char) -> usize {
    if ch.is_ascii() { 1 } else { 2 }
}

fn fit_input_placeholder(text: String) -> String {
    const MAX_UNITS: usize = 64;
    let mut used = 0;
    let mut fitted = String::new();
    for ch in text.chars() {
        let width = placeholder_units(ch);
        if used + width > MAX_UNITS {
            fitted.push('…');
            break;
        }
        fitted.push(ch);
        used += width;
    }
    fitted
}

fn wrap_textarea_placeholder(text: String) -> String {
    const MAX_UNITS: usize = 72;
    let mut out = String::new();
    let mut line_units = 0;
    for ch in text.chars() {
        if ch == '\n' {
            out.push(ch);
            line_units = 0;
            continue;
        }
        out.push(ch);
        line_units += placeholder_units(ch);
        if ch == '；'
            || ch == ';'
            || (line_units >= MAX_UNITS && matches!(ch, '，' | '。' | ' ' | '/' | '）'))
        {
            out.push('\n');
            line_units = 0;
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AuxColorTarget {
    MotdColor,
    MotdGradFrom,
    MotdGradTo,
    GiveColor,
}

/// 工具箱：物品、实体、指令、MOTD、下载与种子面板状态。
pub(crate) struct ToolsState {
    pub(crate) tab: usize,
    pub(crate) prev: Option<usize>,
    pub(crate) transition_gen: u64,
    pub(crate) give_version: usize,
    pub(crate) give_item: Option<usize>,
    pub(crate) give_item_query: Entity<InputState>,
    pub(crate) give_name: Entity<InputState>,
    pub(crate) give_lore: Entity<TextareaState>,
    pub(crate) give_color: String,
    pub(crate) give_hex: Entity<InputState>,
    pub(crate) give_unbreakable: bool,
    pub(crate) give_hide_tooltip: bool,
    pub(crate) give_enchant_id: Option<String>,
    pub(crate) give_enchant_level: Entity<InputState>,
    pub(crate) give_enchantments: Vec<(String, u32)>,
    pub(crate) give_attribute_id: Option<String>,
    pub(crate) give_attribute_amount: Entity<InputState>,
    pub(crate) give_attributes: Vec<(String, f32)>,
    pub(crate) give_raw_modern: Entity<TextareaState>,
    pub(crate) give_raw_legacy: Entity<TextareaState>,
    pub(crate) entity_version: usize,
    pub(crate) entity_id: Option<usize>,
    pub(crate) entity_query: Entity<InputState>,
    pub(crate) entity_flags: [bool; 6],
    pub(crate) entity_name: Entity<InputState>,
    pub(crate) entity_health: Entity<InputState>,
    pub(crate) entity_era_modern: bool,
    pub(crate) entity_profession: Option<usize>,
    pub(crate) entity_vtype: Option<usize>,
    pub(crate) entity_level: Entity<InputState>,
    pub(crate) entity_trades: Vec<nbt::VillagerTrade>,
    pub(crate) entity_buy: Entity<InputState>,
    pub(crate) entity_buy_count: Entity<InputState>,
    pub(crate) entity_sell: Entity<InputState>,
    pub(crate) entity_sell_count: Entity<InputState>,
    pub(crate) entity_max_uses: Entity<InputState>,
    pub(crate) entity_reward_exp: bool,
    pub(crate) entity_extra: Entity<TextareaState>,
    pub(crate) command_active: usize,
    pub(crate) command_inputs: HashMap<String, Entity<InputState>>,
    pub(crate) command_areas: HashMap<String, Entity<TextareaState>>,
    pub(crate) command_selects: HashMap<String, String>,
    pub(crate) command_checks: HashMap<String, bool>,
    pub(crate) tool_status_input: Entity<InputState>,
    pub(crate) tool_status_edition: String,
    pub(crate) motd_input: Entity<TextareaState>,
    pub(crate) motd_text: String,
    pub(crate) motd_grad_from: u32,
    pub(crate) motd_grad_to: u32,
    pub(crate) motd_custom_color: u32,
    pub(crate) aux_picker: Entity<AuxColorPicker>,
    pub(crate) aux_picker_target: Option<AuxColorTarget>,
    pub(crate) aux_picker_root: Rc<std::cell::Cell<Bounds<Pixels>>>,
    pub(crate) aux_picker_pos: Point<Pixels>,
    pub(crate) tool_dl_urls_input: Entity<TextareaState>,
    pub(crate) tool_dl_dir_input: Entity<InputState>,
    pub(crate) tool_dl_max_files: u32,
    pub(crate) tool_dl_files_input: Entity<InputState>,
    pub(crate) tool_dl_segments_input: Entity<InputState>,
    pub(crate) tool_dl_segments: u32,
    pub(crate) tool_seed_input: Entity<InputState>,
    /// 皮肤绘画器色板弹层是否展开。
    pub(crate) paint_palette_open: bool,
}

fn initial_tab() -> usize {
    match std::env::var("ELY_TOOL").as_deref() {
        Ok("status") => 0,
        Ok("motd") => 1,
        Ok("give") => 2,
        Ok("entity") => 3,
        Ok("command") => 4,
        Ok("skinpaint") => 5,
        Ok("seedmap") => 6,
        Ok("worldpreview") => 7,
        Ok("download") => 8,
        _ => 0,
    }
}

impl ToolsState {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        let mut command_inputs: HashMap<String, Entity<InputState>> = HashMap::new();
        let mut command_areas: HashMap<String, Entity<TextareaState>> = HashMap::new();
        let mut command_selects: HashMap<String, String> = HashMap::new();
        let mut command_checks: HashMap<String, bool> = HashMap::new();
        for def in command::COMMANDS {
            for field in def.fields {
                let key = format!("{}:{}", def.id, field.key);
                let placeholder = command::field_placeholder(def.id, field.key)
                    .map(|key| t!(key).to_string())
                    .unwrap_or_default();
                match field.kind {
                    command::FieldKind::Text | command::FieldKind::Num => {
                        command_inputs.insert(
                            key,
                            cx.new(|cx| {
                                InputState::new(window, cx)
                                    .default_value(field.default.to_string())
                                    .placeholder(fit_input_placeholder(placeholder.clone()))
                            }),
                        );
                    }
                    command::FieldKind::Item => {
                        command_inputs.insert(
                            key,
                            cx.new(|cx| {
                                InputState::new(window, cx).placeholder(if placeholder.is_empty() {
                                    t!("tools.give.itemPlaceholder").to_string()
                                } else {
                                    placeholder.clone()
                                })
                            }),
                        );
                    }
                    command::FieldKind::Search | command::FieldKind::EnchantSearch => {
                        let default_label = match field.kind {
                            command::FieldKind::Search => field
                                .options
                                .and_then(|options| {
                                    options.iter().find(|entry| entry.id == field.default)
                                })
                                .map(|entry| command::option_label(def.id, entry))
                                .unwrap_or_default(),
                            _ if field.default.is_empty() => String::new(),
                            _ => enchant_name(field.default),
                        };
                        command_inputs.insert(
                            key.clone(),
                            cx.new(|cx| {
                                InputState::new(window, cx)
                                    .default_value(default_label)
                                    .placeholder(t!("tools.command.searchPlaceholder").to_string())
                            }),
                        );
                        command_selects.insert(key, field.default.to_string());
                    }
                    command::FieldKind::Textarea => {
                        command_areas.insert(
                            key,
                            cx.new(|cx| {
                                TextareaState::new(window, cx)
                                    .auto_grow(2, 8)
                                    .placeholder(wrap_textarea_placeholder(placeholder.clone()))
                            }),
                        );
                    }
                    command::FieldKind::Check => {
                        command_checks.insert(key, field.default == "true");
                    }
                    command::FieldKind::Target => {
                        command_selects.insert(key, field.default.to_string());
                    }
                }
            }
        }
        let entity_default_id = nbt_data::SUMMON_ENTITIES
            .iter()
            .position(|entry| entry.id == "zombie")
            .unwrap_or(0);
        let entity_default_label = nbt_data::SUMMON_ENTITIES
            .get(entity_default_id)
            .map(|entry| localized(entry.name, entry.name_en).to_string())
            .unwrap_or_default();
        let entity_query = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(entity_default_label)
                .placeholder(t!("tools.entity.entityPlaceholder").to_string())
        });
        let entity_name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.entity.customNamePlaceholder").to_string())
        });
        let entity_health = cx.new(|cx| InputState::new(window, cx).default_value("0"));
        let entity_level = cx.new(|cx| InputState::new(window, cx).default_value("2"));
        let entity_buy = cx.new(|cx| InputState::new(window, cx).placeholder("diamond"));
        let entity_buy_count = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let entity_sell = cx.new(|cx| InputState::new(window, cx).placeholder("emerald"));
        let entity_sell_count = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let entity_max_uses = cx.new(|cx| InputState::new(window, cx).default_value("8"));
        let entity_extra =
            cx.new(|cx| {
                TextareaState::new(window, cx).auto_grow(2, 8).placeholder(
                    wrap_textarea_placeholder(t!("tools.entity.extraPlaceholder").to_string()),
                )
            });
        let give_default_item = give_data::GIVE_ITEMS
            .iter()
            .position(|item| item.id == "stone")
            .unwrap_or(0);
        let give_default_label = give_data::GIVE_ITEMS
            .get(give_default_item)
            .map(|item| localized(item.name, item.name_en).to_string())
            .unwrap_or_default();
        let give_item_query = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(give_default_label)
                .placeholder(t!("tools.give.itemPlaceholder").to_string())
        });
        let give_name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.give.customNamePlaceholder").to_string())
        });
        let give_lore =
            cx.new(|cx| {
                TextareaState::new(window, cx).auto_grow(2, 8).placeholder(
                    wrap_textarea_placeholder(t!("tools.give.lorePlaceholder").to_string()),
                )
            });
        let give_hex = cx.new(|cx| InputState::new(window, cx).placeholder("#RRGGBB".to_string()));
        let give_enchant_level = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let give_attribute_amount = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let give_raw_modern =
            cx.new(|cx| {
                TextareaState::new(window, cx).auto_grow(2, 8).placeholder(
                    wrap_textarea_placeholder(t!("tools.give.rawPlaceholderModern").to_string()),
                )
            });
        let give_raw_legacy =
            cx.new(|cx| {
                TextareaState::new(window, cx).auto_grow(2, 8).placeholder(
                    wrap_textarea_placeholder(t!("tools.give.rawPlaceholderLegacy").to_string()),
                )
            });
        let tool_status_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.status.addressPlaceholder").to_string())
        });
        let initial_motd = std::env::var("ELY_MOTD").unwrap_or_default();
        let aux_picker = cx.new(|_| AuxColorPicker::new(0xFFAA00FF));
        let motd_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder(wrap_textarea_placeholder(
                    t!("tools.motd.placeholder").to_string(),
                ))
                .default_value(initial_motd.clone())
        });
        let tool_dl_urls_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder(wrap_textarea_placeholder(
                    t!("tools.download.urlsPlaceholder").to_string(),
                ))
        });
        let tool_dl_files_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("3")
                .placeholder("3")
        });
        let tool_seed_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("tools.seedmap.seedPlaceholder").to_string())
        });
        let tool_dl_segments_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("8")
                .placeholder("8")
        });
        let tool_dl_dir_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.download.saveDirPlaceholder").to_string())
        });
        Self {
            tab: initial_tab(),
            prev: None,
            transition_gen: 0,
            give_version: give_data::VERSION_OPTIONS.len() - 1,
            give_item: Some(give_default_item),
            give_item_query,
            give_name,
            give_lore,
            give_color: String::new(),
            give_hex,
            give_unbreakable: false,
            give_hide_tooltip: false,
            give_enchant_id: None,
            give_enchant_level,
            give_enchantments: Vec::new(),
            give_attribute_id: None,
            give_attribute_amount,
            give_attributes: Vec::new(),
            give_raw_modern,
            give_raw_legacy,
            entity_version: give_data::VERSION_OPTIONS.len() - 1,
            entity_id: Some(entity_default_id),
            entity_query,
            entity_flags: [false; 6],
            entity_name,
            entity_health,
            entity_era_modern: true,
            entity_profession: Some(9),
            entity_vtype: Some(0),
            entity_level,
            entity_trades: Vec::new(),
            entity_buy,
            entity_buy_count,
            entity_sell,
            entity_sell_count,
            entity_max_uses,
            entity_reward_exp: true,
            entity_extra,
            command_active: 0,
            command_inputs,
            command_areas,
            command_selects,
            command_checks,
            tool_status_input,
            tool_status_edition: "java".into(),
            motd_input,
            motd_text: initial_motd,
            motd_grad_from: 0xFFAA00FF,
            motd_grad_to: 0xFF5555FF,
            motd_custom_color: 0xFFAA00FF,
            aux_picker,
            aux_picker_target: None,
            aux_picker_root: std::rc::Rc::new(std::cell::Cell::new(Bounds::default())),
            aux_picker_pos: point(px(0.), px(0.)),
            tool_dl_urls_input,
            tool_dl_dir_input,
            tool_dl_max_files: 3,
            tool_dl_files_input,
            tool_dl_segments_input,
            tool_dl_segments: 8,
            tool_seed_input,
            paint_palette_open: false,
        }
    }
}

impl Shell {
    pub(crate) fn open_aux_color_picker(
        &mut self,
        target: AuxColorTarget,
        color: u32,
        anchor: Bounds<Pixels>,
        _window: &Window,
        cx: &mut Context<Self>,
    ) {
        if !self.open_popup(PopupId::ColorPicker(target), cx) {
            return;
        }
        let root = self.tools.aux_picker_root.get();
        self.tools.aux_picker_pos = place_popup(
            anchor,
            root,
            size(
                px(crate::ui::components::color_picker::COLOR_PICKER_POPUP_W),
                px(crate::ui::components::color_picker::COLOR_PICKER_POPUP_H),
            ),
            8.0,
        );
        self.tools.aux_picker_target = Some(target);
        self.tools.aux_picker.update(cx, |picker, cx| {
            picker.set_color(color);
            picker.drag = None;
            cx.notify();
        });
        cx.notify();
    }

    pub(crate) fn close_aux_color_picker(&mut self, cx: &mut Context<Self>) {
        if let Some(target) = self.tools.aux_picker_target.take() {
            self.popup_closed(PopupId::ColorPicker(target));
        }
        self.tools.aux_picker.update(cx, |picker, cx| {
            picker.drag = None;
            cx.notify();
        });
        cx.notify();
    }

    pub(crate) fn commit_aux_color(
        &mut self,
        color: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self.tools.aux_picker_target else {
            return;
        };
        let rgb = color >> 8;
        let hex = format!(
            "#{:02X}{:02X}{:02X}",
            (rgb >> 16) & 0xFF,
            (rgb >> 8) & 0xFF,
            rgb & 0xFF
        );
        match target {
            AuxColorTarget::MotdColor => {
                self.tools.motd_custom_color = color;
                if let Some(code) = hex_to_section_x(&hex) {
                    let mut text = self.tools.motd_input.read(cx).value().to_string();
                    text.push_str(&code);
                    self.tools.motd_input.update(cx, |state, cx| {
                        state.set_value(text.clone(), window, cx);
                    });
                    self.tools.motd_text = text;
                }
            }
            AuxColorTarget::MotdGradFrom => self.tools.motd_grad_from = color,
            AuxColorTarget::MotdGradTo => self.tools.motd_grad_to = color,
            AuxColorTarget::GiveColor => {
                if let Some(code) = hex_to_section_x(&hex) {
                    self.tools.give_color = code;
                }
                self.tools.give_hex.update(cx, |state, cx| {
                    state.set_value(hex, window, cx);
                });
            }
        }
        self.tools.aux_picker_target = None;
        self.popup_closed(PopupId::ColorPicker(target));
        cx.notify();
    }
}
