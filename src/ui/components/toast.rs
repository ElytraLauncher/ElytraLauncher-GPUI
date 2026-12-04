//! 右上角提示堆叠：标题栏下方 12px、右侧 12px、宽 320；左侧品牌色条 + 向右渐隐底色。
//! 进入/收起自右侧滑动；hover 暂停自动关闭由 app::toast 的计时器处理。

use crate::ui::ds::icon_button::IconButton;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::toast::LEAVE_MS;
use crate::ui::theme::*;

const TOAST_ACCENT_W: f32 = 3.0;
const TOAST_MIN_W: f32 = 260.0;
const TOAST_MAX_W: f32 = 360.0;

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
            let brand = Tone::Brand.color(cx);
            let brand_bg = brand & 0xFFFFFF14;
            let animation_id = if closing {
                SharedString::from(format!("toast-out-{id}"))
            } else {
                SharedString::from(format!("toast-in-{id}"))
            };
            let close =
                IconButton::new(SharedString::from(format!("toast-close-{id}")), IconName::X)
                    .size(18.0)
                    .tooltip(t!("common.tooltip.close"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dismiss_toast(id, cx);
                    }));
            let card = Surface::card()
                .relative()
                .w_full()
                .flex()
                .items_start()
                .gap(px(spacing::N8))
                .py(px(spacing::N9))
                .pl(px(spacing::N13))
                .pr(px(spacing::N8))
                .rounded(px(radius::MD))
                .overflow_hidden()
                .shadow_lg()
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
                                color: rgba(brand_bg).into(),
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
                        .left(px(size::HAIRLINE))
                        .w(px(TOAST_ACCENT_W))
                        .rounded(px(radius::XS))
                        .bg(rgba(brand)),
                )
                .child(
                    div().flex_1().min_w(px(0.0)).child(
                        Text::new(message)
                            .size(TextSize::Base)
                            .tone(TextTone::Primary)
                            .line_height(1.45)
                            .w_full()
                            .min_w(px(0.))
                            .whitespace_normal(),
                    ),
                )
                .child(close);
            div()
                .id(SharedString::from(format!("toast-{id}")))
                .relative()
                .w_full()
                .mb(px(spacing::N8))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    if *hovered {
                        this.pause_toast(id, cx);
                    } else {
                        this.resume_toast(id, cx);
                    }
                    cx.notify();
                }))
                .child(card)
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
            .top(px(size::TITLEBAR + spacing::N12))
            .right(px(spacing::N12))
            .w(relative(0.3))
            .min_w(px(TOAST_MIN_W))
            .max_w(px(TOAST_MAX_W))
            .flex()
            .flex_col()
            .children(items),
    )
    .into_any_element()
}
