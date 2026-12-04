//! 工具箱：左侧工具列表 + 右侧当前工具（对齐 Tauri Toolbox.vue）。

mod panels;
mod skinpaint;
mod tool_command;
mod tool_entity;
mod tool_give;
mod tool_seedmap;
mod worldpreview;

use crate::ui::ds::icon::IconName;
use crate::ui::ds::transition;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::on_activate;
use crate::ui::components::nav::{NavItemSpec, nav_item_spec};
use crate::ui::ds::surface::{card_container, page_container};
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
        let index = self.tools.tab.min(TOOLS.len() - 1);
        let body = self.tool_page_body(index, cx);
        let detail =
            transition::switch_in(SharedString::from(format!("tool-detail-{index}")), body)
                .into_any_element();

        let previous = self
            .tools
            .prev
            .filter(|previous| *previous != index)
            .map(|previous| {
                let previous = previous.min(TOOLS.len() - 1);
                let body = self.tool_page_body(previous, cx);
                div()
                    .absolute()
                    .inset_0()
                    .child(body)
                    .with_animation(
                        SharedString::from(format!("tool-exit-{}", self.tools.transition_gen)),
                        Animation::new(motion::NORMAL).with_easing(motion::ease),
                        move |el, delta| el.opacity(1.0 - delta),
                    )
                    .into_any_element()
            });
        let mut stage = div()
            .relative()
            .flex_1()
            .w_full()
            .min_w(px(0.))
            .min_h_0()
            .h_full();
        if let Some(previous) = previous {
            stage = stage.child(previous);
        }
        stage = stage.child(detail);

        div()
            .flex()
            .flex_1()
            .h_full()
            .min_h_0()
            .child(self.tools_nav(cx))
            .child(stage)
            .into_any_element()
    }

    fn tool_page_body(&self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let index = index.min(TOOLS.len() - 1);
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
        let card = if matches!(index, 5..=7) {
            // 皮肤绘画器与地图工具自带工具栏，直接铺满页面，不再套外层卡片。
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

        {
            let body = page_container(SharedString::from(format!("tools-body-{index}")), cx)
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .min_h_0()
                .h_full()
                .p(px(spacing::N20))
                .px(px(spacing::N24))
                .rounded_br(self.theme.window_corners.bottom_right);
            let body = if matches!(index, 5..=7) {
                body.overflow_hidden()
            } else {
                body.overflow_y_scroll()
            };
            body.child(card)
        }
    }

    fn tools_nav(&self, cx: &mut Context<Self>) -> AnyElement {
        let tabs: Vec<AnyElement> = TOOLS
            .iter()
            .enumerate()
            .map(|(index, tool)| {
                let active = self.tools.tab == index;
                let element = nav_item_spec(
                    self,
                    NavItemSpec::new(
                        SharedString::from(format!("tool-tab-{index}")),
                        tool.icon,
                        t!(tool.title_key).to_string(),
                        active,
                    )
                    .desc(t!(tool.desc_key).to_string()),
                    cx,
                );
                on_activate(element, cx, move |this, _, cx| {
                    this.close_all_transient_popups(cx);
                    if index == TOOLS.len() - 1 {
                        this.sync_tool_dl_tasks(cx);
                    }
                    if this.tools.tab != index {
                        this.tools.prev = Some(this.tools.tab);
                        this.tools.tab = index;
                        this.tools.transition_gen = this.tools.transition_gen.wrapping_add(1);
                        let generation = this.tools.transition_gen;
                        cx.spawn(async move |this, cx| {
                            cx.background_executor()
                                .timer(std::time::Duration::from_millis(240))
                                .await;
                            this.update(cx, |this, cx| {
                                if this.tools.transition_gen == generation {
                                    this.tools.prev = None;
                                    cx.notify();
                                }
                            })
                            .ok();
                        })
                        .detach();
                    }
                    cx.notify();
                })
                .into_any_element()
            })
            .collect();

        card_container("tools-nav", cx)
            .flex()
            .flex_col()
            .gap(px(spacing::N4))
            .w(relative(size::PAGE_NAV_RATIO))
            .min_w(px(size::PAGE_NAV_MIN_W))
            .max_w(px(size::PAGE_NAV_MAX_W))
            .h_full()
            .rounded_bl(self.theme.window_corners.bottom_left)
            .px(px(spacing::N12))
            .py(px(spacing::N16))
            .overflow_y_scroll()
            .children(tabs)
            .into_any_element()
    }
}
