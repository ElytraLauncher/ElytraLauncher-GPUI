use super::*;

/// 工具箱：物品、实体、指令、MOTD、下载与种子面板状态。
pub(crate) struct ToolsState {
    pub(crate) give_version: usize,
    pub(crate) give_item: Option<usize>,
    pub(crate) give_item_query: Entity<InputState>,
    pub(crate) give_item_open: bool,
    pub(crate) give_item_closing: bool,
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
    pub(crate) entity_open: bool,
    pub(crate) entity_closing: bool,
    pub(crate) entity_flags: [bool; 6],
    pub(crate) entity_name: Entity<InputState>,
    pub(crate) entity_health: Entity<InputState>,
    pub(crate) entity_era_modern: bool,
    pub(crate) entity_profession: Option<usize>,
    pub(crate) entity_vtype: Option<usize>,
    pub(crate) entity_level: Entity<InputState>,
    pub(crate) entity_trades: Vec<crate::core::tools::nbt::VillagerTrade>,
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
    pub(crate) tool_dl_urls_input: Entity<TextareaState>,
    pub(crate) tool_dl_dir_input: Entity<InputState>,
    pub(crate) tool_dl_max_files: u32,
    pub(crate) tool_dl_files_input: Entity<InputState>,
    pub(crate) tool_dl_segments_input: Entity<InputState>,
    pub(crate) tool_dl_segments: u32,
    pub(crate) tool_seed_input: Entity<InputState>,
}

impl ToolsState {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        let mut command_inputs: HashMap<String, Entity<InputState>> = HashMap::new();
        let mut command_areas: HashMap<String, Entity<TextareaState>> = HashMap::new();
        let mut command_selects: HashMap<String, String> = HashMap::new();
        let mut command_checks: HashMap<String, bool> = HashMap::new();
        for def in crate::core::tools::command::COMMANDS {
            for field in def.fields {
                let key = format!("{}:{}", def.id, field.key);
                match field.kind {
                    crate::core::tools::command::FieldKind::Text
                    | crate::core::tools::command::FieldKind::Num
                    | crate::core::tools::command::FieldKind::Item => {
                        command_inputs.insert(
                            key,
                            cx.new(|cx| {
                                InputState::new(window, cx).default_value(field.default.to_string())
                            }),
                        );
                    }
                    crate::core::tools::command::FieldKind::Textarea => {
                        command_areas.insert(key, cx.new(|cx| TextareaState::new(window, cx)));
                    }
                    crate::core::tools::command::FieldKind::Check => {
                        command_checks.insert(key, field.default == "true");
                    }
                    _ => {
                        command_selects.insert(key, field.default.to_string());
                    }
                }
            }
        }
        let entity_query = cx.new(|cx| {
            InputState::new(window, cx)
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
        let entity_extra = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(t!("tools.entity.extraPlaceholder").to_string())
        });
        let give_item_query = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("tools.give.itemPlaceholder").to_string())
        });
        let give_name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.give.customNamePlaceholder").to_string())
        });
        let give_lore = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder(t!("tools.give.lorePlaceholder").to_string())
        });
        let give_hex = cx.new(|cx| InputState::new(window, cx).placeholder("#RRGGBB".to_string()));
        let give_enchant_level = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let give_attribute_amount = cx.new(|cx| InputState::new(window, cx).default_value("1"));
        let give_raw_modern = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(t!("tools.give.rawPlaceholderModern").to_string())
        });
        let give_raw_legacy = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(t!("tools.give.rawPlaceholderLegacy").to_string())
        });
        let tool_status_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("tools.status.addressPlaceholder").to_string())
        });
        let initial_motd = std::env::var("ELY_MOTD").unwrap_or_default();
        let motd_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder(t!("tools.motd.placeholder").to_string())
                .default_value(initial_motd.clone())
        });
        let tool_dl_urls_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder(t!("tools.download.urlsPlaceholder").to_string())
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
            give_version: crate::core::tools::give_data::VERSION_OPTIONS.len() - 1,
            give_item: None,
            give_item_query,
            give_item_open: false,
            give_item_closing: false,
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
            entity_version: crate::core::tools::give_data::VERSION_OPTIONS.len() - 1,
            entity_id: None,
            entity_query,
            entity_open: false,
            entity_closing: false,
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
            tool_dl_urls_input,
            tool_dl_dir_input,
            tool_dl_max_files: 3,
            tool_dl_files_input,
            tool_dl_segments_input,
            tool_dl_segments: 8,
            tool_seed_input,
        }
    }
}
