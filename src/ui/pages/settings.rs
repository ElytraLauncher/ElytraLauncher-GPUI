use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::theme::*;

impl Shell {
    pub(crate) fn settings_page(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_1()
            .h_full()
            .bg(rgba(self.palette.surface_page))
            .p(px(spacing::XXL))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::LG))
                    .child(self.section_title(t!("settings.title").to_string()))
                    .child(self.language_row(cx))
                    .child(self.theme_row(cx))
                    .child(self.ime_probe())
                    .child(self.system_probe(cx)),
            )
            .into_any_element()
    }
}
