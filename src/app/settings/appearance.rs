//! 自定义外观：双模式调色板、可编辑字段与持久化模型。

use serde::{Deserialize, Serialize};

use crate::ui::ds::input::InputState;
use gpui_kit::{AppContext, Context, Entity, Window};

use crate::app::Shell;
use crate::ui::components::color_picker::AuxColorPicker;
use crate::ui::theme::{Palette, ThemeKind, ThemeMode, lerp_color};

pub(crate) const CUSTOM_THEME_PREFIX: &str = "custom-";

/// 自定义外观的浅色/深色色板。整板存储，编辑时只改可调字段，
/// 其余颜色沿用创建来源，避免后续内置主题调整影响已保存外观。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomTheme {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub desc: String,
    /// 内置来源；品牌衍生色在主色未改时沿用该主题的精确值。
    pub based_on: String,
    pub light: Palette,
    pub dark: Palette,
}

impl CustomTheme {
    pub fn from_builtin(id: String, kind: ThemeKind) -> Self {
        Self {
            id,
            name: String::new(),
            desc: String::new(),
            based_on: kind.key().to_string(),
            light: *kind.palette(ThemeMode::Light),
            dark: *kind.palette(ThemeMode::Dark),
        }
    }

    pub fn from_existing(id: String, source: &CustomTheme) -> Self {
        Self {
            id,
            name: source.name.clone(),
            desc: source.desc.clone(),
            based_on: source.based_on.clone(),
            light: source.light,
            dark: source.dark,
        }
    }

    pub fn kind(&self) -> ThemeKind {
        ThemeKind::from_key(&self.based_on)
    }

    pub fn base_palette(&self, mode: ThemeMode) -> Palette {
        *self.kind().palette(mode)
    }

    pub fn palette(&self, mode: ThemeMode) -> Palette {
        match mode {
            ThemeMode::Dark => self.dark,
            _ => self.light,
        }
    }

    pub fn palette_mut(&mut self, mode: ThemeMode) -> &mut Palette {
        match mode {
            ThemeMode::Dark => &mut self.dark,
            _ => &mut self.light,
        }
    }

    /// 修改一个可编辑字段；保留原 alpha（悬停底色等半透明色不因取色变实心）。
    pub fn set_field_color(&mut self, mode: ThemeMode, field: ThemeField, color: u32) {
        let base = self.base_palette(mode);
        let old = field.get(self.palette(mode));
        let color = (color & 0xFFFFFF00) | (old & 0xFF);
        let dark = matches!(mode, ThemeMode::Dark);
        let palette = self.palette_mut(mode);
        field.set(palette, color);
        if field == ThemeField::Brand {
            if color == base.brand {
                palette.brand_dark = base.brand_dark;
                palette.brand_light = base.brand_light;
                palette.brand_bg = base.brand_bg;
            } else {
                palette.brand_dark = lerp_color(color, 0x000000FF, if dark { 0.20 } else { 0.15 });
                palette.brand_light = lerp_color(color, 0xFFFFFFFF, if dark { 0.20 } else { 0.28 });
                palette.brand_bg = (color & 0xFFFFFF00) | if dark { 0x24 } else { 0x14 };
                if !dark {
                    palette.logo_fg = palette.brand_dark;
                }
            }
        }
        if field == ThemeField::SurfacePage && dark {
            palette.surface_card = if color == base.surface_page {
                base.surface_card
            } else {
                lerp_color(color, 0xFFFFFFFF, 0.08)
            };
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ThemeField {
    Brand,
    TextPrimary,
    TextSecondary,
    SurfacePage,
    SurfaceHover,
    BorderDefault,
    BorderStrong,
}

impl ThemeField {
    pub const ALL: [ThemeField; 7] = [
        ThemeField::Brand,
        ThemeField::TextPrimary,
        ThemeField::TextSecondary,
        ThemeField::SurfacePage,
        ThemeField::SurfaceHover,
        ThemeField::BorderDefault,
        ThemeField::BorderStrong,
    ];

    pub fn label_key(self) -> &'static str {
        match self {
            ThemeField::Brand => "settings.appearance.editor.partBrand",
            ThemeField::TextPrimary => "settings.appearance.editor.partTextPrimary",
            ThemeField::TextSecondary => "settings.appearance.editor.partTextSecondary",
            ThemeField::SurfacePage => "settings.appearance.editor.partSurfacePage",
            ThemeField::SurfaceHover => "settings.appearance.editor.partSurfaceHover",
            ThemeField::BorderDefault => "settings.appearance.editor.partBorderDefault",
            ThemeField::BorderStrong => "settings.appearance.editor.partBorderStrong",
        }
    }

    pub fn get(self, palette: Palette) -> u32 {
        match self {
            ThemeField::Brand => palette.brand,
            ThemeField::TextPrimary => palette.text_primary,
            ThemeField::TextSecondary => palette.text_secondary,
            ThemeField::SurfacePage => palette.surface_page,
            ThemeField::SurfaceHover => palette.surface_hover,
            ThemeField::BorderDefault => palette.border_default,
            ThemeField::BorderStrong => palette.border_strong,
        }
    }

    fn set(self, palette: &mut Palette, color: u32) {
        match self {
            ThemeField::Brand => palette.brand = color,
            ThemeField::TextPrimary => palette.text_primary = color,
            ThemeField::TextSecondary => palette.text_secondary = color,
            ThemeField::SurfacePage => palette.surface_page = color,
            ThemeField::SurfaceHover => palette.surface_hover = color,
            ThemeField::BorderDefault => palette.border_default = color,
            ThemeField::BorderStrong => palette.border_strong = color,
        }
    }
}

pub(crate) fn hex_color(color: u32) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        (color >> 24) & 0xFF,
        (color >> 16) & 0xFF,
        (color >> 8) & 0xFF
    )
}

/// 外观编辑器模态状态：草稿与输入框都在这里，取消时整体丢弃。
pub(crate) struct ThemeEditor {
    pub editing: bool,
    pub draft: CustomTheme,
    pub mode: ThemeMode,
    pub field: ThemeField,
    pub name: Entity<InputState>,
    pub desc: Entity<InputState>,
    pub picker: Entity<AuxColorPicker>,
    pub picker_open: bool,
}

impl ThemeEditor {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Shell>,
        draft: CustomTheme,
        editing: bool,
        mode: ThemeMode,
    ) -> Self {
        let name = draft.name.clone();
        let desc = draft.desc.clone();
        let picker_color = ThemeField::Brand.get(draft.palette(mode));
        Self {
            editing,
            draft,
            mode,
            field: ThemeField::Brand,
            name: cx.new(|cx| {
                InputState::new(window, cx).default_value(name).placeholder(
                    rust_i18n::t!("settings.appearance.editor.namePlaceholder").to_string(),
                )
            }),
            desc: cx.new(|cx| {
                InputState::new(window, cx).default_value(desc).placeholder(
                    rust_i18n::t!("settings.appearance.editor.descPlaceholder").to_string(),
                )
            }),
            picker: cx.new(|_| AuxColorPicker::new(picker_color)),
            picker_open: false,
        }
    }
}

impl Shell {
    pub(crate) fn open_theme_editor(
        &mut self,
        editing_id: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mode = match self.effective_theme_mode() {
            ThemeMode::Dark => ThemeMode::Dark,
            _ => ThemeMode::Light,
        };
        let (draft, editing) = if let Some(id) = editing_id {
            let Some(source) = self.settings.custom_theme(id) else {
                return;
            };
            (source.clone(), true)
        } else {
            let id = self.settings.next_custom_theme_id();
            let mut draft = self
                .theme
                .custom_id
                .as_deref()
                .and_then(|active| self.settings.custom_theme(active))
                .map(|source| CustomTheme::from_existing(id.clone(), source))
                .unwrap_or_else(|| CustomTheme::from_builtin(id.clone(), self.theme.kind));
            let n = id
                .strip_prefix(CUSTOM_THEME_PREFIX)
                .and_then(|suffix| suffix.parse::<usize>().ok())
                .unwrap_or(self.settings.custom_themes.len() + 1);
            draft.name = rust_i18n::t!("settings.appearance.customName", n = n).to_string();
            draft.desc = rust_i18n::t!("settings.appearance.customDesc").to_string();
            (draft, false)
        };
        self.theme.editor = Some(ThemeEditor::new(window, cx, draft, editing, mode));
        cx.notify();
    }

    pub(crate) fn save_theme_editor(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.theme.editor.as_ref() else {
            return;
        };
        let name = editor.name.read(cx).value().trim().to_string();
        let desc = editor.desc.read(cx).value().trim().to_string();
        let mut theme = editor.draft.clone();
        theme.name = if name.is_empty() {
            rust_i18n::t!("settings.appearance.editor.defaultName").to_string()
        } else {
            name
        };
        theme.desc = desc;
        self.settings.upsert_custom_theme(theme.clone());
        self.apply_custom_theme(&theme.id, cx);
        self.close_theme_editor(cx);
    }

    pub(crate) fn close_theme_editor(&mut self, cx: &mut Context<Self>) {
        if self.theme.editor.is_none() {
            return;
        }
        self.theme.editor = None;
        cx.notify();
    }

    pub(crate) fn theme_editor_select_field(&mut self, field: ThemeField, cx: &mut Context<Self>) {
        let Some(editor) = self.theme.editor.as_mut() else {
            return;
        };
        editor.field = field;
        editor.picker_open = true;
        let color = field.get(editor.draft.palette(editor.mode));
        editor
            .picker
            .update(cx, |picker, _| picker.set_color(color));
        cx.notify();
    }

    pub(crate) fn theme_editor_set_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        let Some(editor) = self.theme.editor.as_mut() else {
            return;
        };
        editor.mode = mode;
        let color = editor.field.get(editor.draft.palette(mode));
        editor
            .picker
            .update(cx, |picker, _| picker.set_color(color));
        cx.notify();
    }

    pub(crate) fn theme_editor_apply_picker(&mut self, color: u32, cx: &mut Context<Self>) {
        let Some(editor) = self.theme.editor.as_mut() else {
            return;
        };
        let field = editor.field;
        let mode = editor.mode;
        editor.draft.set_field_color(mode, field, color);
        editor.picker_open = false;
        cx.notify();
    }

    pub(crate) fn theme_editor_close_picker(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.theme.editor.as_mut() else {
            return;
        };
        editor.picker_open = false;
        cx.notify();
    }

    pub(crate) fn theme_editor_reset_field(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.theme.editor.as_mut() else {
            return;
        };
        let color = editor.field.get(editor.draft.base_palette(editor.mode));
        let field = editor.field;
        let mode = editor.mode;
        editor.draft.set_field_color(mode, field, color);
        editor
            .picker
            .update(cx, |picker, _| picker.set_color(color));
        cx.notify();
    }
}
