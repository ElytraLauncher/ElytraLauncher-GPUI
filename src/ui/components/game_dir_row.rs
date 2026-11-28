//! 游戏目录行：名称 + 路径 + hover 菜单按钮，供实例管理左侧列表复用。

use gpui_kit::assets::IconName;
use gpui_kit::base::ElementExt as _;
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::components::popover::track_popup_anchor;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

pub(crate) struct GameDirRowSpec {
    pub id: SharedString,
    pub name: String,
    pub path: String,
    pub active: bool,
    pub menu_open: bool,
    /// 目录菜单的锚点键；与菜单使用同一 id。
    pub menu_anchor: Option<SharedString>,
    pub menu: Option<AnyElement>,
}

/// 单击选中目录；右侧省略号或右键打开目录菜单。
pub(crate) fn game_dir_row(
    shell: &Shell,
    spec: GameDirRowSpec,
    on_select: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_menu: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_context: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    cx: &Context<Shell>,
) -> AnyElement {
    let hovered = shell
        .hover_states
        .get(&spec.id)
        .map(|state| state.hovered)
        .unwrap_or(false);
    let bg = if spec.active {
        shell.palette.brand_bg
    } else {
        color::TRANSPARENT
    };
    let hover_bg = if spec.active {
        shell.palette.brand_bg
    } else {
        shell.palette.surface_hover
    };
    let menu_id = SharedString::from(format!("{}-menu", spec.id));
    let row = shell
        .hoverable(
            spec.id,
            HoverConfig::new().bg(bg, hover_bg).radius(radius::SM),
            cx,
        )
        .relative()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .px(px(spacing::N10))
        .py(px(spacing::N9))
        .rounded(px(radius::SM))
        .cursor_pointer()
        .on_click(on_select)
        .on_mouse_down(MouseButton::Right, on_context)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(shell.palette.text_primary))
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(spec.name),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(shell.palette.text_tertiary))
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(spec.path),
                ),
        );
    let row = if hovered || spec.menu_open {
        row.child(
            shell
                .hoverable(
                    menu_id,
                    HoverConfig::new()
                        .bg(color::TRANSPARENT, shell.palette.surface_hover)
                        .fg(shell.palette.text_tertiary, shell.palette.text_primary)
                        .radius(radius::SM),
                    cx,
                )
                .flex_none()
                .size(px(size::ICON_BOX_MD))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(on_menu)
                .child(Icon::new(IconName::Ellipsis).size(px(size::ICON_SM))),
        )
    } else {
        row
    };
    let row = if let Some(menu_anchor) = spec.menu_anchor {
        row.on_prepaint(track_popup_anchor(menu_anchor, spec.menu_open, cx))
    } else {
        row
    };
    row.children(spec.menu).into_any_element()
}
