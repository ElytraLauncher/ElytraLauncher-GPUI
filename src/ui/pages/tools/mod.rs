//! 工具箱：左侧工具列表 + 右侧当前工具（对齐 Tauri Toolbox.vue）。

mod panels;
mod tool_command;
mod tool_entity;
mod tool_give;
mod tool_seedmap;
mod tool_skinpaint;
mod tool_worldpreview;

use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::on_activate;
use crate::ui::components::nav::{NavItemSpec, nav_item_spec};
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
        let body = self.tool_page_body(index, cx);
        let detail = self
            .switch_in(SharedString::from(format!("tool-detail-{index}")), body)
            .into_any_element();

        let previous = self
            .tool_prev
            .filter(|previous| *previous != index)
            .map(|previous| {
                let previous = previous.min(TOOLS.len() - 1);
                let body = self.tool_page_body(previous, cx);
                div()
                    .absolute()
                    .inset_0()
                    .child(body)
                    .with_animation(
                        SharedString::from(format!("tool-exit-{}", self.tool_transition_gen)),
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
            let body = div()
                .id(SharedString::from(format!("tools-body-{index}")))
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .min_h_0()
                .h_full()
                .p(px(spacing::N20))
                .px(px(spacing::N24))
                .bg(rgba(self.palette.surface_page))
                .rounded_br(self.window_corners.bottom_right);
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
                let active = self.tools_tab == index;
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
                    if this.tools_tab != index {
                        this.tool_prev = Some(this.tools_tab);
                        this.tools_tab = index;
                        this.tool_transition_gen = this.tool_transition_gen.wrapping_add(1);
                        let generation = this.tool_transition_gen;
                        cx.spawn(async move |this, cx| {
                            cx.background_executor()
                                .timer(std::time::Duration::from_millis(240))
                                .await;
                            this.update(cx, |this, cx| {
                                if this.tool_transition_gen == generation {
                                    this.tool_prev = None;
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

        div()
            .id("tools-nav")
            .flex()
            .flex_col()
            .gap(px(spacing::N4))
            .w(px(240.))
            .min_w(px(220.))
            .h_full()
            .bg(rgba(self.palette.surface_card))
            .rounded_bl(self.window_corners.bottom_left)
            .border_r_1()
            .border_color(rgba(self.palette.border_default))
            .px(px(spacing::N12))
            .py(px(spacing::N16))
            .overflow_y_scroll()
            .children(tabs)
            .into_any_element()
    }
}
