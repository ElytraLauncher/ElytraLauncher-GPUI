//! 把鼠标点击与 Enter/Space 统一成一次“激活”。

use std::rc::Rc;

use gpui_kit::*;

use crate::app::Shell;

pub(crate) trait ActivateExt {
    fn activate(
        self,
        cx: &Context<Shell>,
        handler: impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
    ) -> Self;
}

impl ActivateExt for Stateful<Div> {
    fn activate(
        self,
        cx: &Context<Shell>,
        handler: impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
    ) -> Self {
        on_activate(self, cx, handler)
    }
}

/// 给可聚焦元素同时挂上 on_click 和 Enter/Space。
pub(crate) fn on_activate(
    element: Stateful<Div>,
    cx: &Context<Shell>,
    handler: impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
) -> Stateful<Div> {
    let handler = Rc::new(handler);
    let click = handler.clone();
    let key = handler;
    element
        .on_click(cx.listener(move |this, _, window, cx| click(this, window, cx)))
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == "enter" || event.keystroke.key == "space" {
                cx.stop_propagation();
                key(this, window, cx);
            }
        }))
}
