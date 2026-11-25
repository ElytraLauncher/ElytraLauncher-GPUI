//! 搜索选择弹层：触发器内可含搜索框，面板统一负责锚定、翻转和滚动隔离。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

pub(crate) fn results_popup(
    shell: &Shell,
    id: SharedString,
    open: bool,
    closing: bool,
    trigger: impl IntoElement + 'static,
    rows: Vec<AnyElement>,
    cx: &mut Context<Shell>,
) -> AnyElement {
    if !open && !closing {
        return div().relative().w_full().child(trigger).into_any_element();
    }

    let above = shell.select_above.get(&id).copied().unwrap_or(false);
    let weak_shell = cx.entity().downgrade();
    let panel = if above {
        div().absolute().bottom_full().mb(px(spacing::N4))
    } else {
        div().absolute().top_full().mt(px(spacing::N4))
    };
    let panel = panel
        .id(SharedString::from(format!("combo-panel-{id}")))
        .left(px(0.))
        .right(px(0.))
        .max_h(px(240.))
        .overflow_y_scroll()
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .p(px(spacing::N4))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .rounded(px(radius::SM))
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(spacing::N2))
        .children(rows)
        .with_animation(
            SharedString::from(if open {
                format!("combo-pop-{id}")
            } else {
                format!("combo-pop-out-{id}")
            }),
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
        .w_full()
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
