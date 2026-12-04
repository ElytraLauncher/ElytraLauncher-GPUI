//! 外部登录设置：服务器、账号与自定义预设。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

mod helpers;
mod login;
mod presets;

impl Shell {
    pub(crate) fn settings_external_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N16))
            .child(self.external_login_card(cx))
            .child(self.external_presets_card(cx))
            .into_any_element()
    }
}
