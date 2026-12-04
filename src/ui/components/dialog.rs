//! 通用模态对话框：遮罩 + 居中卡片 + 标题 / 内容 / 底部按钮。

use gpui_kit::*;

use crate::ui::ds::button::Button as DsButton;
use crate::ui::ds::divider::Divider;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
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
    overlay_w(id, closing, spec, px(440.), window, palette, dismiss)
}

/// 同 [`overlay`]，宽度由调用方指定（文件清单等宽内容使用）。
pub(crate) fn overlay_w(
    id: &'static str,
    closing: bool,
    spec: DialogSpec,
    width: Pixels,
    _window: &Window,
    _palette: &Palette,
    dismiss: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let separator = |top: bool| {
        let line = div()
            .absolute()
            .left(px(spacing::N20))
            .right(px(spacing::N20))
            .h(px(size::HAIRLINE))
            .child(Divider::horizontal());
        if top { line.top_0() } else { line.bottom_0() }
    };
    let card = div()
        .w(width)
        .rounded(px(radius::LG))
        .shadow_lg()
        .overflow_hidden()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            Surface::card()
                .w_full()
                .rounded(px(radius::LG))
                .border_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .px(px(spacing::N20))
                        .pt(px(spacing::N16))
                        .pb(px(spacing::N14))
                        .child(separator(false))
                        .child(
                            Text::new(spec.title)
                                .size(TextSize::Lg)
                                .tone(TextTone::Brand)
                                .weight(FontWeight::BOLD),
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
                ),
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
            el.opacity(value).mt(px(spacing::N8 * (1.0 - value)))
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
                    .bg(rgba(color::OVERLAY_35))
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
    _palette: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    DsButton::new("dialog-cancel")
        .secondary()
        .label(label)
        .h_auto()
        .py(px(spacing::N6))
        .px(px(spacing::N14))
        .rounded(px(radius::SM))
        .text_size(px(font::BASE))
        .on_click(on_click)
        .into_any_element()
}
pub(crate) fn confirm_button(
    label: impl Into<SharedString>,
    _palette: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    DsButton::new("dialog-confirm")
        .primary()
        .label(label)
        .h_auto()
        .py(px(spacing::N6))
        .px(px(spacing::N14))
        .rounded(px(radius::SM))
        .text_size(px(font::BASE))
        .on_click(on_click)
        .into_any_element()
}
