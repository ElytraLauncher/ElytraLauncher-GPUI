//! 右上角提示堆叠：标题栏下方 12px、右侧 12px、宽 320；左侧品牌色条 + 向右渐隐底色。
//! 进入/收起自右侧滑动；hover 暂停自动关闭由 app::toast 的计时器处理。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::toast::LEAVE_MS;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

pub(crate) fn toast_stack(shell: &Shell, cx: &mut Context<Shell>) -> AnyElement {
    if shell.toast.visible.is_empty() {
        return div().into_any_element();
    }
    let items: Vec<AnyElement> = shell
        .toast
        .visible
        .iter()
        .map(|item| {
            let id = item.id;
            let closing = item.closing;
            let message = item.message.clone();
            let animation_id = if closing {
                SharedString::from(format!("toast-out-{id}"))
            } else {
                SharedString::from(format!("toast-in-{id}"))
            };
            let close = shell
                .hoverable(
                    SharedString::from(format!("toast-close-{id}")),
                    HoverConfig::new()
                        .bg(color::TRANSPARENT, shell.palette.surface_hover)
                        .fg(shell.palette.text_tertiary, shell.palette.text_primary)
                        .radius(radius::SM),
                    cx,
                )
                .tip(t!("common.tooltip.close"))
                .size(px(18.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .cursor_pointer()
                .child(Icon::new(IconName::X).size(px(12.0)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.dismiss_toast(id, cx);
                }));
            div()
                .id(SharedString::from(format!("toast-{id}")))
                .relative()
                .w_full()
                .mb(px(spacing::N8))
                .flex()
                .items_start()
                .gap(px(spacing::N8))
                .py(px(spacing::N9))
                .pl(px(spacing::N13))
                .pr(px(spacing::N8))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(shell.palette.border_default))
                .bg(rgba(shell.palette.surface_card))
                .overflow_hidden()
                .shadow_lg()
                .text_size(px(font::BASE))
                .line_height(relative(1.45))
                .text_color(rgba(shell.palette.text_primary))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    if *hovered {
                        this.pause_toast(id, cx);
                    } else {
                        this.resume_toast(id, cx);
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .rounded(px(radius::MD))
                        .bg(linear_gradient(
                            90.0,
                            LinearColorStop {
                                color: rgba(shell.palette.brand_bg).into(),
                                percentage: 0.0,
                            },
                            LinearColorStop {
                                color: rgba(color::TRANSPARENT).into(),
                                percentage: 1.0,
                            },
                        )),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(radius::MD - 2.0))
                        .bottom(px(radius::MD - 2.0))
                        .left(px(1.0))
                        .w(px(3.0))
                        .rounded(px(radius::XS))
                        .bg(rgba(shell.palette.brand)),
                )
                .child(div().flex_1().min_w(px(0.0)).child(message))
                .child(close)
                .with_animation(
                    animation_id,
                    Animation::new(std::time::Duration::from_millis(LEAVE_MS))
                        .with_easing(motion::ease),
                    move |el, delta| {
                        if closing {
                            el.opacity(1.0 - delta).mr(px(-110.0 * delta))
                        } else {
                            el.opacity(delta).mr(px(-110.0 * (1.0 - delta)))
                        }
                    },
                )
                .into_any_element()
        })
        .collect();
    deferred(
        div()
            .absolute()
            .top(px(size::TITLEBAR + 12.0))
            .right(px(12.0))
            .w(px(320.0))
            .flex()
            .flex_col()
            .children(items),
    )
    .into_any_element()
}
