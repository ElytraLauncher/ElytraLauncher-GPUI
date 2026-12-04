use gpui_kit::*;

use crate::ui::theme::{ElytraTheme, Palette, color, lerp_color, radius};

/// 一组语义 hover 颜色；所有颜色都来自当前主题。
#[derive(Clone, Copy)]
pub(crate) struct HoverStyle {
    pub(crate) bg: Option<(u32, u32)>,
    pub(crate) border: Option<(u32, u32)>,
    pub(crate) fg: Option<(u32, u32)>,
    pub(crate) radius: f32,
}

impl HoverStyle {
    fn new(radius: f32) -> Self {
        Self {
            bg: None,
            border: None,
            fg: None,
            radius,
        }
    }

    pub(crate) fn row(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(color::TRANSPARENT, palette.surface_hover)
            .fg(palette.text_secondary, palette.brand)
    }

    pub(crate) fn card(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.surface_card, palette.surface_hover)
            .border(palette.border_default, palette.brand)
    }

    pub(crate) fn selectable(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        if active {
            Self::new(radius::SM)
                .bg(palette.brand_bg, palette.surface_hover)
                .border(palette.brand, palette.brand)
                .fg(palette.brand, palette.brand)
        } else {
            Self::new(radius::SM)
                .bg(color::TRANSPARENT, palette.surface_hover)
                .border(palette.border_default, palette.brand)
                .fg(palette.text_secondary, palette.brand)
        }
    }

    pub(crate) fn primary(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.brand, lerp_color(palette.brand, 0xFFFFFFFF, 0.10))
            .border(palette.brand, lerp_color(palette.brand, 0xFFFFFFFF, 0.10))
            .fg(palette.text_inverse, palette.text_inverse)
    }

    pub(crate) fn secondary(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.surface_card, palette.surface_hover)
            .border(palette.border_default, palette.brand)
            .fg(palette.text_secondary, palette.brand)
    }

    pub(crate) fn icon_neutral(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(
                if active {
                    palette.brand_bg
                } else {
                    color::TRANSPARENT
                },
                if active {
                    palette.brand_bg
                } else {
                    palette.surface_hover
                },
            )
            .fg(
                if active {
                    palette.brand
                } else {
                    palette.text_tertiary
                },
                if active {
                    palette.brand
                } else {
                    palette.text_primary
                },
            )
    }

    pub(crate) fn icon_brand(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(color::TRANSPARENT, palette.surface_hover)
            .fg(
                if active {
                    palette.brand
                } else {
                    palette.text_tertiary
                },
                palette.brand,
            )
    }

    pub(crate) fn titlebar(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(
                if active {
                    palette.titlebar_active
                } else {
                    color::TRANSPARENT
                },
                palette.titlebar_hover,
            )
            .fg(
                if active {
                    palette.titlebar_fg
                } else {
                    palette.titlebar_fg_dim
                },
                palette.titlebar_fg,
            )
    }

    fn bg(mut self, base: u32, hover: u32) -> Self {
        self.bg = Some((base, hover));
        self
    }

    fn border(mut self, base: u32, hover: u32) -> Self {
        self.border = Some((base, hover));
        self
    }

    fn fg(mut self, base: u32, hover: u32) -> Self {
        self.fg = Some((base, hover));
        self
    }
}

fn palette(cx: &App) -> Palette {
    ElytraTheme::global(cx).palette
}

pub(crate) fn titlebar_fg_dim(cx: &App) -> u32 {
    palette(cx).titlebar_fg_dim
}

pub(crate) fn logo_bg(cx: &App) -> u32 {
    palette(cx).logo_bg
}

pub(crate) fn logo_fg(cx: &App) -> u32 {
    palette(cx).logo_fg
}

impl HoverStyle {
    pub(crate) fn titlebar_close(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(color::TRANSPARENT, palette.titlebar_active)
            .fg(palette.titlebar_fg_dim, palette.titlebar_fg)
    }
}

impl HoverStyle {
    pub(crate) fn select_trigger(open: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.surface_card, palette.surface_card)
            .border(
                if open {
                    palette.brand
                } else {
                    palette.border_strong
                },
                palette.brand,
            )
    }

    pub(crate) fn input_frame(open: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.surface_page, palette.surface_page)
            .border(
                if open {
                    palette.brand
                } else {
                    palette.border_default
                },
                palette.brand,
            )
    }

    pub(crate) fn menu_item(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        if active {
            Self::new(radius::XS)
                .bg(palette.brand_bg, palette.brand_bg)
                .fg(palette.brand, palette.brand)
        } else {
            Self::new(radius::XS)
                .bg(color::TRANSPARENT, palette.surface_hover)
                .fg(palette.text_primary, palette.brand)
        }
    }
}

impl HoverStyle {
    pub(crate) fn static_card(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(palette.surface_card, palette.surface_card)
            .border(palette.border_default, palette.border_default)
    }

    pub(crate) fn static_ghost(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::SM)
            .bg(color::TRANSPARENT, color::TRANSPARENT)
            .fg(palette.text_secondary, palette.text_secondary)
    }
}

/// 给已有交互元素补文字色/边框色过渡；调用方负责 track 与背景层。
impl HoverStyle {
    pub(crate) fn avatar(cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::MD)
            .bg(color::TRANSPARENT, palette.surface_hover)
            .fg(palette.text_secondary, palette.brand)
    }
}

impl HoverStyle {
    pub(crate) fn segmented(active: bool, cx: &App) -> Self {
        let palette = palette(cx);
        Self::new(radius::XS)
            .bg(
                if active {
                    palette.brand_bg
                } else {
                    color::TRANSPARENT
                },
                palette.surface_hover,
            )
            .fg(
                if active {
                    palette.brand
                } else {
                    palette.text_secondary
                },
                palette.brand,
            )
    }
}
