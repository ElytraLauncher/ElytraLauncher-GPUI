use gpui_kit::*;

use crate::app::Shell;
use crate::theme::*;

impl Shell {
    pub(crate) fn launch_page(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .w(px(WINDOW_W * 0.35))
                    .min_w(px(280.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .bg(rgba(self.palette.surface_card))
                    .border_r_1()
                    .border_color(rgba(self.palette.border_default))
                    .px(px(24.))
                    .py(px(20.))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            if this.offline_open {
                                this.offline_open = false;
                                this.chevron_key += 1;
                            }
                            window.blur(cx);
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::LG))
                            .flex_1()
                            .child(self.account_card(cx))
                            .child(self.launch_area(cx)),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .bg(rgba(self.palette.surface_page))
                    .p(px(spacing::LG))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            if this.offline_open {
                                this.offline_open = false;
                                this.chevron_key += 1;
                            }
                            window.blur(cx);
                            cx.notify();
                        }),
                    )
                    .child(self.version_detail_card(cx)),
            )
            .into_any_element()
    }
}
