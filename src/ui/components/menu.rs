//! 下拉菜单：触发器 + 锚定浮层，统一按触发器窗口坐标定位并隔离下层滚动。

use gpui_kit::base::ElementExt as _;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::components::popover::{
    AnchoredPanel, PANEL_PRIORITY, PanelAlign, PanelSurface, anchored_panel, panel_min_width,
    panel_surface, popup_anchor_visible, track_popup_anchor,
};
use crate::ui::theme::*;

/// 把触发器与菜单面板组合成一个相对容器。
pub(crate) fn dropdown(
    shell: &Shell,
    id: SharedString,
    open: bool,
    closing: bool,
    trigger: impl IntoElement + 'static,
    items: Vec<AnyElement>,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let anchor = shell.popup_anchor.get(&id).copied().unwrap_or_default();
    let visible = popup_anchor_visible(shell, &id);
    let panel_id = SharedString::from(format!("menu-panel-{id}"));
    let anim_id = SharedString::from(if open {
        format!("menu-pop-{id}")
    } else {
        format!("menu-pop-out-{id}")
    });
    let panel = panel_surface(
        shell,
        PanelSurface {
            id: panel_id,
            width: None,
            min_width: Some(panel_min_width(anchor, 160.)),
            max_width: None,
            max_height: 240.,
            padding: spacing::N4,
            radius: radius::SM,
            gap: spacing::N2,
        },
    )
    .children(items)
    .with_animation(
        anim_id,
        Animation::new(motion::FAST).with_easing(motion::ease),
        move |el, delta| {
            if open {
                el.opacity(delta)
            } else {
                el.opacity(1.0 - delta)
            }
        },
    );

    let mut root = div()
        .relative()
        .on_prepaint(track_popup_anchor(id, open, cx))
        .child(trigger);
    if (open || closing) && visible {
        root = root.child(anchored_panel(AnchoredPanel {
            align: PanelAlign::Start,
            anchor,
            body: panel.into_any_element(),
            priority: PANEL_PRIORITY,
        }));
    }
    root.into_any_element()
}
