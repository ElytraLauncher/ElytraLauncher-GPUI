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
    window: &Window,
    palette: &Palette,
    dismiss: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let view = window.bounds().size;
    let card = div()
        .w(px(360.))
        .p(px(spacing::N20))
        .bg(rgba(palette.surface_card))
        .border_1()
        .border_color(rgba(palette.border_default))
        .rounded(px(radius::LG))
        .shadow_lg()
        .flex()
        .flex_col()
        .gap(px(spacing::N12))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .text_size(px(font::MD))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(palette.text_primary))
                .child(spec.title),
        )
        .child(spec.body)
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(spacing::N8))
                .children(spec.footer),
        );
    deferred(
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .w(view.width)
            .h(view.height)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .bg(rgba(palette.overlay))
            .on_mouse_down(MouseButton::Left, dismiss)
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
        .px(px(spacing::N16))
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .text_size(px(font::SM))
        .text_color(rgba(palette.text_secondary))
        .cursor_pointer()
        .hover(move |style| style.bg(rgba(hover)))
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
        .px(px(spacing::N16))
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .text_size(px(font::SM))
        .text_color(rgba(palette.text_inverse))
        .bg(rgba(palette.brand))
        .cursor_pointer()
        .hover(|style| style.opacity(0.88))
        .on_click(on_click)
        .child(label.into())
        .into_any_element()
}
