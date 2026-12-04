//! 资源中心：左侧分类导航 + 右侧内容页。
//! 原版页沿用现有功能；社区分类先保留占位页，后续逐页接入。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::scroll::{Scrollbar, ScrollbarAxis};
use crate::ui::ds::surface::{card_container, page_container, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::ds::transition;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::ds::state::{EmptyState, empty_state};
use crate::ui::theme::{color, *};

const TAB_ROW_H: f32 = 40.0;

mod community;
mod tab;
mod vanilla;

pub(crate) use tab::DownloadTab;

impl Shell {
    pub(crate) fn download_page(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.community.detail.is_some() {
            return community::detail_page(self, window, cx);
        }
        let nav = card_container("download-nav", cx)
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .w(relative(size::PAGE_NAV_RATIO))
            .min_w(px(size::PAGE_NAV_MIN_W))
            .max_w(px(size::PAGE_NAV_MAX_W))
            .h_full()
            .rounded_bl(self.theme.window_corners.bottom_left)
            .px(px(spacing::N12))
            .py(px(spacing::N16))
            .child(self.download_tab(DownloadTab::Vanilla, cx))
            .child(
                Text::new(t!("download.tabs.community").to_string())
                    .size(TextSize::Xs)
                    .weight(FontWeight::SEMIBOLD)
                    .tone(TextTone::Tertiary)
                    .mt(px(spacing::N10))
                    .mb(px(spacing::N4))
                    .px(px(spacing::N10)),
            )
            .children(
                DownloadTab::community()
                    .into_iter()
                    .map(|tab| self.download_tab(tab, cx)),
            );

        let content = match self.download.tab {
            DownloadTab::Vanilla => self.download_vanilla_page(window, cx),
            tab => community::page(self, tab, window, cx),
        };
        let tab = self.download.tab;
        let community_list = tab.is_community();
        let tab_content = div().min_w(px(0.)).flex().flex_col().flex_1();
        // 社区页要在视口内自行滚动：允许收缩，否则列表会撑高整页把分页条挤出窗口。
        let tab_content = if community_list {
            tab_content.min_h_0()
        } else {
            tab_content
        };
        let content = transition::switch_in(
            SharedString::from(format!("download-tab-{}", tab as u8)),
            tab_content.child(content),
        )
        .into_any_element();
        // 社区列表自己滚动（分页条固定），外层不再包滚动容器，滚动条仍复用 download_scroll。
        let show_vanilla_footer =
            self.download.tab == DownloadTab::Vanilla && self.install.vd_selected.is_some();
        page_container("download-page", cx)
            .flex()
            .flex_1()
            .h_full()
            .rounded_b(px(radius::LG))
            .child(nav)
            .child(
                div()
                    .id("download-body")
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .h_full()
                    .min_w(px(0.))
                    .min_h_0()
                    // 右侧不留父内边距：滚动条贴窗口边缘，右侧留白放进滚动内容。
                    .pt(px(spacing::N24))
                    .pb(px(spacing::N24))
                    .pl(px(spacing::N24))
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .h_full()
                            .min_h_0()
                            .child(if community_list {
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .h_full()
                                    .min_h_0()
                                    .w_full()
                                    .pr(px(spacing::N24))
                                    .child(content)
                                    .into_any_element()
                            } else {
                                div()
                                    .id("download-body-scroll")
                                    .track_scroll(&self.download.scroll)
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scroll()
                                    .child(
                                        div()
                                            .flex_none()
                                            .flex()
                                            .flex_col()
                                            .w_full()
                                            .min_h_full()
                                            .pr(px(spacing::N24))
                                            .child(content),
                                    )
                                    .into_any_element()
                            })
                            .children((!community_list).then(|| {
                                div()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left_0()
                                    .right_0()
                                    .child(
                                        Scrollbar::new(&self.download.scroll)
                                            .id("download-body-bar")
                                            .axis(ScrollbarAxis::Vertical)
                                            .viewport_from_layout(),
                                    )
                            })),
                    )
                    .children(show_vanilla_footer.then(|| {
                        div()
                            .flex_none()
                            .flex()
                            .w_full()
                            .justify_center()
                            .px(px(spacing::N24))
                            .pt(px(spacing::N12))
                            .child(self.vanilla_start_button(cx))
                    })),
            )
            .into_any_element()
    }

    fn download_tab(&self, tab: DownloadTab, cx: &mut Context<Self>) -> AnyElement {
        let active = self.download.tab == tab;
        let row = selectable_card(
            SharedString::from(format!("dl-tab-{}", tab.label())),
            active,
            cx,
        )
        .border_0();
        let row = if active {
            row
        } else {
            row.bg(rgba(color::TRANSPARENT))
        };
        row.flex()
            .items_center()
            .gap(px(spacing::N8))
            .h(px(TAB_ROW_H))
            .px(px(spacing::N12))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.download.tab = tab;
                this.download.scroll.set_offset(point(px(0.), px(0.)));
                if this.install.vanilla_versions.is_empty() && !this.install.vanilla_loading {
                    this.load_vanilla_list(cx);
                }
                if tab.is_community()
                    && this
                        .community_state(tab)
                        .is_some_and(|state| !state.searched && !state.searching)
                {
                    this.search_community_category(tab, cx);
                }
                cx.notify();
            }))
            .child(
                Icon::new(tab.icon())
                    .size(px(size::ICON_MD))
                    .text_color(rgba(if active {
                        Tone::Brand.color(cx)
                    } else {
                        Tone::Neutral.color(cx)
                    })),
            )
            .child(
                Text::new(tab.label())
                    .size(TextSize::Base)
                    .weight(FontWeight::MEDIUM)
                    .tone(if active {
                        TextTone::Brand
                    } else {
                        TextTone::Secondary
                    }),
            )
            .into_any_element()
    }

    /// 社区页占位：文件已按分类拆分，后续替换为实际内容。
    pub(crate) fn download_placeholder(&self, tab: DownloadTab) -> AnyElement {
        empty_state(
            self,
            EmptyState::page(tab.label())
                .icon(tab.icon())
                .hint(t!("download.placeholder").to_string())
                .grow(),
        )
    }
}
