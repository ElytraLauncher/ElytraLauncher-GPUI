#[derive(Clone, Debug)]
pub struct EnchantInput {
    pub id: String,
    pub level: u32,
}

#[derive(Clone, Debug)]
pub struct AttributeInput {
    pub id: String,
    pub amount: f32,
}

#[derive(Clone, Default)]
pub struct ItemMods {
    pub color_code: String,
    pub custom_name: String,
    pub lore: Vec<String>,
    pub unbreakable: bool,
    pub hide_tooltip: bool,
    pub enchantments: Vec<EnchantInput>,
    pub attributes: Vec<AttributeInput>,
    pub raw_modern: String,
    pub raw_legacy: String,
}
