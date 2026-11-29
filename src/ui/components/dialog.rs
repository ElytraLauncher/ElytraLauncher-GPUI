//! 通用模态对话框：遮罩 + 居中卡片 + 标题 / 内容 / 底部按钮。

use gpui_kit::*;

use crate::ui::theme::*;

/// 对话框内容描述：标题、主体、底部按钮行。
pub(crate) struct DialogSpec {
    pub title: SharedString,
    pub body: AnyElement,
    pub footer: Vec<AnyElement>,
}

/// 渲染对话框浮层。`dismiss` 在点击遮罩时调用（通常用于关闭）；
/// `closing` 为 true 时播放收起动画（由调用方延迟移除）。
pub(crate) fn overlay(
    id: &'static str,
    closing: bool,
    spec: DialogSpec,
    _window: &Window,
    palette: &Palette,
    dismiss: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let separator = |top: bool| {
        let line = div()
            .absolute()
            .left(px(spacing::N20))
            .right(px(spacing::N20))
            .h(px(1.))
            .bg(rgba(palette.text_tertiary));
        if top { line.top_0() } else { line.bottom_0() }
    };
    let card = div()
        .w(px(440.))
        .bg(rgba(palette.surface_card))
        .rounded(px(radius::LG))
        .shadow_lg()
        .overflow_hidden()
        .flex()
        .flex_col()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .relative()
                .flex_none()
                .px(px(spacing::N20))
                .pt(px(spacing::N16))
                .pb(px(spacing::N14))
                .child(separator(false))
                .child(
                    div()
                        .text_size(px(font::XL))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgba(palette.brand))
                        .child(spec.title),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .overflow_hidden()
                .px(px(spacing::N20))
                .py(px(spacing::N18))
                .child(spec.body),
        )
        .child(
            div()
                .relative()
                .flex_none()
                .flex()
                .justify_end()
                .items_center()
                .gap(px(spacing::N8))
                .px(px(spacing::N20))
                .py(px(spacing::N14))
                .child(separator(true))
                .children(spec.footer),
        );
    let card = card.with_animation(
        SharedString::from(if closing {
            format!("dialog-card-out-{id}")
        } else {
            format!("dialog-card-{id}")
        }),
        Animation::new(motion::FAST).with_easing(motion::ease),
        move |el, delta| {
            let value = if closing { 1.0 - delta } else { delta };
            el.opacity(value).mt(px(8.0 * (1.0 - value)))
        },
    );
    deferred(
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .child(
                div()
                    .size_full()
                    .occlude()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .bg(rgba(palette.overlay))
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        // 遮罩必须吃下事件：dismiss 后继续冒泡会点到下层页面。
                        cx.stop_propagation();
                        dismiss(event, window, cx);
                    })
                    .child(card)
                    .with_animation(
                        SharedString::from(if closing {
                            format!("dialog-overlay-out-{id}")
                        } else {
                            format!("dialog-overlay-{id}")
                        }),
                        Animation::new(motion::FAST).with_easing(motion::ease),
                        move |el, delta| el.opacity(if closing { 1.0 - delta } else { delta }),
                    ),
            ),
    )
    .into_any_element()
}

pub(crate) fn cancel_button(
    label: impl Into<SharedString>,
    palette: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let hover = palette.surface_hover;
    div()
        .id("dialog-cancel")
        .px(px(spacing::N14))
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(palette.border_strong))
        .bg(rgba(color::TRANSPARENT))
        .text_size(px(font::BASE))
        .text_color(rgba(palette.text_primary))
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(rgba(hover))
                .border_color(rgba(palette.brand))
                .text_color(rgba(palette.brand))
        })
        .on_click(on_click)
        .child(label.into())
        .into_any_element()
}
pub(crate) fn confirm_button(
    label: impl Into<SharedString>,
    palette: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id("dialog-confirm")
        .px(px(spacing::N14))
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(palette.brand))
        .text_size(px(font::BASE))
        .text_color(rgba(palette.text_inverse))
        .bg(rgba(palette.brand))
        .cursor_pointer()
        .hover(|style| style.opacity(0.88))
        .on_click(on_click)
        .child(label.into())
        .into_any_element()
}
