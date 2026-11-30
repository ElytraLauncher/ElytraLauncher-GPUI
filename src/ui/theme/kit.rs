//! gpui-kit 全局主题桥接：Palette 是唯一颜色来源，这里投影到 Base。
//! 只写 Base 会读取的字段，避免组件库的默认视觉残留。

use gpui_kit::base::{
    ColorTokens, RadiusTokens, ScrollbarMode, ScrollbarStyles, ScrollbarTheme, SemanticThemeTokens,
    ShadowTokens, SpacingTokens, TextStyleToken, Theme, ThemeAppearance, TypographyTokens,
};
use gpui_kit::*;

use crate::ui::theme::*;

pub(crate) fn sync(palette: &Palette, mode: ThemeMode, cx: &mut App) {
    ElytraTheme::set(cx, *palette, mode);
    crate::ui::ds::hover::install(cx);

    let appearance = match mode {
        ThemeMode::Dark => ThemeAppearance::Dark,
        ThemeMode::Light | ThemeMode::System => ThemeAppearance::Light,
    };

    let thumb: Hsla = rgba(palette.border_strong).into();
    let thumb_hover: Hsla = rgba(palette.text_tertiary).into();
    let thumb_active: Hsla = rgba(palette.text_secondary).into();
    let track: Hsla = rgba(color::TRANSPARENT).into();

    let mut theme = Theme::global(cx).clone();
    theme.appearance = appearance;
    theme.tokens = tokens(palette);
    theme.scrollbar = ScrollbarTheme::new()
        .with_mode(ScrollbarMode::Hover)
        .with_styles(
            ScrollbarStyles::default()
                .track(|style| style.bg(track))
                .track_hover(|style| style.bg(track))
                .track_active(|style| style.bg(track))
                .thumb(|style| style.bg(thumb).radius(px(radius::SM)))
                .thumb_hover(|style| style.bg(thumb_hover).radius(px(radius::SM)))
                .thumb_active(|style| style.bg(thumb_active).radius(px(radius::SM))),
        );
    theme.resizable.handle = Some(rgba(palette.border_default).into());
    theme.resizable.active_handle = Some(rgba(palette.brand).into());
    cx.set_global(theme);
    cx.refresh_windows();
}

pub(crate) fn tokens(palette: &Palette) -> SemanticThemeTokens {
    let mut colors = ColorTokens::default();
    colors.background = rgba(palette.surface_page).into();
    colors.foreground = rgba(palette.text_primary).into();
    colors.surface = rgba(palette.surface_card).into();
    colors.surface_foreground = rgba(palette.text_primary).into();
    colors.primary = rgba(palette.brand).into();
    colors.primary_foreground = rgba(palette.text_inverse).into();
    colors.secondary = rgba(palette.surface_card).into();
    colors.secondary_foreground = rgba(palette.text_secondary).into();
    colors.muted = rgba(palette.surface_hover).into();
    colors.muted_foreground = rgba(palette.text_tertiary).into();
    colors.accent = rgba(palette.brand_bg).into();
    colors.accent_foreground = rgba(palette.brand).into();
    colors.destructive = rgba(palette.danger).into();
    colors.destructive_foreground = rgba(palette.text_inverse).into();
    colors.border = rgba(palette.border_default).into();
    colors.input = rgba(palette.border_default).into();
    colors.ring = rgba(palette.brand).into();
    colors.selection = rgba(palette.brand_bg).into();

    let mut radius = RadiusTokens::default();
    radius.none = px(0.0);
    radius.sm = px(radius::SM);
    radius.md = px(radius::MD);
    radius.lg = px(radius::LG);
    radius.xl = px(radius::XL);
    radius.full = px(radius::FULL);

    let mut spacing = SpacingTokens::default();
    spacing.xxs = px(spacing::N2);
    spacing.xs = px(spacing::N4);
    spacing.sm = px(spacing::N8);
    spacing.md = px(spacing::N12);
    spacing.lg = px(spacing::N16);
    spacing.xl = px(spacing::N24);
    spacing.xxl = px(spacing::N32);

    let mut typography = TypographyTokens::default();
    typography.sans = ui_font_family().into();
    typography.mono = mono_font_family().into();
    typography.xs = text_style(font::XS, 16.0);
    typography.sm = text_style(font::SM, 18.0);
    typography.md = text_style(font::BASE, 20.0);
    typography.lg = text_style(font::XL, 24.0);
    typography.xl = text_style(font::XXL, 28.0);
    typography.mono_md = text_style(font::BASE, 20.0);

    let mut tokens = SemanticThemeTokens::default();
    tokens.colors = colors;
    tokens.radius = radius;
    tokens.spacing = spacing;
    tokens.typography = typography;
    let shadow: Hsla = rgba(palette.overlay).into();
    tokens.shadow = ShadowTokens::elevations(shadow.alpha(0.18));
    tokens
}

fn text_style(size: f32, line_height: f32) -> TextStyleToken {
    let mut style = TextStyleToken::default();
    style.size = px(size);
    style.line_height = px(line_height);
    style.weight = FontWeight::NORMAL;
    style
}

fn mono_font_family() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "Consolas"
    }
    #[cfg(target_os = "macos")]
    {
        "Menlo"
    }
    #[cfg(target_os = "linux")]
    {
        "DejaVu Sans Mono"
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        "monospace"
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Hsla, px, rgba};

    use super::tokens;
    use crate::ui::theme::{GRASS, GRASS_DARK, font, radius, spacing};

    #[test]
    fn base_projection_keeps_palette_and_scales() {
        let tokens = tokens(&GRASS);
        let background: Hsla = rgba(GRASS.surface_page).into();
        let primary: Hsla = rgba(GRASS.brand).into();

        assert_eq!(tokens.colors.background, background);
        assert_eq!(tokens.colors.primary, primary);
        assert_eq!(tokens.radius.md, px(radius::MD));
        assert_eq!(tokens.spacing.md, px(spacing::N12));
        assert_eq!(tokens.typography.md.size, px(font::BASE));
    }

    #[test]
    fn dark_palette_projects_dark_surfaces() {
        let light = tokens(&GRASS);
        let dark = tokens(&GRASS_DARK);

        assert_ne!(light.colors.background, dark.colors.background);
        assert_ne!(light.colors.foreground, dark.colors.foreground);
    }
}
