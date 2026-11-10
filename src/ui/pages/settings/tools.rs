//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{Input, InputState, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::theme::*;

use crate::ui::controls;
use crate::ui::motion::HoverConfig;

use super::TOOLS;

impl Shell {
    pub(crate) fn tool_button(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label_for_log = label.clone();
        self.hoverable(
            SharedString::from(format!("tool-btn-{id}")),
            HoverConfig::new()
                .bg(self.palette.surface_card, self.palette.surface_card)
                .border(self.palette.border_default, self.palette.brand)
                .radius(radius::MD),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(spacing::LG))
        .py(px(8.))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(rgba(self.palette.border_default))
        .cursor_pointer()
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgba(self.palette.text_secondary))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.push_sys_log(format!("{label_for_log}（迁移中）"));
            cx.notify();
        }))
        .child(Icon::new(icon).size(px(14.)))
        .child(label)
        .into_any_element()
    }

    pub(crate) fn tool_button_action(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        action: controls::ActionHandler,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.hoverable(
            SharedString::from(format!("tool-btn-{id}")),
            HoverConfig::new()
                .bg(self.palette.surface_card, self.palette.surface_card)
                .border(self.palette.border_default, self.palette.brand)
                .radius(radius::MD),
            cx,
        )
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(spacing::LG))
        .py(px(8.))
        .rounded(px(radius::MD))
        .border_1()
        .border_color(rgba(self.palette.border_default))
        .cursor_pointer()
        .text_size(px(font::SM))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgba(self.palette.text_secondary))
        .on_click(cx.listener(move |this, _, _, cx| {
            action(this, cx);
            cx.notify();
        }))
        .child(Icon::new(icon).size(px(14.)))
        .child(label)
        .into_any_element()
    }

    pub(crate) fn tool_motd_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        const COLORS: [(u32, &str); 16] = [
            (0x000000FF, "0"),
            (0x0000AAFF, "1"),
            (0x00AA00FF, "2"),
            (0x00AAAAFF, "3"),
            (0xAA0000FF, "4"),
            (0xAA00AAFF, "5"),
            (0xFFAA00FF, "6"),
            (0xAAAAAAFF, "7"),
            (0x555555FF, "8"),
            (0x5555FFFF, "9"),
            (0x55FF55FF, "a"),
            (0x55FFFFFF, "b"),
            (0xFF5555FF, "c"),
            (0xFF55FFFF, "d"),
            (0xFFFF55FF, "e"),
            (0xFFFFFFFF, "f"),
        ];
        let swatches: Vec<AnyElement> = COLORS
            .iter()
            .map(|(color, code)| {
                let code = code.to_string();
                div()
                    .id(SharedString::from(format!("motd-color-{code}")))
                    .size(px(22.))
                    .rounded(px(4.))
                    .bg(rgba(*color))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let mut text = this.motd_input.read(cx).value().to_string();
                        text.push_str(&format!("§{code}"));
                        this.motd_input.update(cx, |state, cx| {
                            state.set_value(text.clone(), window, cx);
                        });
                        this.motd_text = text;
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
        let style_button = |icon: IconName, code: &'static str, this: &Shell| -> AnyElement {
            let _ = this;
            let button = div()
                .id(SharedString::from(format!("motd-style-{code}")))
                .size(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .border_1()
                .border_color(rgba(0x00000000))
                .cursor_pointer()
                .text_color(rgba(0x6B7280FF))
                .hover(|style| style.bg(rgba(0x0000000A)))
                .child(Icon::new(icon).size(px(14.)));
            button.into_any_element()
        };
        let _ = style_button;
        let style_codes: [(&'static str, IconName); 6] = [
            ("l", IconName::Bold),
            ("o", IconName::Italic),
            ("n", IconName::Underline),
            ("m", IconName::Strikethrough),
            ("k", IconName::Sparkles),
            ("r", IconName::Eraser),
        ];
        let style_buttons: Vec<AnyElement> = style_codes
            .iter()
            .map(|(code, icon)| {
                let code = code.to_string();
                div()
                    .id(SharedString::from(format!("motd-style-{code}")))
                    .size(px(26.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .text_color(rgba(self.palette.text_secondary))
                    .hover(|style| style.bg(rgba(0x0000000A)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let mut text = this.motd_input.read(cx).value().to_string();
                        text.push_str(&format!("§{code}"));
                        this.motd_input.update(cx, |state, cx| {
                            state.set_value(text.clone(), window, cx);
                        });
                        this.motd_text = text;
                        cx.notify();
                    }))
                    .child(Icon::new(*icon).size(px(14.)))
                    .into_any_element()
            })
            .collect();
        let clear = self.tool_button(
            "motd-clear",
            IconName::Eraser,
            t!("tools.motd.clearFormat").to_string(),
            cx,
        );
        let copy_raw = self.tool_button(
            "motd-copy-raw",
            IconName::Copy,
            t!("tools.motd.copyRaw").to_string(),
            cx,
        );
        let copy_escaped = self.tool_button(
            "motd-copy-escaped",
            IconName::Copy,
            t!("tools.motd.copyEscaped").to_string(),
            cx,
        );
        let count = self.motd_text.chars().count();
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(div().min_h(px(84.)).child(Textarea::new(&self.motd_input)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .w(px(48.))
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("tools.motd.color").to_string()),
                    )
                    .children(swatches),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .w(px(48.))
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(t!("tools.motd.style").to_string()),
                    )
                    .children(style_buttons)
                    .child(clear),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::LG))
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(format!(
                                "{} {}",
                                t!("tools.motd.preview"),
                                t!("tools.motd.charCount", count = count)
                            )),
                    )
                    .child(copy_raw)
                    .child(copy_escaped),
            )
            .into_any_element()
    }

    pub(crate) fn tool_download_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let start = self
            .hoverable(
                "tdl-start",
                HoverConfig::new()
                    .bg(self.palette.surface_card, self.palette.surface_card)
                    .border(self.palette.border_default, self.palette.brand)
                    .radius(radius::MD),
                cx,
            )
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(spacing::LG))
            .py(px(8.))
            .rounded(px(radius::MD))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .cursor_pointer()
            .text_size(px(font::SM))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgba(self.palette.text_secondary))
            .on_click(cx.listener(|this, _, _, cx| {
                this.tool_dl_max_files = this
                    .tool_dl_files_input
                    .read(cx)
                    .value()
                    .trim()
                    .parse()
                    .unwrap_or(3);
                this.tool_dl_segments = this
                    .tool_dl_segments_input
                    .read(cx)
                    .value()
                    .trim()
                    .parse()
                    .unwrap_or(8);
                this.push_sys_log(format!(
                    "{}: {} / {}",
                    t!("tools.download.start"),
                    this.tool_dl_max_files,
                    this.tool_dl_segments
                ));
                cx.notify();
            }))
            .child(Icon::new(IconName::Download).size(px(14.)))
            .child(t!("tools.download.start").to_string());
        let clear = self.tool_button(
            "tdl-clear",
            IconName::Trash,
            t!("tools.download.clearFinished").to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(controls::text_area(
                self,
                &self.tool_dl_urls_input,
                84.,
                self.dl_urls_focused,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .child(
                        div()
                            .w(px(72.))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("tools.download.saveDir").to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tool_dl_dir_input)),
                    )
                    .child(self.tool_button(
                        "tdl-pick-dir",
                        IconName::FolderOpen,
                        t!("tools.download.chooseDir").to_string(),
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::LG))
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("tools.download.concurrent").to_string()),
                    )
                    .child(
                        div()
                            .w(px(56.))
                            .child(Input::new(&self.tool_dl_files_input).h(px(30.))),
                    )
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("tools.download.segments").to_string()),
                    )
                    .child(
                        div()
                            .w(px(56.))
                            .child(Input::new(&self.tool_dl_segments_input).h(px(30.))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .child(start)
                    .child(clear),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(120.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("tools.download.empty").to_string()),
            )
            .into_any_element()
    }

    pub(crate) fn tool_value_panel(
        &self,
        cx: &mut Context<Self>,
        label_key: &'static str,
        placeholder_key: &'static str,
        action_key: &'static str,
        input: &Entity<InputState>,
    ) -> AnyElement {
        let _ = placeholder_key;
        let action = self.tool_button(
            "tool-value-generate",
            IconName::Play,
            t!(action_key).to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .child(
                        div()
                            .w(px(96.))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!(label_key).to_string()),
                    )
                    .child(div().flex_1().child(controls::text_field(self, input)))
                    .child(action),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(140.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.tools.pending").to_string()),
            )
            .into_any_element()
    }

    pub(crate) fn tool_skinpaint_panel(&self, _cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(280.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .bg(rgba(0x0000000A))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.tools.pending").to_string()),
            )
            .into_any_element()
    }

    pub(crate) fn tool_seedmap_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = self.tool_button(
            "seedmap-view",
            IconName::Map,
            t!("tools.seedmap.view").to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .child(
                        div()
                            .w(px(96.))
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("tools.seedmap.seedLabel").to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tool_seed_input)),
                    )
                    .child(view),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(280.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("tools.seedmap.empty").to_string()),
            )
            .into_any_element()
    }

    pub(crate) fn tool_worldpreview_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let pick = self.tool_button(
            "worldpreview-pick",
            IconName::FolderOpen,
            t!("tools.worldpreview.chooseFolder").to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(pick)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(280.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("tools.worldpreview.empty").to_string()),
            )
            .into_any_element()
    }

    pub(crate) fn tool_status_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let edition = self.tool_status_edition.clone();
        let edition_label = if edition == "bedrock" {
            t!("tools.status.editionBedrock").to_string()
        } else {
            t!("tools.status.editionJava").to_string()
        };
        let edition_select = controls::select_field(
            self,
            "status-edition",
            edition_label,
            vec![
                ("java".into(), t!("tools.status.editionJava").to_string()),
                (
                    "bedrock".into(),
                    t!("tools.status.editionBedrock").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                this.tool_status_edition = if index == 1 { "bedrock" } else { "java" }.into();
                cx.notify();
            }),
            cx,
        );
        let check = self.tool_button(
            "status-check",
            IconName::RefreshCw,
            t!("tools.status.check").to_string(),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::MD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::SM))
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tool_status_input)),
                    )
                    .child(div().w(px(120.)).child(edition_select))
                    .child(check),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(Icon::new(IconName::Radio).size(px(13.)))
                    .child(t!("tools.status.hint").to_string()),
            )
            .into_any_element()
    }

    pub(crate) fn settings_tools_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(index) = self.settings_tool {
            let tool = &TOOLS[index];
            let direction = if self.tool_nav_forward { 24.0 } else { -24.0 };
            let content = match index {
                0 => self.tool_status_panel(cx),
                1 => self.tool_motd_panel(cx),
                2 => self.tool_value_panel(
                    cx,
                    "tools.give.item",
                    "tools.give.itemPlaceholder",
                    "tools.give.generate",
                    &self.tool_give_input,
                ),
                3 => self.tool_value_panel(
                    cx,
                    "tools.entity.type",
                    "tools.entity.typePlaceholder",
                    "tools.entity.generate",
                    &self.tool_entity_input,
                ),
                4 => self.tool_value_panel(
                    cx,
                    "tools.command.input",
                    "tools.command.inputPlaceholder",
                    "tools.command.generate",
                    &self.tool_command_input,
                ),
                5 => self.tool_skinpaint_panel(cx),
                6 => self.tool_seedmap_panel(cx),
                7 => self.tool_worldpreview_panel(cx),
                8 => self.tool_download_panel(cx),
                _ => div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_h(px(240.))
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(t!("settings.tools.pending").to_string())
                    .into_any_element(),
            };
            return div()
                .flex()
                .flex_col()
                .gap(px(spacing::LG))
                .h_full()
                .min_h(px(0.))
                .with_animation(
                    SharedString::from(format!("tool-detail-{index}")),
                    Animation::new(motion::NORMAL).with_easing(motion::ease),
                    move |el, delta| el.opacity(delta).ml(px(direction * (1.0 - delta))),
                )
                .child(
                    self.hoverable(
                        "tool-back",
                        HoverConfig::new()
                            .bg(0x00000000, self.palette.surface_hover)
                            .radius(radius::SM),
                        cx,
                    )
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(spacing::SM))
                    .py(px(4.))
                    .w(px(96.))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_secondary))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings_tool = None;
                        this.tool_nav_forward = false;
                        this.hover_states.clear();
                        cx.notify();
                    }))
                    .child(Icon::new(IconName::ArrowLeft).size(px(14.)))
                    .child(t!("settings.tools.back").to_string()),
                )
                .child(self.settings_card(
                    t!(tool.title_key).to_string(),
                    t!(tool.desc_key).to_string(),
                    content,
                ))
                .into_any_element();
        }
        let cards: Vec<AnyElement> = TOOLS
            .iter()
            .enumerate()
            .map(|(index, tool)| {
                self.hoverable(
                    SharedString::from(format!("tool-card-{index}")),
                    HoverConfig::new()
                        .bg(self.palette.surface_card, self.palette.surface_card)
                        .border(self.palette.border_default, self.palette.brand)
                        .radius(12.),
                    cx,
                )
                .flex()
                .flex_col()
                .items_start()
                .gap(px(6.))
                .min_h(px(100.))
                .p(px(16.))
                .rounded(px(12.))
                .border_1()
                .border_color(rgba(self.palette.border_default))
                .cursor_pointer()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(32.))
                        .mb(px(2.))
                        .rounded(px(6.))
                        .bg(rgba(self.palette.brand_bg))
                        .child(
                            Icon::new(tool.icon)
                                .size(px(20.))
                                .text_color(rgba(self.palette.brand)),
                        ),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(self.palette.text_primary))
                        .child(t!(tool.title_key).to_string()),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(relative(1.5))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!(tool.desc_key).to_string()),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings_tool = Some(index);
                    this.tool_nav_forward = true;
                    cx.notify();
                }))
                .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::LG))
            .overflow_hidden()
            .with_animation(
                SharedString::from("tools-list"),
                Animation::new(motion::NORMAL).with_easing(motion::ease),
                |el, delta| el.opacity(delta),
            )
            .child(
                div()
                    .text_size(px(17.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(self.palette.text_primary))
                    .child(t!("tools.tabs.title").to_string()),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(3)
                    .gap(px(spacing::MD))
                    .children(cards),
            )
            .into_any_element()
    }
}
