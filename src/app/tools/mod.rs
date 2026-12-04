use super::*;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use base64::Engine as _;
use elytra_domain::config::tooldl::ToolDlConfig;
use elytra_domain::error::CoreError;
use elytra_domain::server_status::{self, BEDROCK_DEFAULT_PORT, JAVA_DEFAULT_PORT, ServerStatus};
use elytra_domain::task::EventSink;
use elytra_domain::tooldl::{self, ToolDlSnapshot, ToolDlStatus};

use crate::app::shell::popups::place_popup;
use crate::mc::firework::FireworkExplosion;
use crate::mc::give::{enchant_name, hex_to_section_x, localized};
use crate::mc::potion::PotionEffectInput;
use crate::mc::target::{self, TargetSelector};
use crate::mc::{command, give_data, nbt, nbt_data};
use crate::ui::components::color_picker::AuxColorPicker;
use crate::ui::format::format_error_text;

mod trade;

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
    pub(crate) give_firework_flight: Entity<InputState>,
    pub(crate) give_firework_shape: String,
    pub(crate) give_firework_colors: Vec<u32>,
    pub(crate) give_firework_fades: Vec<u32>,
    pub(crate) give_firework_trail: bool,
    pub(crate) give_firework_twinkle: bool,
    pub(crate) give_firework_explosions: Vec<FireworkExplosion>,
    pub(crate) give_potion_base: String,
    pub(crate) give_potion_effect: String,
    pub(crate) give_potion_amp: Entity<InputState>,
    pub(crate) give_potion_duration: Entity<InputState>,
    pub(crate) give_potion_effects: Vec<PotionEffectInput>,
    pub(crate) give_potion_custom: bool,
    pub(crate) give_potion_color: Entity<InputState>,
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
    pub(crate) entity_buy_b: Entity<InputState>,
    pub(crate) entity_buy_b_count: Entity<InputState>,
    pub(crate) entity_sell: Entity<InputState>,
    pub(crate) entity_sell_count: Entity<InputState>,
    pub(crate) entity_max_uses: Entity<InputState>,
    pub(crate) entity_reward_exp: bool,
    pub(crate) entity_trade_nbt: [trade::TradeNbtDraft; 3],
    pub(crate) entity_trade_nbt_open: Option<usize>,
    pub(crate) entity_trade_edit: Option<usize>,
    pub(crate) entity_trade_preset: Option<usize>,
    pub(crate) entity_extra: Entity<TextareaState>,
    pub(crate) command_active: usize,
    pub(crate) command_inputs: HashMap<String, Entity<InputState>>,
    pub(crate) command_areas: HashMap<String, Entity<TextareaState>>,
    pub(crate) command_selects: HashMap<String, String>,
    pub(crate) command_checks: HashMap<String, bool>,
    pub(crate) command_targets: HashMap<String, TargetSelector>,
    pub(crate) command_target_inputs: HashMap<String, Entity<InputState>>,
    pub(crate) command_target_areas: HashMap<String, Entity<TextareaState>>,
    pub(crate) command_target_expanded: HashSet<String>,
    pub(crate) tool_status_input: Entity<InputState>,
    pub(crate) tool_status_edition: String,
    pub(crate) tool_status_loading: bool,
    pub(crate) tool_status_result: Option<ServerStatus>,
    pub(crate) tool_status_favicon: Option<Arc<RenderImage>>,
    pub(crate) tool_status_error: Option<String>,
    pub(crate) tool_status_elapsed_ms: u64,
    /// 连续检测时丢弃过期响应。
    pub(crate) tool_status_gen: u64,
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
    pub(crate) tool_dl_tasks: Vec<ToolDlSnapshot>,
    pub(crate) tool_dl_polling: bool,
    pub(crate) tool_dl_poll_gen: u64,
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
        let mut command_targets: HashMap<String, TargetSelector> = HashMap::new();
        let mut command_target_inputs: HashMap<String, Entity<InputState>> = HashMap::new();
        let mut command_target_areas: HashMap<String, Entity<TextareaState>> = HashMap::new();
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
                        let selector = target::parse(field.default);
                        command_selects.insert(key.clone(), field.default.to_string());
                        for (part, value, placeholder) in [
                            (
                                "type",
                                selector.kind.clone(),
                                t!("tools.target.typePlaceholder").to_string(),
                            ),
                            (
                                "distance_min",
                                selector
                                    .distance
                                    .min
                                    .map(|value| value.to_string())
                                    .unwrap_or_default(),
                                t!("tools.target.min").to_string(),
                            ),
                            (
                                "distance_max",
                                selector
                                    .distance
                                    .max
                                    .map(|value| value.to_string())
                                    .unwrap_or_default(),
                                t!("tools.target.max").to_string(),
                            ),
                            (
                                "limit",
                                if selector.limit > 0 {
                                    selector.limit.to_string()
                                } else {
                                    String::new()
                                },
                                t!("tools.target.count").to_string(),
                            ),
                            (
                                "name",
                                selector.name.value.clone(),
                                t!("tools.target.namePlaceholder").to_string(),
                            ),
                            (
                                "tag",
                                selector.tag.value.clone(),
                                t!("tools.target.tagPlaceholder").to_string(),
                            ),
                        ] {
                            command_target_inputs.insert(
                                format!("{key}:{part}"),
                                cx.new(|cx| {
                                    InputState::new(window, cx)
                                        .default_value(value)
                                        .placeholder(placeholder)
                                }),
                            );
                        }
                        command_target_areas.insert(
                            key.clone(),
                            cx.new(|cx| {
                                TextareaState::new(window, cx)
                                    .auto_grow(2, 6)
                                    .placeholder(t!("tools.target.extraPlaceholder").to_string())
                                    .default_value(selector.extra.join("\n"))
                            }),
                        );
                        command_targets.insert(key, selector);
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
        let entity_buy_b = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("tools.trade.buyBPlaceholder").to_string())
        });
        let entity_buy_b_count = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let entity_sell = cx.new(|cx| InputState::new(window, cx).placeholder("emerald"));
        let entity_sell_count = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let entity_max_uses = cx.new(|cx| InputState::new(window, cx).default_value("8"));
        let entity_trade_nbt = [
            trade::TradeNbtDraft::new(window, cx),
            trade::TradeNbtDraft::new(window, cx),
            trade::TradeNbtDraft::new(window, cx),
        ];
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
        let give_firework_flight = cx.new(|cx| InputState::new(window, cx).default_value("2"));
        let give_potion_amp = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let give_potion_duration = cx.new(|cx| InputState::new(window, cx).default_value("60"));
        let give_potion_color = cx.new(|cx| InputState::new(window, cx).default_value("#ff5500"));
        let tool_status_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.status.addressPlaceholder").to_string())
        });
        let initial_motd = std::env::var("ELY_MOTD").unwrap_or_default();
        let tooldl_config = elytra_domain::persist::tooldl_config();
        let tool_dl_save_dir = tooldl_config.save_dir.clone();
        let tool_dl_max_files = tooldl_config.max_files.max(1);
        let tool_dl_segments = tooldl_config.segments.clamp(1, 64);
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
                .default_value(tool_dl_max_files.to_string())
                .placeholder("3")
        });
        let tool_seed_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("tools.seedmap.seedPlaceholder").to_string())
        });
        let tool_dl_segments_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(tool_dl_segments.to_string())
                .placeholder("8")
        });
        let tool_dl_dir_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(tool_dl_save_dir.clone())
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
            give_firework_flight,
            give_firework_shape: "small_ball".into(),
            give_firework_colors: Vec::new(),
            give_firework_fades: Vec::new(),
            give_firework_trail: false,
            give_firework_twinkle: false,
            give_firework_explosions: Vec::new(),
            give_potion_base: String::new(),
            give_potion_effect: String::new(),
            give_potion_amp,
            give_potion_duration,
            give_potion_effects: Vec::new(),
            give_potion_custom: false,
            give_potion_color,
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
            entity_buy_b,
            entity_buy_b_count,
            entity_sell,
            entity_sell_count,
            entity_max_uses,
            entity_reward_exp: true,
            entity_trade_nbt,
            entity_trade_nbt_open: None,
            entity_trade_edit: None,
            entity_trade_preset: None,
            entity_extra,
            command_active: 0,
            command_inputs,
            command_areas,
            command_selects,
            command_checks,
            command_targets,
            command_target_inputs,
            command_target_areas,
            command_target_expanded: HashSet::new(),
            tool_status_input,
            tool_status_edition: "auto".into(),
            tool_status_loading: false,
            tool_status_result: None,
            tool_status_favicon: None,
            tool_status_error: None,
            tool_status_elapsed_ms: 0,
            tool_status_gen: 0,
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
            tool_dl_max_files,
            tool_dl_files_input,
            tool_dl_segments_input,
            tool_dl_segments,
            tool_dl_tasks: tooldl::list(),
            tool_dl_polling: false,
            tool_dl_poll_gen: 0,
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

    /// 目标选择器输入框 → 模型；基/排序/否定等选项由 UI 直接改模型。
    pub(crate) fn sync_command_target(&mut self, key: &str, cx: &mut Context<Self>) {
        let input_value = |part: &str| {
            self.tools
                .command_target_inputs
                .get(&format!("{key}:{part}"))
                .map(|input| input.read(cx).value().trim().to_string())
                .unwrap_or_default()
        };
        let kind = input_value("type");
        let distance_min = input_value("distance_min").parse::<i64>().ok();
        let distance_max = input_value("distance_max").parse::<i64>().ok();
        let limit = input_value("limit")
            .parse::<i64>()
            .unwrap_or(0)
            .clamp(0, 2_147_483_647);
        let name = input_value("name");
        let tag = input_value("tag");
        let extra = self
            .tools
            .command_target_areas
            .get(key)
            .map(|area| {
                area.read(cx)
                    .value()
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let Some(selector) = self.tools.command_targets.get_mut(key) else {
            return;
        };
        selector.kind = kind;
        selector.distance.min = distance_min;
        selector.distance.max = distance_max;
        selector.limit = limit;
        selector.name.value = name;
        selector.tag.value = tag;
        selector.extra = extra;
        cx.notify();
    }

    /// 工具箱多线程下载：提交链接、刷新列表并接续轮询。
    pub(crate) fn start_tool_download(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let urls: Vec<String> = self
            .tools
            .tool_dl_urls_input
            .read(cx)
            .value()
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        if urls.is_empty() {
            self.show_toast(t!("tools.download.urlsRequired").to_string(), cx);
            return;
        }
        let dir = self
            .tools
            .tool_dl_dir_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if dir.is_empty() {
            self.show_toast(t!("tools.download.dirRequired").to_string(), cx);
            return;
        }
        let max_files = self
            .tools
            .tool_dl_files_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(3)
            .clamp(1, 16);
        let segments = self
            .tools
            .tool_dl_segments_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(8)
            .clamp(1, 64);
        self.tools.tool_dl_max_files = max_files;
        self.tools.tool_dl_segments = segments;
        tooldl::set_max_files(max_files);
        let sink: Arc<dyn EventSink> = Arc::new(ToolDlNoopSink);
        let result =
            elytra_domain::util::block_on(
                async move { tooldl::enqueue(sink, urls, dir, segments) },
            );
        match result {
            Ok(ids) => {
                self.tools
                    .tool_dl_urls_input
                    .update(cx, |state, cx| state.set_value("".to_string(), window, cx));
                self.save_tool_dl_config(cx);
                self.show_toast(
                    t!("tools.download.queued", count = ids.len().to_string()).to_string(),
                    cx,
                );
                self.refresh_tool_downloads(cx);
            }
            Err(error) => {
                self.show_toast(format_error_text(&error.to_string()), cx);
                // 批次中途遇到非法链接时，前面的合法任务已经入队，仍需展示与轮询。
                self.refresh_tool_downloads(cx);
            }
        }
    }

    pub(crate) fn pick_tool_dl_dir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let dir = path.display().to_string();
            this.update_in(cx, |this, window, cx| {
                this.tools
                    .tool_dl_dir_input
                    .update(cx, |state, cx| state.set_value(dir, window, cx));
                this.save_tool_dl_config(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn pause_tool_download(&mut self, task_id: &str, cx: &mut Context<Self>) {
        if let Err(error) = tooldl::pause(task_id) {
            self.show_toast(format_error_text(&error.to_string()), cx);
        }
        self.refresh_tool_downloads(cx);
    }

    pub(crate) fn resume_tool_download(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let sink: Arc<dyn EventSink> = Arc::new(ToolDlNoopSink);
        let result = elytra_domain::util::block_on(async move { tooldl::resume(sink, task_id) });
        if let Err(error) = result {
            self.show_toast(format_error_text(&error.to_string()), cx);
        }
        self.refresh_tool_downloads(cx);
    }

    pub(crate) fn cancel_tool_download(&mut self, task_id: &str, cx: &mut Context<Self>) {
        if let Err(error) = tooldl::cancel(task_id) {
            self.show_toast(format_error_text(&error.to_string()), cx);
        }
        self.refresh_tool_downloads(cx);
    }

    pub(crate) fn remove_tool_download(&mut self, task_id: &str, cx: &mut Context<Self>) {
        if let Err(error) = tooldl::remove(task_id) {
            self.show_toast(format_error_text(&error.to_string()), cx);
        }
        self.refresh_tool_downloads(cx);
    }

    pub(crate) fn clear_tool_downloads(&mut self, cx: &mut Context<Self>) {
        tooldl::clear_finished();
        self.refresh_tool_downloads(cx);
    }

    pub(crate) fn open_tool_download_folder(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let Some(task) = self
            .tools
            .tool_dl_tasks
            .iter()
            .find(|task| task.id == task_id)
        else {
            return;
        };
        let dir = Path::new(&task.dest)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(&task.save_dir));
        cx.open_with_system(&dir);
    }

    /// 进入下载面板时同步外部（更新对话框）创建的任务并恢复轮询。
    pub(crate) fn sync_tool_dl_tasks(&mut self, cx: &mut Context<Self>) {
        self.refresh_tool_downloads(cx);
    }

    fn refresh_tool_downloads(&mut self, cx: &mut Context<Self>) {
        self.tools.tool_dl_tasks = tooldl::list();
        self.ensure_tool_dl_polling(cx);
        cx.notify();
    }

    fn save_tool_dl_config(&self, cx: &Context<Self>) {
        let max_files = self
            .tools
            .tool_dl_files_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(self.tools.tool_dl_max_files)
            .clamp(1, 16);
        let segments = self
            .tools
            .tool_dl_segments_input
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(self.tools.tool_dl_segments)
            .clamp(1, 64);
        let config = ToolDlConfig {
            save_dir: self
                .tools
                .tool_dl_dir_input
                .read(cx)
                .value()
                .trim()
                .to_string(),
            max_files,
            segments,
        };
        let _ = elytra_domain::persist::save_tooldl_config(&config);
    }

    fn ensure_tool_dl_polling(&mut self, cx: &mut Context<Self>) {
        if self.tools.tool_dl_polling || !tool_dl_active(&self.tools.tool_dl_tasks) {
            return;
        }
        self.tools.tool_dl_polling = true;
        let generation = self.tools.tool_dl_poll_gen.wrapping_add(1);
        self.tools.tool_dl_poll_gen = generation;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let mut keep = true;
                let updated = this
                    .update(cx, |this, cx| {
                        if this.tools.tool_dl_poll_gen != generation {
                            keep = false;
                            return;
                        }
                        this.tools.tool_dl_tasks = tooldl::list();
                        if !tool_dl_active(&this.tools.tool_dl_tasks) {
                            this.tools.tool_dl_polling = false;
                            keep = false;
                        }
                        cx.notify();
                    })
                    .is_ok();
                if !updated || !keep {
                    break;
                }
            }
        })
        .detach();
    }

    /// 服务器状态检测：后台线程跑 SLP / RakNet，代际号丢弃过期响应。
    pub(crate) fn check_server_status(&mut self, cx: &mut Context<Self>) {
        if self.tools.tool_status_loading {
            return;
        }
        let address = self
            .tools
            .tool_status_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        self.tools.tool_status_result = None;
        self.tools.tool_status_favicon = None;
        self.tools.tool_status_error = None;
        self.tools.tool_status_elapsed_ms = 0;
        if address.is_empty() {
            self.tools.tool_status_error = Some(t!("tools.status.addressRequired").to_string());
            cx.notify();
            return;
        }
        let edition = self.tools.tool_status_edition.clone();
        let generation = self.tools.tool_status_gen.wrapping_add(1);
        self.tools.tool_status_gen = generation;
        self.tools.tool_status_loading = true;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let started = Instant::now();
            let result = elytra_domain::util::block_on(async move {
                match edition.as_str() {
                    "bedrock" => {
                        let (host, port) =
                            server_status::parse_address(&address, BEDROCK_DEFAULT_PORT)?;
                        server_status::ping_bedrock(&host, port).await
                    }
                    "java" => {
                        let (host, port) =
                            server_status::parse_address(&address, JAVA_DEFAULT_PORT)?;
                        server_status::ping_java(&host, port).await
                    }
                    _ => {
                        let java_address = address.clone();
                        let bedrock_address = address.clone();
                        let java: Pin<Box<dyn Future<Output = Result<ServerStatus, CoreError>>>> =
                            Box::pin(async move {
                                let (host, port) =
                                    server_status::parse_address(&java_address, JAVA_DEFAULT_PORT)?;
                                server_status::ping_java(&host, port).await
                            });
                        let bedrock: Pin<
                            Box<dyn Future<Output = Result<ServerStatus, CoreError>>>,
                        > = Box::pin(async move {
                            let (host, port) = server_status::parse_address(
                                &bedrock_address,
                                BEDROCK_DEFAULT_PORT,
                            )?;
                            server_status::ping_bedrock(&host, port).await
                        });
                        let (status, _) = futures::future::select_ok([java, bedrock]).await?;
                        Ok(status)
                    }
                }
            });
            let _ = tx.send((result, started.elapsed().as_millis() as u64));
        });
        cx.spawn(async move |this, cx| {
            let payload = rx.await;
            this.update(cx, |this, cx| {
                if this.tools.tool_status_gen != generation {
                    return;
                }
                this.tools.tool_status_loading = false;
                match payload {
                    Ok((Ok(status), elapsed)) => {
                        this.tools.tool_status_favicon =
                            status.favicon.as_deref().and_then(decode_server_icon);
                        this.tools.tool_status_result = Some(status);
                        this.tools.tool_status_elapsed_ms = elapsed;
                    }
                    Ok((Err(error), elapsed)) => {
                        this.tools.tool_status_error = Some(format_error_text(&error.to_string()));
                        this.tools.tool_status_elapsed_ms = elapsed;
                    }
                    Err(_) => {
                        this.tools.tool_status_error =
                            Some(t!("tools.status.checkFailed").to_string());
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

fn tool_dl_active(tasks: &[ToolDlSnapshot]) -> bool {
    tasks.iter().any(|task| {
        matches!(
            task.status,
            ToolDlStatus::Queued | ToolDlStatus::Downloading
        )
    })
}

/// 工具箱下载只轮询任务快照，不需要事件流。
struct ToolDlNoopSink;

impl EventSink for ToolDlNoopSink {
    fn send(&self, _event: &'static str, _payload: serde_json::Value) {}
}

/// 服务器 favicon（data:image/png;base64）→ GPUI 纹理（BGRA 像素序）。
fn decode_server_icon(raw: &str) -> Option<Arc<RenderImage>> {
    let encoded = raw
        .rsplit_once(',')
        .map(|(_, encoded)| encoded)
        .unwrap_or(raw);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded.trim())
        .ok()?;
    let rgba = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let width = rgba.width().min(64);
    let height = rgba.height().min(64);
    if width == 0 || height == 0 {
        return None;
    }
    let rgba = image::imageops::resize(&rgba, width, height, image::imageops::FilterType::Triangle);
    let mut raw = rgba.into_raw();
    for pixel in raw.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let buffer = image::RgbaImage::from_raw(width, height, raw)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}
