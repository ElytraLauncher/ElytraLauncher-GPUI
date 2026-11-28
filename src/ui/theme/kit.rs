//! gpui-kit 全局主题桥接：Palette 是唯一颜色来源，这里负责同步给组件库。
//! 使用 `Theme::update` 而不是 `global_mut`，让 colors、tokens 与 Base 投影保持一致。

use gpui_kit::*;

use crate::ui::theme::*;

/// 把自研 Palette 同步到 gpui-kit 的全局 Theme。
/// 主题切换动画每帧调用，库控件与自绘 UI 同步渐变。
pub(crate) fn sync(palette: &Palette, mode: ThemeMode, cx: &mut App) {
    let kit_mode = match mode {
        ThemeMode::Light | ThemeMode::System => gpui_kit::component::ThemeMode::Light,
        ThemeMode::Dark => gpui_kit::component::ThemeMode::Dark,
    };
    if gpui_kit::component::Theme::global(cx).mode != kit_mode {
        gpui_kit::component::Theme::update(cx, |theme| {
            theme.mode = kit_mode;
        });
    }
    gpui_kit::component::Theme::update(cx, |theme| {
        theme.colors.background = rgba(palette.surface_card).into();
        theme.colors.foreground = rgba(palette.text_primary).into();
        theme.colors.border = rgba(palette.border_default).into();
        theme.colors.input = rgba(palette.border_default).into();
        theme.colors.ring = rgba(palette.brand).into();
        theme.colors.primary = rgba(palette.brand).into();
        theme.colors.primary_hover = rgba(palette.brand_dark).into();
        theme.colors.primary_active = rgba(palette.brand_dark).into();
        theme.colors.primary_foreground = rgba(palette.text_inverse).into();
        theme.colors.accent = rgba(palette.brand_bg).into();
        theme.colors.accent_foreground = rgba(palette.brand).into();
        theme.colors.secondary = rgba(palette.surface_card).into();
        theme.colors.secondary_foreground = rgba(palette.text_secondary).into();
        theme.colors.muted = rgba(palette.surface_hover).into();
        theme.colors.muted_foreground = rgba(palette.text_tertiary).into();
        theme.colors.danger = rgba(palette.danger).into();
        theme.colors.danger_foreground = rgba(palette.text_inverse).into();
        theme.colors.success = rgba(palette.success).into();
        theme.colors.warning = rgba(palette.warning).into();
        theme.colors.link = rgba(palette.brand).into();
        theme.colors.link_hover = rgba(palette.brand_dark).into();
        theme.colors.selection = rgba(palette.brand_bg).into();
        theme.colors.caret = rgba(palette.brand).into();
        theme.colors.scrollbar = rgba(color::TRANSPARENT).into();
        theme.colors.scrollbar_thumb = rgba(palette.border_strong).into();
        theme.colors.scrollbar_thumb_hover = rgba(palette.text_tertiary).into();
        theme.colors.slider_bar = rgba(palette.brand).into();
        theme.colors.slider_thumb = rgba(palette.text_inverse).into();
        theme.colors.button = rgba(palette.surface_card).into();
        theme.colors.button_hover = rgba(palette.surface_hover).into();
        theme.colors.button_active = rgba(palette.border_default).into();
        theme.colors.button_foreground = rgba(palette.text_primary).into();
        theme.colors.button_primary = rgba(palette.brand).into();
        theme.colors.button_primary_hover = rgba(palette.brand_dark).into();
        theme.colors.button_primary_active = rgba(palette.brand_dark).into();
        theme.colors.button_primary_foreground = rgba(palette.text_inverse).into();
        theme.colors.button_secondary = rgba(palette.surface_card).into();
        theme.colors.button_secondary_hover = rgba(palette.surface_hover).into();
        theme.colors.button_secondary_active = rgba(palette.border_default).into();
        theme.colors.button_secondary_foreground = rgba(palette.text_secondary).into();
        theme.colors.button_danger = rgba(palette.danger).into();
        theme.colors.button_danger_hover = rgba(palette.danger).into();
        theme.colors.button_danger_active = rgba(palette.danger).into();
        theme.colors.button_danger_foreground = rgba(palette.text_inverse).into();
        theme.colors.button_success = rgba(palette.success).into();
        theme.colors.button_success_hover = rgba(palette.success).into();
        theme.colors.button_success_active = rgba(palette.success).into();
        theme.colors.button_success_foreground = rgba(palette.text_inverse).into();
        theme.colors.button_warning = rgba(palette.warning).into();
        theme.colors.button_warning_hover = rgba(palette.warning).into();
        theme.colors.button_warning_active = rgba(palette.warning).into();
        theme.colors.button_warning_foreground = rgba(palette.text_inverse).into();
        theme.colors.button_info = rgba(palette.brand).into();
        theme.colors.button_info_hover = rgba(palette.brand_dark).into();
        theme.colors.button_info_active = rgba(palette.brand_dark).into();
        theme.colors.button_info_foreground = rgba(palette.text_inverse).into();
        theme.colors.info = rgba(palette.brand_bg).into();
        theme.colors.info_hover = rgba(palette.brand_bg).into();
        theme.colors.info_active = rgba(palette.brand_bg).into();
        theme.colors.info_foreground = rgba(palette.brand).into();
        theme.colors.danger_hover = rgba(palette.danger).into();
        theme.colors.danger_active = rgba(palette.danger).into();
        theme.colors.success_hover = rgba(palette.success).into();
        theme.colors.success_active = rgba(palette.success).into();
        theme.colors.warning_hover = rgba(palette.warning).into();
        theme.colors.warning_active = rgba(palette.warning).into();
        theme.colors.link_active = rgba(palette.brand_dark).into();
        theme.colors.popover = rgba(palette.surface_card).into();
        theme.colors.popover_foreground = rgba(palette.text_primary).into();
        theme.colors.list = rgba(palette.surface_card).into();
        theme.colors.list_hover = rgba(palette.surface_hover).into();
        theme.colors.list_active = rgba(palette.brand_bg).into();
        theme.colors.list_active_border = rgba(palette.brand).into();
        theme.colors.list_even = rgba(palette.surface_page).into();
        theme.colors.list_head = rgba(palette.surface_hover).into();
        theme.colors.tab = rgba(palette.surface_card).into();
        theme.colors.tab_active = rgba(palette.brand_bg).into();
        theme.colors.tab_active_foreground = rgba(palette.brand).into();
        theme.colors.tab_bar = rgba(palette.border_default).into();
        theme.colors.tab_bar_segmented = rgba(palette.surface_hover).into();
        theme.colors.tab_foreground = rgba(palette.text_secondary).into();
        theme.colors.switch = rgba(palette.brand).into();
        theme.colors.switch_thumb = rgba(palette.text_inverse).into();
        theme.colors.progress_bar = rgba(palette.brand).into();
        theme.colors.overlay = rgba(palette.overlay).into();
        theme.colors.window_border = rgba(palette.border_default).into();
        theme.colors.sidebar = rgba(palette.surface_card).into();
        theme.colors.sidebar_foreground = rgba(palette.text_secondary).into();
        theme.colors.sidebar_border = rgba(palette.border_default).into();
        theme.colors.sidebar_accent = rgba(palette.brand_bg).into();
        theme.colors.sidebar_accent_foreground = rgba(palette.brand).into();
        theme.colors.sidebar_primary = rgba(palette.brand).into();
        theme.colors.sidebar_primary_foreground = rgba(palette.text_inverse).into();
        theme.colors.title_bar = rgba(palette.surface_card).into();
        theme.colors.title_bar_border = rgba(palette.border_default).into();
        theme.colors.status_bar = rgba(palette.surface_card).into();
        theme.colors.status_bar_border = rgba(palette.border_default).into();
        theme.colors.table = rgba(palette.surface_card).into();
        theme.colors.table_hover = rgba(palette.surface_hover).into();
        theme.colors.table_active = rgba(palette.brand_bg).into();
        theme.colors.table_active_border = rgba(palette.brand).into();
        theme.colors.table_even = rgba(palette.surface_page).into();
        theme.colors.table_head = rgba(palette.surface_hover).into();
        theme.colors.table_head_foreground = rgba(palette.text_secondary).into();
        theme.colors.table_foot = rgba(palette.surface_card).into();
        theme.colors.table_foot_foreground = rgba(palette.text_secondary).into();
        theme.colors.table_row_border = rgba(palette.border_default).into();
        theme.colors.skeleton = rgba(palette.surface_hover).into();
        theme.colors.drag_border = rgba(palette.brand).into();
        theme.colors.drop_target = rgba(palette.brand_bg).into();
        theme.colors.accordion = rgba(palette.surface_card).into();
        theme.colors.group_box = rgba(palette.surface_card).into();
        theme.colors.group_box_foreground = rgba(palette.text_primary).into();
        theme.colors.description_list_label = rgba(palette.surface_hover).into();
        theme.colors.description_list_label_foreground = rgba(palette.text_primary).into();
        theme.font_family = ui_font_family().into();
        theme.radius = px(radius::SM);
        theme.radius_lg = px(radius::LG);
        // Linux 客户端装饰由 gpui-component 的 WindowBorder 绘制；默认 0 会让窗体与阴影成方角。
        theme.window_radius = px(radius::LG);
        theme.focus_ring = false;
        theme.scrollbar_mode = gpui_kit::base::ScrollbarMode::Hover;
    });
}
