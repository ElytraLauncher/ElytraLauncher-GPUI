use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

mod account;

impl Shell {
    pub(crate) fn launch_page(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("launch-sidebar")
                    .w(px(size::WINDOW_W * size::LAUNCH_SIDEBAR_RATIO))
                    .min_w(px(size::LAUNCH_SIDEBAR_MIN_W))
                    .max_w(px(size::LAUNCH_SIDEBAR_MAX_W))
                    .h_full()
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .bg(rgba(self.palette.surface_card))
                    .border_r_1()
                    .border_color(rgba(self.palette.border_default))
                    .px(px(spacing::N24))
                    .py(px(spacing::N20))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            if this.accounts.offline_open {
                                this.close_offline(cx);
                            }
                            window.blur(cx);
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N16))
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
                    .p(px(spacing::N16))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            if this.accounts.offline_open {
                                this.close_offline(cx);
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
