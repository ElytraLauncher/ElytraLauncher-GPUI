use super::*;
use crate::ui::ds::hover;

const START_BUTTON_H: f32 = 40.0;
const START_BUTTON_PX: f32 = 40.0;
const ROW_MIN_H: f32 = 52.0;
const ROW_ICON_SIZE: f32 = 36.0;

impl Shell {
    pub(crate) fn vanilla_card_title(&self, title: String) -> AnyElement {
        Text::new(title)
            .size(TextSize::Md)
            .weight(FontWeight::SEMIBOLD)
            .tone(TextTone::Primary)
            .flex()
            .items_center()
            .px(px(spacing::N16))
            .py(px(spacing::N12))
            .into_any_element()
    }

    pub(crate) fn vanilla_row(
        &self,
        version: &VersionMeta,
        subtitle: String,
        icon: &'static str,
        row_key: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = version.id.clone();
        let click_id = id.clone();
        hover_row(
            SharedString::from(format!("vanilla-row-{row_key}-{id}")),
            cx,
        )
        .flex()
        .w_full()
        .min_h(px(ROW_MIN_H))
        .mb(px(spacing::N2))
        .items_center()
        .gap(px(spacing::N12))
        .px(px(spacing::N16))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, window, cx| {
            hover::reset_all(cx);
            this.open_vanilla_detail(click_id.clone(), window, cx);
        }))
        .child(
            img(icon)
                .size(px(ROW_ICON_SIZE))
                .rounded(px(radius::XS))
                .object_fit(ObjectFit::Contain),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .flex_1()
                .min_w(px(0.))
                .child(
                    Text::new(id)
                        .size(TextSize::Lg)
                        .weight(FontWeight::SEMIBOLD)
                        .tone(TextTone::Primary),
                )
                .child(
                    Text::new(subtitle)
                        .size(TextSize::Sm)
                        .tone(TextTone::Tertiary),
                ),
        )
        .into_any_element()
    }

    pub(crate) fn vanilla_start_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.install.vd_install_busy;
        let disabled = busy || self.install.fabric_api_unready();
        DsButton::new("vd-install")
            .primary()
            .h(px(START_BUTTON_H))
            .px(px(START_BUTTON_PX))
            .rounded(px(radius::LG))
            .text_size(px(font::MD))
            .font_weight(FontWeight::SEMIBOLD)
            .disabled(disabled)
            .opacity(if disabled { 0.6 } else { 1.0 })
            .on_click(cx.listener(|this, _, window, cx| this.install_vanilla(window, cx)))
            .label(if busy {
                t!("settings.loader.installingShort").to_string()
            } else {
                t!("download.vanilla.startDownload").to_string()
            })
            .into_any_element()
    }
}
