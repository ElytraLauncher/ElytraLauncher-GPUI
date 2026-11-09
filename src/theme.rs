//! 设计 token：主题、间距、圆角、尺寸、字号、动效。
//! 组件只引用 token，不写裸数值；新增视觉参数先在这里定义。

#![allow(dead_code)]

#[derive(Clone, Copy)]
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
    pub danger: u32,
    pub danger_bg: u32,
    pub success: u32,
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
    danger: 0xE5484DFF,
    danger_bg: 0xE5484D1F,
    success: 0x10B981FF,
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
    border_strong: 0xD2CBAEFF,
    text_primary: 0x241B45FF,
    text_secondary: 0x6B6580FF,
    text_tertiary: 0x9A93B0FF,
    danger: 0xE5484DFF,
    danger_bg: 0xE5484D1F,
    success: 0x10B981FF,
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
    danger: 0xE5484DFF,
    danger_bg: 0xE5484D1F,
    success: 0x10B981FF,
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
    danger: 0xE5484DFF,
    danger_bg: 0xE5484D1F,
    success: 0x10B981FF,
};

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
        danger: lerp_color(a.danger, b.danger, t),
        danger_bg: lerp_color(a.danger_bg, b.danger_bg, t),
        success: lerp_color(a.success, b.success, t),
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
    pub fn palette(self) -> &'static Palette {
        match self {
            ThemeKind::Grass => &GRASS,
            ThemeKind::End => &END,
            ThemeKind::Nether => &NETHER,
            ThemeKind::Ice => &ICE,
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
    pub const WHITE: u32 = 0xFFFFFFFF;
    pub const WHITE_DIM: u32 = 0xFFFFFFA6;
    pub const WHITE_FAINT: u32 = 0xFFFFFFB3;
    pub const WHITE_HOVER: u32 = 0xFFFFFF24;
    pub const WHITE_ACTIVE: u32 = 0xFFFFFF38;
    pub const LOGO_BG: u32 = 0xFFFFFFF2;
    pub const AVATAR_PLACEHOLDER: u32 = 0xE5E7EBFF;
}

pub mod spacing {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 20.0;
    pub const XXL: f32 = 24.0;
    pub const XXXL: f32 = 40.0;
}

pub mod radius {
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 10.0;
    pub const XL: f32 = 12.0;
    pub const FULL: f32 = 999.0;
}

pub mod size {
    pub const TITLEBAR: f32 = 48.0;
    pub const WINDOW_W: f32 = 1008.0;
    pub const WINDOW_H: f32 = 648.0;
    pub const LOGO_H: f32 = 30.0;
    pub const WINDOW_CONTROL: f32 = 30.0;
    pub const AVATAR: f32 = 96.0;
    pub const INPUT_ROW_W: f32 = 234.0;
    pub const ICON_BOX: f32 = 20.0;
    pub const ICON_BOX_MD: f32 = 26.0;
    pub const ICON_SM: f32 = 14.0;
    pub const ICON_MD: f32 = 16.0;
    pub const ICON_LG: f32 = 40.0;
    pub const BUTTON_H: f32 = 36.0;
}

pub mod font {
    pub const XS: f32 = 11.0;
    pub const SM: f32 = 12.0;
    pub const BASE: f32 = 13.0;
    pub const MD: f32 = 14.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 18.0;
}

pub mod motion {
    use std::time::Duration;

    pub const FAST: Duration = Duration::from_millis(160);
    pub const NORMAL: Duration = Duration::from_millis(220);
    pub const SLOW: Duration = Duration::from_millis(320);
    /// 标题栏/页面整体切换：对应原版 bar-slide 的 out-in 双段节奏
    pub const SWITCH: Duration = Duration::from_millis(200);

    /// smoothstep：0..1 的 ease-in-out，用于透明度/位移补间。
    pub fn ease(t: f32) -> f32 {
        t * t * (3.0 - 2.0 * t)
    }
}

// 兼容旧引用：窗口尺寸仍以顶层常量暴露
pub const WINDOW_W: f32 = size::WINDOW_W;
pub const WINDOW_H: f32 = size::WINDOW_H;
pub const TITLEBAR_H: f32 = size::TITLEBAR;
