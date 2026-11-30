//! 实例设置页卡片骨架：标题 / 说明 / 右侧操作 + 内容（对齐旧版 SetupCard）。

use gpui_kit::*;

use crate::app::Shell;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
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

pub(crate) fn setup_card(_shell: &Shell, spec: SetupCardSpec) -> AnyElement {
    let mut card = Surface::card()
        .flex()
        .flex_col()
        .w_full()
        .min_w(px(0.))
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
                Text::new(spec.title)
                    .size(TextSize::Sm)
                    .tone(TextTone::Tertiary)
                    .weight(FontWeight::SEMIBOLD)
                    .min_w(px(0.))
                    .overflow_hidden()
                    .text_ellipsis(),
            );
        if let Some(desc) = spec.desc {
            titles = titles.child(
                Text::new(desc)
                    .size(TextSize::Sm)
                    .tone(TextTone::Tertiary)
                    .line_height(font::LH_LOOSE)
                    .min_w(px(0.))
                    .overflow_hidden(),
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
