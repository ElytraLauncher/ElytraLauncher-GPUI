use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

use crate::app::{Nav, Shell};
use crate::theme::*;
use crate::ui::motion::HoverConfig;

impl Shell {
    pub(crate) fn titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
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
            .child(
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
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(4.))
                    .children(Nav::all().map(|nav| self.nav_item(nav, self.active == nav, cx))),
            )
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
