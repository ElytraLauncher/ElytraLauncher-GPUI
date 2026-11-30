//! 游戏目录行：名称 + 路径 + hover 菜单按钮，供实例管理左侧列表复用。

use crate::ui::ds::hover;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::menu::{Menu, MenuItem, OpenHandler};
use gpui_kit::assets::IconName;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::ds::surface::{hover_row, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

pub(crate) struct GameDirRowSpec {
    pub id: SharedString,
    pub name: String,
    pub path: String,
    pub active: bool,
    pub menu_open: bool,
    pub menu_items: Vec<MenuItem>,
    pub on_menu_open_change: Option<OpenHandler>,
}

/// 单击选中目录；右侧省略号或右键打开目录菜单。
pub(crate) fn game_dir_row(
    _shell: &Shell,
    spec: GameDirRowSpec,
    on_select: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_context: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    cx: &Context<Shell>,
) -> AnyElement {
    let (hovered, _) = hover::status(spec.id.clone(), cx);
    let card = selectable_card(spec.id.clone(), spec.active, cx);
    // 菜单打开时行内挂着延迟绘制的浮层：行 hover 动画会缓存子树，
    // 导致浮层在开关动画帧间丢失；此期间用即时配色。
    let row = if spec.menu_open { card.flat() } else { card };
    let row = row
        .border_0()
        .relative()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .px(px(spacing::N10))
        .py(px(spacing::N9))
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
                    Text::new(spec.name)
                        .size(TextSize::Base)
                        .weight(FontWeight::SEMIBOLD)
                        .overflow_hidden()
                        .text_ellipsis(),
                )
                .child(
                    Text::new(spec.path)
                        .size(TextSize::Xs)
                        .tone(TextTone::Tertiary)
                        .overflow_hidden()
                        .text_ellipsis(),
                ),
        );

    if hovered || spec.menu_open {
        let menu_id = SharedString::from(format!("{}-menu", spec.id));
        let trigger = hover_row(menu_id.clone(), cx)
            .flex_none()
            .size(px(size::ICON_BOX_MD))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::SM))
            .cursor_pointer()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                Icon::new(IconName::Ellipsis)
                    .size(px(size::ICON_SM))
                    .tone(TextTone::Tertiary),
            );

        let mut menu = Menu::new(menu_id, trigger, spec.menu_items).open(spec.menu_open);
        if let Some(handler) = spec.on_menu_open_change {
            menu = menu.on_open_change(move |open, window, cx| handler(open, window, cx));
        }
        row.child(menu)
    } else {
        row
    }
    .into_any_element()
}
