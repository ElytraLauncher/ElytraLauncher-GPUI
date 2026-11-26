//! 可展开/收起卡片：统一标题、箭头、分隔线、展开动画与可选内部滚动。
//! 展开状态由页面持有（便于多组独立控制），组件只负责呈现与交互。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

pub(crate) struct ExpandableCard {
    pub id: SharedString,
    pub title: String,
    pub title_size: f32,
    pub subtitle: Option<AnyElement>,
    pub count: Option<String>,
    pub leading: Option<AnyElement>,
    pub actions: Option<AnyElement>,
    pub expanded: bool,
    pub closing: bool,
    pub show_chevron: bool,
    /// 展开后的内容；只在 expanded || closing 时渲染。
    pub body: AnyElement,
    pub body_id: SharedString,
    pub max_body_height: Option<f32>,
    pub body_scrollable: bool,
}

pub(crate) fn expandable_card(
    shell: &Shell,
    spec: ExpandableCard,
    on_toggle: impl Fn(&mut Shell, &mut Window, &mut Context<Shell>) + 'static,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let expanded = spec.expanded;
    let closing = spec.closing;
    let mut header = div()
        .id(spec.id)
        .flex()
        .items_center()
        .gap(px(spacing::N12))
        .px(px(spacing::N16))
        .py(px(spacing::N10))
        .cursor_pointer()
        .hover(|style| style.bg(rgba(shell.palette.surface_hover)))
        .on_click(cx.listener(move |this, _, window, cx| on_toggle(this, window, cx)))
        .children(spec.leading)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(spec.title_size))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(shell.palette.text_primary))
                        .child(spec.title),
                )
                .children(spec.subtitle),
        )
        .children(spec.count.map(|count| {
            div()
                .flex_none()
                .text_size(px(font::SM))
                .text_color(rgba(shell.palette.text_tertiary))
                .child(count)
        }))
        .children(spec.actions);
    if spec.show_chevron {
        header = header.child(
            Icon::new(IconName::ChevronDown)
                .size(px(size::ICON_SM))
                .text_color(rgba(shell.palette.text_tertiary))
                .with_animation(
                    SharedString::from(format!("expand-chevron-{}-{expanded}", spec.body_id)),
                    Animation::new(motion::FAST).with_easing(motion::ease),
                    move |icon, delta| {
                        let angle = if expanded {
                            std::f32::consts::PI * delta
                        } else {
                            std::f32::consts::PI * (1.0 - delta)
                        };
                        icon.rotate(radians(angle))
                    },
                ),
        );
    }

    let mut card = div()
        .flex()
        .flex_col()
        .w_full()
        .rounded(px(radius::MD))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .overflow_hidden()
        .child(header);

    if expanded || closing {
        let body = div()
            .flex()
            .flex_col()
            .w_full()
            .border_t_1()
            .border_color(rgba(shell.palette.border_default))
            .child(spec.body);
        let body: AnyElement = if spec.body_scrollable {
            let mut scroll = div()
                .id(spec.body_id.clone())
                .flex()
                .flex_col()
                .overflow_y_scrollbar()
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .child(body);
            if let Some(height) = spec.max_body_height {
                scroll = scroll.max_h(px(height));
            }
            scroll.into_any_element()
        } else {
            body.into_any_element()
        };
        card = card.child(div().child(body).with_animation(
            SharedString::from(format!("expand-body-{}-{expanded}", spec.body_id)),
            Animation::new(motion::FAST).with_easing(motion::ease),
            move |el, delta| {
                if expanded {
                    el.opacity(delta).mt(px(6.0 * (1.0 - delta)))
                } else {
                    el.opacity(1.0 - delta).mt(px(6.0 * delta))
                }
            },
        ));
    }
    card.into_any_element()
}
