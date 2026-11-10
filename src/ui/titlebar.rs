use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{Nav, Shell};
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let detail = self.active.is_detail();
        let left: AnyElement = if detail {
            self.hoverable(
                "titlebar-back",
                HoverConfig::new()
                    .bg(0x00000000, color::WHITE_HOVER)
                    .radius(radius::SM),
                cx,
            )
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(10.))
            .py(px(4.))
            .text_color(rgba(color::WHITE_FAINT))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| {
                this.active = Nav::Launch;
                cx.notify();
            }))
            .child(Icon::new(IconName::ArrowLeft).size(px(18.)))
            .child(
                div()
                    .text_size(px(font::MD))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("launch.action.selectVersion").to_string()),
            )
            .into_any_element()
        } else {
            div()
                .flex()
                .items_center()
                .px(px(10.))
                .h(px(size::LOGO_H))
                .rounded(px(6.))
                .bg(rgba(color::LOGO_BG))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            Icon::new(IconName::Feather)
                                .size(px(15.))
                                .text_color(rgba(self.palette.brand_dark)),
                        )
                        .child(
                            div()
                                .text_size(px(18.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgba(self.palette.brand_dark))
                                .child("Elytra"),
                        ),
                )
                .into_any_element()
        };

        div()
            .flex()
            .items_center()
            .h(px(TITLEBAR_H))
            .px(px(12.))
            .gap(px(16.))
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
            .shadow_sm()
            .window_control_area(WindowControlArea::Drag)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            .child(div().child(left).with_animation(
                SharedString::from(if detail {
                    "titlebar-detail"
                } else {
                    "titlebar-main"
                }),
                Animation::new(motion::SWITCH).with_easing(motion::ease),
                |el, delta| el.opacity(delta).ml(px(24.0 * (1.0 - delta))),
            ))
            .child(if detail {
                div().flex_1().into_any_element()
            } else {
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .children(Nav::all().map(|nav| self.nav_item(nav, self.active == nav, cx)))
                    .into_any_element()
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(self.window_button(IconName::Minus, false, cx))
                    .child(self.window_button(IconName::X, true, cx)),
            )
    }

    pub(crate) fn nav_item(&self, nav: Nav, active: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        self.hoverable(
            SharedString::from(format!("nav-{}", nav as u8)),
            HoverConfig::new()
                .bg(
                    if active {
                        color::WHITE_ACTIVE
                    } else {
                        0x00000000
                    },
                    color::WHITE_HOVER,
                )
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(14.))
        .py(px(6.))
        .rounded(px(6.))
        .cursor_pointer()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if active {
            rgba(0xFFFFFFFF)
        } else {
            rgba(color::WHITE_FAINT)
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _, _, cx| {
            this.active = nav;
            cx.notify();
        }))
        .child(Icon::new(nav.icon()).size(px(16.)))
        .child(nav.label())
    }

    pub(crate) fn window_button(
        &self,
        icon: IconName,
        close: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.hoverable(
            if close { "win-close" } else { "win-min" },
            HoverConfig::new()
                .bg(
                    0x00000000,
                    if close {
                        color::WHITE_ACTIVE
                    } else {
                        color::WHITE_HOVER
                    },
                )
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .justify_center()
        .size(px(size::WINDOW_CONTROL))
        .rounded(px(radius::SM))
        .cursor_pointer()
        .text_size(px(font::BASE))
        .text_color(rgba(color::WHITE_DIM))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |_, _, window, cx| {
            if close {
                cx.quit();
            } else {
                window.minimize_window();
            }
        }))
        .child(Icon::new(icon).size(px(12.)))
    }
}
