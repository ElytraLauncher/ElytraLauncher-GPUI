//! 设计 token：主题、间距、圆角、尺寸、字号、动效。
//! 组件只引用 token，不写裸数值；新增视觉参数先在这里定义。

// 设计档位先于页面迁移定义，允许暂时没有调用方。
#![allow(dead_code)]

pub(crate) mod kit;

use gpui_kit::{App, Global};
use serde::{Deserialize, Serialize};

/// 运行时主题：Palette 的写路径仍在 Shell，组件通过这个全局读取当前颜色。
#[derive(Clone, Copy, Debug)]
pub struct ElytraTheme {
    pub palette: Palette,
    pub mode: ThemeMode,
}

impl Global for ElytraTheme {}

impl ElytraTheme {
    pub(crate) fn global(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or(Self {
            palette: GRASS,
            mode: ThemeMode::Light,
        })
    }

    pub(crate) fn set(cx: &mut App, palette: Palette, mode: ThemeMode) {
        cx.set_global(Self { palette, mode });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Palette {
    pub brand: u32,
    pub brand_dark: u32,
    pub brand_light: u32,
    pub brand_bg: u32,
    pub surface_page: u32,
    pub surface_card: u32,
    pub surface_hover: u32,
    pub border_default: u32,
    pub border_strong: u32,
    pub text_primary: u32,
    pub text_secondary: u32,
    pub text_tertiary: u32,
    pub text_inverse: u32,
    pub danger: u32,
    pub danger_bg: u32,
    pub success: u32,
    pub warning: u32,
    pub warning_bg: u32,
    pub overlay: u32,
    pub canvas_checker: u32,
    pub titlebar_fg: u32,
    pub titlebar_fg_dim: u32,
    pub titlebar_hover: u32,
    pub titlebar_active: u32,
    pub logo_bg: u32,
    pub logo_fg: u32,
}

pub const GRASS: Palette = Palette {
    brand: 0x059669FF,
    brand_dark: 0x047857FF,
    brand_light: 0x10B981FF,
    brand_bg: 0x05966914,
    surface_page: 0xF2F6F3FF,
    surface_card: 0xFFFFFFFF,
    surface_hover: 0x0F172A0D,
    border_default: 0xDFE5E1FF,
    border_strong: 0xCBD5D1FF,
    text_primary: 0x1F2937FF,
    text_secondary: 0x6B7280FF,
    text_tertiary: 0x9CA3AFFF,
    text_inverse: 0xFFFFFFFF,
    danger: 0xE5484DFF,
    danger_bg: 0xE5484D1F,
    success: 0x10B981FF,
    warning: 0xD97706FF,
    warning_bg: 0xD977061F,
    overlay: 0x0F172A80,
    canvas_checker: 0xF2F2F2FF,
    titlebar_fg: 0xFFFFFFFF,
    titlebar_fg_dim: 0xFFFFFFB3,
    titlebar_hover: 0xFFFFFF24,
    titlebar_active: 0xFFFFFF38,
    logo_bg: 0xFFFFFFF2,
    logo_fg: 0x047857FF,
};

pub const END: Palette = Palette {
    brand: 0x7C3AEDFF,
    brand_dark: 0x6D28D9FF,
    brand_light: 0xA855F7FF,
    brand_bg: 0x7C3AED14,
    surface_page: 0xF6F3FBFF,
    surface_card: 0xFFFFFFFF,
    surface_hover: 0x241B450F,
    border_default: 0xE3DEF1FF,
    border_strong: 0xD2CBEAFF,
    text_primary: 0x241B45FF,
    text_secondary: 0x6B6580FF,
    text_tertiary: 0x9A93B0FF,
    text_inverse: 0xFFFFFFFF,
    danger: 0xE5484DFF,
    danger_bg: 0xE5484D1F,
    success: 0x10B981FF,
    warning: 0xD97706FF,
    warning_bg: 0xD977061F,
    overlay: 0x0F172A80,
    canvas_checker: 0xF2F2F2FF,
    titlebar_fg: 0xFFFFFFFF,
    titlebar_fg_dim: 0xFFFFFFB3,
    titlebar_hover: 0xFFFFFF24,
    titlebar_active: 0xFFFFFF38,
    logo_bg: 0xFFFFFFF2,
    logo_fg: 0x6D28D9FF,
};

pub const NETHER: Palette = Palette {
    brand: 0xEA580CFF,
    brand_dark: 0xC2410CFF,
    brand_light: 0xF97316FF,
    brand_bg: 0xEA580C14,
    surface_page: 0xFBF5F0FF,
    surface_card: 0xFFFFFFFF,
    surface_hover: 0x2925240D,
    border_default: 0xEDE3DCFF,
    border_strong: 0xDED2C8FF,
    text_primary: 0x292524FF,
    text_secondary: 0x78716CFF,
    text_tertiary: 0xA8A29EFF,
    text_inverse: 0xFFFFFFFF,
    danger: 0xE5484DFF,
    danger_bg: 0xE5484D1F,
    success: 0x10B981FF,
    warning: 0xD97706FF,
    warning_bg: 0xD977061F,
    overlay: 0x0F172A80,
    canvas_checker: 0xF2F2F2FF,
    titlebar_fg: 0xFFFFFFFF,
    titlebar_fg_dim: 0xFFFFFFB3,
    titlebar_hover: 0xFFFFFF24,
    titlebar_active: 0xFFFFFF38,
    logo_bg: 0xFFFFFFF2,
    logo_fg: 0xC2410CFF,
};

pub const ICE: Palette = Palette {
    brand: 0x0EA5E9FF,
    brand_dark: 0x0284C7FF,
    brand_light: 0x38BDF8FF,
    brand_bg: 0x0EA5E914,
    surface_page: 0xF2F7FAFF,
    surface_card: 0xFFFFFFFF,
    surface_hover: 0x0F172A0D,
    border_default: 0xDCE7EEFF,
    border_strong: 0xC6D6E0FF,
    text_primary: 0x1E293BFF,
    text_secondary: 0x64748BFF,
    text_tertiary: 0x94A3B8FF,
    text_inverse: 0xFFFFFFFF,
    danger: 0xE5484DFF,
    danger_bg: 0xE5484D1F,
    success: 0x10B981FF,
    warning: 0xD97706FF,
    warning_bg: 0xD977061F,
    overlay: 0x0F172A80,
    canvas_checker: 0xF2F2F2FF,
    titlebar_fg: 0xFFFFFFFF,
    titlebar_fg_dim: 0xFFFFFFB3,
    titlebar_hover: 0xFFFFFF24,
    titlebar_active: 0xFFFFFF38,
    logo_bg: 0xFFFFFFF2,
    logo_fg: 0x0284C7FF,
};

pub const GRASS_DARK: Palette = Palette {
    brand: 0x34D399FF,
    brand_dark: 0x059669FF,
    brand_light: 0x6EE7B7FF,
    brand_bg: 0x34D39924,
    surface_page: 0x0D1511FF,
    surface_card: 0x14201AFF,
    surface_hover: 0xFFFFFF0F,
    border_default: 0x26382FFF,
    border_strong: 0x375345FF,
    text_primary: 0xE8F0EBFF,
    text_secondary: 0xA7B5ACFF,
    text_tertiary: 0x7C8B82FF,
    text_inverse: 0x0B100DFF,
    danger: 0xF87171FF,
    danger_bg: 0xF8717124,
    success: 0x34D399FF,
    warning: 0xFBBF24FF,
    warning_bg: 0xFBBF2424,
    overlay: 0x0000009E,
    canvas_checker: 0x2A2A2AFF,
    titlebar_fg: 0xF8FAF9FF,
    titlebar_fg_dim: 0xFFFFFFB8,
    titlebar_hover: 0xFFFFFF24,
    titlebar_active: 0xFFFFFF33,
    logo_bg: 0x040A0757,
    logo_fg: 0xF8FAF9FF,
};

pub const END_DARK: Palette = Palette {
    brand: 0xA78BFAFF,
    brand_dark: 0x7C3AEDFF,
    brand_light: 0xC4B5FDFF,
    brand_bg: 0xA78BFA29,
    surface_page: 0x12101CFF,
    surface_card: 0x1A1728FF,
    surface_hover: 0xFFFFFF0F,
    border_default: 0x2E2845FF,
    border_strong: 0x423A5EFF,
    text_primary: 0xE8F0EBFF,
    text_secondary: 0xA7B5ACFF,
    text_tertiary: 0x7C8B82FF,
    text_inverse: 0x0B100DFF,
    danger: 0xF87171FF,
    danger_bg: 0xF8717124,
    success: 0x34D399FF,
    warning: 0xFBBF24FF,
    warning_bg: 0xFBBF2424,
    overlay: 0x0000009E,
    canvas_checker: 0x2A2A2AFF,
    titlebar_fg: 0xF8FAF9FF,
    titlebar_fg_dim: 0xFFFFFFB8,
    titlebar_hover: 0xFFFFFF24,
    titlebar_active: 0xFFFFFF33,
    logo_bg: 0x040A0757,
    logo_fg: 0xF8FAF9FF,
};

pub const NETHER_DARK: Palette = Palette {
    brand: 0xFB923CFF,
    brand_dark: 0xC2410CFF,
    brand_light: 0xFDBA74FF,
    brand_bg: 0xFB923C24,
    surface_page: 0x171210FF,
    surface_card: 0x211A16FF,
    surface_hover: 0xFFFFFF0F,
    border_default: 0x3A2C24FF,
    border_strong: 0x533E32FF,
    text_primary: 0xE8F0EBFF,
    text_secondary: 0xA7B5ACFF,
    text_tertiary: 0x7C8B82FF,
    text_inverse: 0x0B100DFF,
    danger: 0xF87171FF,
    danger_bg: 0xF8717124,
    success: 0x34D399FF,
    warning: 0xFBBF24FF,
    warning_bg: 0xFBBF2424,
    overlay: 0x0000009E,
    canvas_checker: 0x2A2A2AFF,
    titlebar_fg: 0xF8FAF9FF,
    titlebar_fg_dim: 0xFFFFFFB8,
    titlebar_hover: 0xFFFFFF24,
    titlebar_active: 0xFFFFFF33,
    logo_bg: 0x040A0757,
    logo_fg: 0xF8FAF9FF,
};

pub const ICE_DARK: Palette = Palette {
    brand: 0x38BDF8FF,
    brand_dark: 0x0369A1FF,
    brand_light: 0x7DD3FCFF,
    brand_bg: 0x38BDF824,
    surface_page: 0x0E141AFF,
    surface_card: 0x151D25FF,
    surface_hover: 0xFFFFFF0F,
    border_default: 0x26323DFF,
    border_strong: 0x36485AFF,
    text_primary: 0xE8F0EBFF,
    text_secondary: 0xA7B5ACFF,
    text_tertiary: 0x7C8B82FF,
    text_inverse: 0x0B100DFF,
    danger: 0xF87171FF,
    danger_bg: 0xF8717124,
    success: 0x34D399FF,
    warning: 0xFBBF24FF,
    warning_bg: 0xFBBF2424,
    overlay: 0x0000009E,
    canvas_checker: 0x2A2A2AFF,
    titlebar_fg: 0xF8FAF9FF,
    titlebar_fg_dim: 0xFFFFFFB8,
    titlebar_hover: 0xFFFFFF24,
    titlebar_active: 0xFFFFFF33,
    logo_bg: 0x040A0757,
    logo_fg: 0xF8FAF9FF,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
    System,
}

impl ThemeMode {
    pub fn key(self) -> &'static str {
        match self {
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
            ThemeMode::System => "system",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "dark" => ThemeMode::Dark,
            "system" => ThemeMode::System,
            _ => ThemeMode::Light,
        }
    }

    pub fn all() -> [ThemeMode; 3] {
        [ThemeMode::Light, ThemeMode::Dark, ThemeMode::System]
    }
}

pub(crate) fn lerp_color(a: u32, b: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let x = ((a >> shift) & 0xFF) as f32;
        let y = ((b >> shift) & 0xFF) as f32;
        (((x + (y - x) * t) as u32) & 0xFF) << shift
    };
    channel(24) | channel(16) | channel(8) | channel(0)
}

/// 两套调色板按进度插值，供主题切换过渡使用。
pub fn lerp_palette(a: &Palette, b: &Palette, t: f32) -> Palette {
    Palette {
        brand: lerp_color(a.brand, b.brand, t),
        brand_dark: lerp_color(a.brand_dark, b.brand_dark, t),
        brand_light: lerp_color(a.brand_light, b.brand_light, t),
        brand_bg: lerp_color(a.brand_bg, b.brand_bg, t),
        surface_page: lerp_color(a.surface_page, b.surface_page, t),
        surface_card: lerp_color(a.surface_card, b.surface_card, t),
        surface_hover: lerp_color(a.surface_hover, b.surface_hover, t),
        border_default: lerp_color(a.border_default, b.border_default, t),
        border_strong: lerp_color(a.border_strong, b.border_strong, t),
        text_primary: lerp_color(a.text_primary, b.text_primary, t),
        text_secondary: lerp_color(a.text_secondary, b.text_secondary, t),
        text_tertiary: lerp_color(a.text_tertiary, b.text_tertiary, t),
        text_inverse: lerp_color(a.text_inverse, b.text_inverse, t),
        danger: lerp_color(a.danger, b.danger, t),
        danger_bg: lerp_color(a.danger_bg, b.danger_bg, t),
        success: lerp_color(a.success, b.success, t),
        warning: lerp_color(a.warning, b.warning, t),
        warning_bg: lerp_color(a.warning_bg, b.warning_bg, t),
        overlay: lerp_color(a.overlay, b.overlay, t),
        canvas_checker: lerp_color(a.canvas_checker, b.canvas_checker, t),
        titlebar_fg: lerp_color(a.titlebar_fg, b.titlebar_fg, t),
        titlebar_fg_dim: lerp_color(a.titlebar_fg_dim, b.titlebar_fg_dim, t),
        titlebar_hover: lerp_color(a.titlebar_hover, b.titlebar_hover, t),
        titlebar_active: lerp_color(a.titlebar_active, b.titlebar_active, t),
        logo_bg: lerp_color(a.logo_bg, b.logo_bg, t),
        logo_fg: lerp_color(a.logo_fg, b.logo_fg, t),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeKind {
    Grass,
    End,
    Nether,
    Ice,
}

impl ThemeKind {
    pub fn palette(self, mode: ThemeMode) -> &'static Palette {
        match (self, mode) {
            (ThemeKind::Grass, ThemeMode::Light) => &GRASS,
            (ThemeKind::Grass, ThemeMode::Dark) => &GRASS_DARK,
            (ThemeKind::End, ThemeMode::Light) => &END,
            (ThemeKind::End, ThemeMode::Dark) => &END_DARK,
            (ThemeKind::Nether, ThemeMode::Light) => &NETHER,
            (ThemeKind::Nether, ThemeMode::Dark) => &NETHER_DARK,
            (ThemeKind::Ice, ThemeMode::Light) => &ICE,
            (ThemeKind::Ice, ThemeMode::Dark) => &ICE_DARK,
            (ThemeKind::Grass, ThemeMode::System) => &GRASS,
            (ThemeKind::End, ThemeMode::System) => &END,
            (ThemeKind::Nether, ThemeMode::System) => &NETHER,
            (ThemeKind::Ice, ThemeMode::System) => &ICE,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            ThemeKind::Grass => "grass",
            ThemeKind::End => "end",
            ThemeKind::Nether => "nether",
            ThemeKind::Ice => "ice",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "end" => ThemeKind::End,
            "nether" => ThemeKind::Nether,
            "ice" => ThemeKind::Ice,
            _ => ThemeKind::Grass,
        }
    }

    pub fn all() -> [ThemeKind; 4] {
        [
            ThemeKind::Grass,
            ThemeKind::End,
            ThemeKind::Nether,
            ThemeKind::Ice,
        ]
    }
}

pub mod color {
    pub const TRANSPARENT: u32 = 0x00000000;
    pub const OVERLAY_35: u32 = 0x00000059;
    pub const WHITE: u32 = 0xFFFFFFFF;
    pub const WHITE_50: u32 = 0xFFFFFF80;
}

pub mod spacing {
    pub const N2: f32 = 2.0;
    pub const N3: f32 = 3.0;
    pub const N4: f32 = 4.0;
    pub const N5: f32 = 5.0;
    pub const N6: f32 = 6.0;
    pub const N7: f32 = 7.0;
    pub const N8: f32 = 8.0;
    pub const N9: f32 = 9.0;
    pub const N10: f32 = 10.0;
    pub const N11: f32 = 11.0;
    pub const N12: f32 = 12.0;
    pub const N13: f32 = 13.0;
    pub const N14: f32 = 14.0;
    pub const N16: f32 = 16.0;
    pub const N18: f32 = 18.0;
    pub const N20: f32 = 20.0;
    pub const N24: f32 = 24.0;
    pub const N28: f32 = 28.0;
    pub const N32: f32 = 32.0;
    pub const N40: f32 = 40.0;
}

pub mod radius {
    pub const XXS: f32 = 3.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 12.0;
    pub const XL: f32 = 16.0;
    pub const FULL: f32 = 999.0;
}

pub mod size {
    pub const TITLEBAR: f32 = 48.0;
    pub const WINDOW_W: f32 = 1008.0;
    pub const WINDOW_H: f32 = 648.0;
    pub const LAUNCH_SIDEBAR_RATIO: f32 = 0.35;
    pub const LAUNCH_SIDEBAR_MIN_W: f32 = 280.0;
    pub const LAUNCH_SIDEBAR_MAX_W: f32 = 400.0;
    pub const WINDOW_MIN_W: f32 = 900.0;
    pub const WINDOW_MIN_H: f32 = 560.0;
    pub const PAGE_NAV_RATIO: f32 = 0.18;
    pub const PAGE_NAV_MIN_W: f32 = 160.0;
    pub const PAGE_NAV_MAX_W: f32 = 220.0;
    pub const DETAIL_NAV_RATIO: f32 = 0.24;
    pub const DETAIL_NAV_MIN_W: f32 = 200.0;
    pub const DETAIL_RAIL_RATIO: f32 = 0.05;
    pub const DETAIL_RAIL_MIN_W: f32 = 44.0;
    pub const DETAIL_RAIL_MAX_W: f32 = 56.0;
    pub const SETTINGS_BODY_PY: f32 = 20.0;
    pub const FORM_LABEL_W: f32 = 150.0;
    pub const SKIN_STAGE_MIN_W: f32 = 280.0;
    pub const SKIN_STAGE_MAX_W: f32 = 520.0;
    pub const THEME_EDITOR_RAIL_MIN_W: f32 = 300.0;
    pub const THEME_EDITOR_RAIL_MAX_W: f32 = 420.0;
    pub const THEME_PREVIEW_SIDEBAR_MIN_W: f32 = 84.0;
    pub const THEME_PREVIEW_SIDEBAR_MAX_W: f32 = 132.0;
    pub const LOGO_H: f32 = 30.0;
    pub const WINDOW_CONTROL: f32 = 30.0;
    pub const AVATAR: f32 = 96.0;
    pub const AUTH_BODY_H: f32 = 64.0;
    pub const INPUT_ROW_W: f32 = 234.0;
    pub const ICON_BOX: f32 = 20.0;
    pub const ICON_BOX_MD: f32 = 26.0;
    pub const ICON_BOX_LG: f32 = 24.0;
    pub const ICON_BOX_XL: f32 = 30.0;
    pub const ICON_ACTION: f32 = 22.0;
    pub const ICON_XS: f32 = 12.0;
    pub const ICON_SM: f32 = 14.0;
    pub const ICON_MD: f32 = 16.0;
    pub const ICON_XL: f32 = 18.0;
    pub const ICON_2XL: f32 = 48.0;
    pub const ICON_LG: f32 = 40.0;
    pub const LOGO_ICON: f32 = 15.0;
    pub const DETAIL_RAIL_W: f32 = 44.0;
    pub const ONLINE_HEADER_H: f32 = 38.0;
    pub const ONLINE_POP_MAX_H: f32 = 430.0;
    pub const ROOM_LABEL_W: f32 = 64.0;
    pub const PANEL_SM_W: f32 = 180.0;
    pub const PANEL_MD_W: f32 = 220.0;
    pub const SERVER_SELECT_W: f32 = 220.0;
    pub const PRESET_LABEL_MAX_W: f32 = 160.0;
    pub const PRESET_LABEL_W: f32 = 140.0;
    pub const INPUT_H: f32 = 30.0;
    pub const INPUT_H_LG: f32 = 32.0;
    pub const STATUS_DOT: f32 = 8.0;
    pub const PAINT_TOOL: f32 = 32.0;
    pub const BUTTON_H: f32 = 32.0;
    pub const BUTTON_H_SM: f32 = 24.0;
    pub const ROW_H: f32 = 28.0;
    pub const MEM_LABEL_H: f32 = 16.0;
    pub const MEM_BAR_H: f32 = 10.0;
    pub const ARG_LIST_OFFSET: f32 = 96.0;
    pub const SETTING_SELECT_W: f32 = 140.0;
    pub const SETTING_SELECT_W_LG: f32 = 150.0;
    pub const LABEL_W: f32 = 160.0;
    pub const LABEL_W_SM: f32 = 130.0;
    pub const SMALL_BUTTON: f32 = 28.0;
    pub const HINT_OFFSET: f32 = 126.0;
    pub const VALUE_W: f32 = 86.0;
    pub const LOG_VIEW_MAX_H: f32 = 340.0;
    pub const LOG_VIEW_MIN_H: f32 = 120.0;
    pub const HERO_ICON: f32 = 64.0;
    pub const UPDATE_NOTICE_MAX_W: f32 = 260.0;
    pub const HINT_ROW_H: f32 = 26.0;
    pub const CARD_ICON: f32 = 52.0;
    pub const CARD_ICON_FEATURED: f32 = 60.0;
    pub const CREDIT_ICON_BOX: f32 = 32.0;
    pub const CONTROL_H: f32 = 34.0;
    pub const ICON_BOX_2XL: f32 = 56.0;
}

pub mod font {
    pub const XXS: f32 = 10.0;
    pub const XS: f32 = 11.0;
    pub const SM: f32 = 12.0;
    pub const BASE: f32 = 13.0;
    pub const MD: f32 = 14.0;
    pub const LG: f32 = 15.0;
    pub const XL: f32 = 16.0;
    pub const XXL: f32 = 18.0;
    pub const XXXL: f32 = 20.0;
    pub const DISPLAY: f32 = 26.0;
    pub const LH_TIGHT: f32 = 1.4;
    pub const LH_NORMAL: f32 = 1.5;
    pub const LH_CODE: f32 = 1.55;
    pub const LH_RELAXED: f32 = 1.6;
    pub const LH_LOOSE: f32 = 1.7;
}

pub mod motion {
    use std::time::Duration;

    pub const FAST: Duration = Duration::from_millis(150);
    pub const NORMAL: Duration = Duration::from_millis(200);
    pub const SLOW: Duration = Duration::from_millis(300);

    /// smoothstep：0..1 的 ease-in-out，用于透明度补间。
    pub fn ease(t: f32) -> f32 {
        t * t * (3.0 - 2.0 * t)
    }
}

/// 界面字体：与 Tauri 版的三端中文栈保持一致。
pub(crate) fn ui_font_family() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "Microsoft YaHei"
    }
    #[cfg(target_os = "macos")]
    {
        "PingFang SC"
    }
    #[cfg(target_os = "linux")]
    {
        "Noto Sans CJK SC"
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        "sans-serif"
    }
}
