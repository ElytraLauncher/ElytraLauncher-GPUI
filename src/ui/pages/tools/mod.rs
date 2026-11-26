//! 工具箱：左侧工具列表 + 右侧当前工具（对齐 Tauri Toolbox.vue）。

mod panels;
mod tool_command;
mod tool_entity;
mod tool_give;
mod tool_skinpaint;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::on_activate;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

struct ToolDef {
    icon: IconName,
    title_key: &'static str,
    desc_key: &'static str,
}

const TOOLS: [ToolDef; 9] = [
    ToolDef {
        icon: IconName::Server,
        title_key: "tools.tabs.status",
        desc_key: "tools.status.subtitle",
    },
    ToolDef {
        icon: IconName::Type,
        title_key: "tools.tabs.motd",
        desc_key: "tools.motd.subtitle",
    },
    ToolDef {
        icon: IconName::Sword,
        title_key: "tools.tabs.give",
        desc_key: "tools.give.subtitle",
    },
    ToolDef {
        icon: IconName::PawPrint,
        title_key: "tools.tabs.entity",
        desc_key: "tools.entity.subtitle",
    },
    ToolDef {
        icon: IconName::Terminal,
        title_key: "tools.tabs.command",
        desc_key: "tools.command.subtitle",
    },
    ToolDef {
        icon: IconName::Paintbrush,
        title_key: "tools.tabs.skinpaint",
        desc_key: "tools.skinpainter.subtitle",
    },
    ToolDef {
        icon: IconName::Map,
        title_key: "tools.tabs.seedmap",
        desc_key: "tools.seedmap.subtitle",
    },
    ToolDef {
        icon: IconName::MapPin,
        title_key: "tools.tabs.worldpreview",
        desc_key: "tools.worldpreview.subtitle",
    },
    ToolDef {
        icon: IconName::Download,
        title_key: "tools.tabs.download",
        desc_key: "tools.download.subtitle",
    },
];

impl Shell {
    pub(crate) fn tools_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let index = self.tools_tab.min(TOOLS.len() - 1);
        let tool = &TOOLS[index];
        let content = match index {
            0 => self.tool_status_panel(cx),
            1 => self.tool_motd_panel(cx),
            2 => self.tool_give_panel(cx),
            3 => self.tool_entity_panel(cx),
            4 => self.tool_command_panel(cx),
            5 => self.tool_skinpaint_panel(cx),
            6 => self.tool_seedmap_panel(cx),
            7 => self.tool_worldpreview_panel(cx),
            _ => self.tool_download_panel(cx),
        };
        let card = if index == 5 {
            // 皮肤绘画器自带标题与操作栏，直接铺在页面上，不再套外层卡片。
            div()
                .flex_1()
                .w_full()
                .min_w(px(0.))
                .h_full()
                .min_h(px(0.))
                .child(content)
                .into_any_element()
        } else {
            self.tool_card(
                t!(tool.title_key).to_string(),
                t!(tool.desc_key).to_string(),
                content,
            )
        };

        div()
            .flex()
            .flex_1()
            .h_full()
            .min_h_0()
            .child(self.tools_nav(cx))
            .child(
                div()
                    .id("tools-body")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .min_h_0()
                    .h_full()
                    .p(px(spacing::N20))
                    .px(px(spacing::N24))
                    .bg(rgba(self.palette.surface_page))
                    .overflow_y_scroll()
                    .child(card)
                    .with_animation(
                        SharedString::from(format!("tool-detail-{index}")),
                        Animation::new(motion::NORMAL).with_easing(motion::ease),
                        |el, delta| el.opacity(delta),
                    ),
            )
            .into_any_element()
    }

    fn tools_nav(&self, cx: &mut Context<Self>) -> AnyElement {
        let tabs: Vec<AnyElement> = TOOLS
            .iter()
            .enumerate()
            .map(|(index, tool)| {
                let active = self.tools_tab == index;
                let element = self
                    .hoverable(
                        SharedString::from(format!("tool-tab-{index}")),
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
                    .gap(px(spacing::N10))
                    .px(px(spacing::N10))
                    .py(px(spacing::N8))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .focusable()
                    .tab_stop(true)
                    .child(
                        Icon::new(tool.icon)
                            .size(px(size::ICON_MD))
                            .text_color(rgba(if active {
                                self.palette.brand
                            } else {
                                self.palette.text_tertiary
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(spacing::N2))
                            .child(
                                div()
                                    .text_size(px(font::BASE))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgba(if active {
                                        self.palette.brand
                                    } else {
                                        self.palette.text_primary
                                    }))
                                    .child(t!(tool.title_key).to_string()),
                            )
                            .child(
                                div()
                                    .overflow_hidden()
                                    .truncate()
                                    .text_size(px(font::XS))
                                    .line_height(relative(font::LH_TIGHT))
                                    .text_color(rgba(self.palette.text_tertiary))
                                    .child(t!(tool.desc_key).to_string()),
                            ),
                    );
                on_activate(element, cx, move |this, _, cx| {
                    this.close_all_transient_popups(cx);
                    this.tools_tab = index;
                    cx.notify();
                })
                .into_any_element()
            })
            .collect();

        div()
            .id("tools-nav")
            .flex()
            .flex_col()
            .gap(px(spacing::N4))
            .w(px(240.))
            .min_w(px(220.))
            .h_full()
            .bg(rgba(self.palette.surface_card))
            .border_r_1()
            .border_color(rgba(self.palette.border_default))
            .px(px(spacing::N12))
            .py(px(spacing::N16))
            .overflow_y_scroll()
            .children(tabs)
            .into_any_element()
    }
}
