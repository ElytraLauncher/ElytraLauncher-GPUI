//! 下拉菜单：触发器 + 锚定浮层，复用 select 的翻转/滚动隔离策略。

use gpui_kit::*;

use crate::app::Shell;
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
    if !open && !closing {
        return div().relative().child(trigger).into_any_element();
    }

    let above = shell.select_above.get(&id).copied().unwrap_or(false);
    let weak_shell = cx.entity().downgrade();
    let panel_id = SharedString::from(format!("menu-panel-{id}"));
    let anim_id = SharedString::from(if open {
        format!("menu-pop-{id}")
    } else {
        format!("menu-pop-out-{id}")
    });
    let panel = if above {
        div().absolute().bottom_full().mb(px(spacing::N4))
    } else {
        div().absolute().top_full().mt(px(spacing::N4))
    };
    let panel = panel
        .id(panel_id)
        .left(px(0.))
        .min_w(px(160.))
        .max_h(px(240.))
        .overflow_y_scroll()
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .p(px(spacing::N4))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .rounded(px(radius::SM))
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(spacing::N2))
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

    div()
        .relative()
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .on_children_prepainted({
            let key = id;
            move |bounds, window, cx| {
                let Some(trigger) = bounds.first() else {
                    return;
                };
                let above = trigger.bottom() + px(244.) > window.viewport_size().height;
                let key = key.clone();
                weak_shell
                    .update(cx, |this, cx| {
                        if this.select_above.get(&key).copied() == Some(above) {
                            return;
                        }
                        this.select_above.insert(key, above);
                        cx.notify();
                    })
                    .ok();
            }
        })
        .child(trigger)
        .child(deferred(panel))
        .into_any_element()
}
