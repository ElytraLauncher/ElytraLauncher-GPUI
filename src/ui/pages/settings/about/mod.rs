//! 关于页：版本、更新、致谢与许可。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

mod credits;
mod hero;
mod license;
mod update;

impl Shell {
    pub(crate) fn settings_about_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let version = env!("CARGO_PKG_VERSION");
        let copy_info = format!("Elytra Launcher {version}");
        let update = self.about_update(cx);
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N18))
            .pb(px(spacing::N8))
            .child(self.about_hero(update, copy_info, cx))
            .child(self.about_credits(cx))
            .child(self.about_license_card(cx))
            .into_any_element()
    }
}
