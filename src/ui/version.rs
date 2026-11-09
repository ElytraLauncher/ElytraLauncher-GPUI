use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::theme::{font, radius};
use crate::ui::motion::HoverConfig;
use crate::versions::loader_title;

impl Shell {
    pub(crate) fn version_detail(&self) -> AnyElement {
        let Some(v) = self.selected.and_then(|i| self.versions.get(i)) else {
            return div()
                .p(px(14.))
                .rounded(px(8.))
                .bg(rgba(self.palette.surface_card))
                .border_1()
                .border_color(rgba(self.palette.border_default))
                .text_size(px(13.))
                .text_color(rgba(self.palette.text_tertiary))
                .child(t!("launch.noSelection").to_string())
                .into_any_element();
        };

        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(8.))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(self.palette.text_primary))
                    .child(v.id.clone()),
            )
            .child(self.kv(t!("launch.mcVersion").to_string(), v.mc_version.clone()))
            .child(self.kv(
                t!("launch.loader").to_string(),
                format!("{} {}", loader_title(&v.loader), v.loader_version),
            ))
            .child(self.kv(
                t!("launch.versionJson").to_string(),
                if v.has_json {
                    t!("launch.jsonReady").to_string()
                } else {
                    t!("launch.jsonMissing").to_string()
                },
            ))
            .into_any_element()
    }

    pub(crate) fn kv(
        &self,
        label: impl Into<SharedString>,
        value: impl Into<String>,
    ) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgba(self.palette.text_secondary))
                    .child(label.into()),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgba(self.palette.text_primary))
                    .child(value.into()),
            )
    }

    pub(crate) fn launch_area(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.and_then(|index| self.versions.get(index));
        let (label, subtitle) = match selected {
            Some(version) => (t!("launch.action.launch").to_string(), version.id.clone()),
            None => (
                t!("launch.action.downloadGame").to_string(),
                t!("launch.status.noVersion").to_string(),
            ),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .id("launch-game")
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(2.))
                    .p(px(16.))
                    .rounded(px(10.))
                    .bg(linear_gradient(
                        135.0,
                        LinearColorStop {
                            color: rgba(self.palette.brand).into(),
                            percentage: 0.0,
                        },
                        LinearColorStop {
                            color: rgba(self.palette.brand_light).into(),
                            percentage: 1.0,
                        },
                    ))
                    .text_color(rgba(0xFFFFFFFF))
                    .shadow_lg()
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.96))
                    .on_click(cx.listener(|this, _, _, cx| {
                        let name = this
                            .selected
                            .and_then(|index| this.versions.get(index))
                            .map(|version| version.id.clone())
                            .unwrap_or_default();
                        this.last_action = t!("launch.launchPlaceholder", name = name).to_string();
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(12.))
                            .child(Icon::new(IconName::Play).size(px(40.)))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .child(
                                        div()
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(label),
                                    )
                                    .child(div().text_size(px(12.)).opacity(0.8).child(subtitle)),
                            ),
                    ),
            )
            .child(
                self.hoverable(
                    "manage-instances",
                    HoverConfig::new()
                        .bg(self.palette.surface_card, self.palette.surface_card)
                        .border(self.palette.border_default, self.palette.brand)
                        .radius(radius::LG),
                    cx,
                )
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .py(px(12.))
                .rounded(px(radius::LG))
                .text_size(px(font::BASE))
                .text_color(rgba(self.palette.text_secondary))
                .cursor_pointer()
                .hover(|style| style.text_color(rgba(self.palette.brand)))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.last_action = t!("launch.action.selectVersion").to_string();
                    cx.notify();
                }))
                .child(Icon::new(IconName::LayoutGrid).size(px(15.)))
                .child(t!("launch.action.selectVersion").to_string()),
            )
    }
}
