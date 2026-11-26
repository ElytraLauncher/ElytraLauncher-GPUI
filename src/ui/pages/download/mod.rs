//! 资源中心：左侧分类导航 + 右侧内容页。
//! 原版页沿用现有功能；社区分类先保留占位页，后续逐页接入。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::{color, *};

mod community;
mod tab;
mod vanilla;

pub(crate) use tab::DownloadTab;

impl Shell {
    pub(crate) fn download_page(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let nav = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .w(px(size::DOWNLOAD_NAV_W))
            .min_w(px(size::DOWNLOAD_NAV_MIN_W))
            .h_full()
            .bg(rgba(self.palette.surface_card))
            .border_r_1()
            .border_color(rgba(self.palette.border_default))
            .px(px(spacing::N12))
            .py(px(spacing::N16))
            .child(self.download_tab(DownloadTab::Vanilla, cx))
            .child(
                div()
                    .mt(px(spacing::N10))
                    .mb(px(spacing::N4))
                    .px(px(spacing::N10))
                    .text_size(px(font::XS))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("download.tabs.community").to_string()),
            )
            .children(
                DownloadTab::community()
                    .into_iter()
                    .map(|tab| self.download_tab(tab, cx)),
            );

        let content = match self.dl_tab {
            DownloadTab::Vanilla => self.download_vanilla_page(window, cx),
            tab => community::page(self, tab, window, cx),
        };
        let tab = self.dl_tab;
        let content = div()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .child(content)
            .with_animation(
                SharedString::from(format!("download-tab-{}", tab as u8)),
                Animation::new(motion::NORMAL).with_easing(motion::ease),
                |el, delta| el.opacity(delta).mt(px(8.0 * (1.0 - delta))),
            )
            .into_any_element();
        div()
            .flex()
            .flex_1()
            .h_full()
            .bg(rgba(self.palette.surface_page))
            .child(nav)
            .child(
                div()
                    .id("download-body")
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N16))
                    .flex_1()
                    .h_full()
                    .min_w(px(0.))
                    .min_h_0()
                    .p(px(spacing::N24))
                    .overflow_y_scrollbar()
                    .id(SharedString::from("download-body-scroll"))
                    .child(content),
            )
            .into_any_element()
    }

    fn download_tab(&self, tab: DownloadTab, cx: &mut Context<Self>) -> AnyElement {
        let active = self.dl_tab == tab;
        self.hoverable(
            SharedString::from(format!("dl-tab-{}", tab.label())),
            HoverConfig::new()
                .bg(
                    if active {
                        self.palette.brand_bg
                    } else {
                        color::TRANSPARENT
                    },
                    self.palette.surface_hover,
                )
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .h(px(40.))
        .px(px(spacing::N12))
        .rounded(px(radius::SM))
        .cursor_pointer()
        .text_size(px(font::BASE))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgba(if active {
            self.palette.brand
        } else {
            self.palette.text_secondary
        }))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.dl_tab = tab;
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
                    self.palette.brand
                } else {
                    self.palette.text_tertiary
                })),
        )
        .child(tab.label())
        .into_any_element()
    }

    /// 社区页占位：文件已按分类拆分，后续替换为实际内容。
    pub(crate) fn download_placeholder(&self, tab: DownloadTab) -> AnyElement {
        div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(spacing::N10))
                    .child(
                        div()
                            .size(px(56.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius::LG))
                            .bg(rgba(self.palette.brand_bg))
                            .child(
                                Icon::new(tab.icon())
                                    .size(px(24.))
                                    .text_color(rgba(self.palette.brand)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(font::LG))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(self.palette.text_primary))
                            .child(tab.label()),
                    )
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("download.placeholder").to_string()),
                    ),
            )
            .into_any_element()
    }
}
