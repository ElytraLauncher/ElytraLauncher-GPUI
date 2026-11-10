use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn tasks_page(&self, _cx: &mut Context<Self>) -> AnyElement {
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
                    .child(self.section_title(t!("nav.downloadDetail").to_string()))
                    .child(self.placeholder_card(
                        t!("placeholder.content").to_string(),
                        t!("placeholder.pending").to_string(),
                    )),
            )
            .into_any_element()
    }
}
