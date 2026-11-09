use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::Input;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::theme::{color, *};
use crate::ui::controls;
use crate::utils::format::fmt_count;

impl Shell {
    pub(crate) fn download_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let body = if self.searching {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(font::BASE))
                .text_color(rgba(self.palette.text_tertiary))
                .child(t!("community.loading").to_string())
                .into_any_element()
        } else if let Some(error) = &self.search_error {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(font::SM))
                .text_color(rgba(self.palette.danger))
                .child(error.clone())
                .into_any_element()
        } else if self.search_results.is_empty() {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spacing::SM))
                .child(
                    Icon::new(IconName::Search)
                        .size(px(44.))
                        .text_color(rgba(self.palette.text_tertiary)),
                )
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .text_color(rgba(self.palette.text_secondary))
                        .child(t!("community.empty").to_string()),
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(spacing::SM))
                .overflow_hidden()
                .children(self.search_results.iter().take(20).map(|project| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::MD))
                        .p(px(spacing::SM))
                        .rounded(px(radius::MD))
                        .bg(rgba(self.palette.surface_card))
                        .border_1()
                        .border_color(rgba(self.palette.border_default))
                        .child(if let Some(url) = &project.icon_url {
                            img(url.clone())
                                .size(px(40.))
                                .rounded(px(radius::SM))
                                .object_fit(ObjectFit::Contain)
                                .into_any_element()
                        } else {
                            div()
                                .size(px(40.))
                                .rounded(px(radius::SM))
                                .bg(rgba(color::AVATAR_PLACEHOLDER))
                                .into_any_element()
                        })
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .child(
                                    div()
                                        .text_size(px(font::MD))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba(self.palette.text_primary))
                                        .child(project.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(font::SM))
                                        .text_color(rgba(self.palette.text_tertiary))
                                        .child(project.description.clone()),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_end()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .text_size(px(font::XS))
                                        .text_color(rgba(self.palette.text_tertiary))
                                        .child(
                                            t!(
                                                "community.downloads",
                                                count = fmt_count(project.downloads)
                                            )
                                            .to_string(),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(font::XS))
                                        .text_color(rgba(self.palette.brand))
                                        .child(project.project_type.clone()),
                                ),
                        )
                }))
                .into_any_element()
        };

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
                    .flex_1()
                    .min_h_0()
                    .child(self.section_title(t!("nav.download").to_string()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::SM))
                            .child(
                                div()
                                    .flex_1()
                                    .child(controls::text_field(self, &self.search_input)),
                            )
                            .child(
                                Button::new("community-search")
                                    .label(t!("common.action.search").to_string())
                                    .on_click(cx.listener(|this, _, _, cx| this.start_search(cx))),
                            ),
                    )
                    .child(body),
            )
            .into_any_element()
    }

    pub(crate) fn start_search(&mut self, cx: &mut Context<Self>) {
        let query = self.search_input.read(cx).value().to_string();
        if query.trim().is_empty() || self.searching {
            return;
        }
        self.searching = true;
        self.search_error = None;
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = crate::community::search_modrinth(&query, 20);
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await;
            this.update(cx, |this, cx| {
                this.searching = false;
                match result {
                    Ok(Ok(items)) => this.search_results = items,
                    Ok(Err(error)) => this.search_error = Some(error),
                    Err(_) => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
