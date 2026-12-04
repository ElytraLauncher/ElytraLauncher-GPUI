//! 下载设置：来源模式、网络、并发限速与 CurseForge Key。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::ds::feedback::{AlertTone, status_line};
use crate::ui::format::format_error_text;

mod curseforge;
mod network;
mod source;

impl Shell {
    pub(crate) fn settings_download_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        self.settings_card(
            t!("settings.download.title").to_string(),
            t!("settings.download.subtitle").to_string(),
            div()
                .flex()
                .flex_col()
                .children(self.download_source_rows(cx))
                .children(self.download_curseforge_rows(cx))
                .children(self.download_network_rows(cx))
                .child(if let Some(error) = &self.download.error {
                    status_line(self, AlertTone::Danger, format_error_text(error), None)
                } else {
                    div().into_any_element()
                })
                .into_any_element(),
        )
    }
}
