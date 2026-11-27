//! 实例设置页卡片骨架：标题 / 说明 / 右侧操作 + 内容（对齐旧版 SetupCard）。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::theme::*;

pub(crate) struct SetupCardSpec {
    pub title: String,
    pub desc: Option<String>,
    pub actions: Option<AnyElement>,
    pub body: AnyElement,
    /// flush 卡片由内容自带内边距（列表/导出等版式）。
    pub flush: bool,
    /// 占满页面剩余高度（日志等内部滚动面板）。
    pub fill: bool,
}

pub(crate) fn setup_card(shell: &Shell, spec: SetupCardSpec) -> AnyElement {
    let mut card = div()
        .flex()
        .flex_col()
        .w_full()
        .min_w(px(0.))
        .bg(rgba(shell.palette.surface_card))
        .border_1()
        .border_color(rgba(shell.palette.border_default))
        .rounded(px(radius::MD))
        .overflow_hidden();
    if spec.fill {
        card = card.flex_1().min_h(px(0.));
    }
    if !spec.flush {
        card = card.px(px(spacing::N16)).py(px(spacing::N14));
    }
    let header = {
        let mut titles = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .flex_1()
            .min_w(px(0.))
            .child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_size(px(font::SM))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(shell.palette.text_tertiary))
                    .child(spec.title),
            );
        if let Some(desc) = spec.desc {
            titles = titles.child(
                div()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_size(px(font::SM))
                    .line_height(relative(font::LH_LOOSE))
                    .text_color(rgba(shell.palette.text_tertiary))
                    .child(desc),
            );
        }
        div()
            .flex()
            .items_end()
            .justify_between()
            .gap(px(spacing::N12))
            .w_full()
            .child(titles)
            .children(spec.actions.map(|actions| div().flex_none().child(actions)))
    };
    let header = if spec.flush {
        div()
            .px(px(spacing::N16))
            .pt(px(spacing::N12))
            .pb(px(spacing::N4))
            .child(header)
    } else {
        div().pb(px(spacing::N12)).child(header)
    };
    card.child(header).child(spec.body).into_any_element()
}
