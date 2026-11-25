//! 设置页：左侧导航 + 各设置面板（对齐原版 Settings.vue 结构）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::core::tools::motd::parse_motd;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonTone, button as ui_button};
use crate::ui::theme::*;

use crate::ui::components::controls;
use crate::ui::motion::HoverConfig;

use super::TOOLS;

impl Shell {
    /// 工具详情卡（对齐 Tauri `.tool-card`）：16×18 内边距、8px 圆角、标题 15 / 副标题 12。
    pub(crate) fn tool_card(
        &self,
        title: String,
        subtitle: String,
        content: AnyElement,
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .w_full()
            .min_w(px(0.))
            .px(px(spacing::N18))
            .py(px(spacing::N16))
            .bg(rgba(self.palette.surface_card))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .rounded(px(radius::MD))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .mb(px(spacing::N14))
                    .child(
                        div()
                            .text_size(px(font::LG))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(self.palette.text_primary))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(subtitle),
                    ),
            )
            .child(content)
            .into_any_element()
    }

    pub(crate) fn tool_button(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label_for_log = label.clone();
        ui_button(
            self,
            SharedString::from(format!("tool-btn-{id}")),
            ButtonTone::Secondary,
            false,
            cx,
        )
        .gap(px(spacing::N6))
        .px(px(spacing::N16))
        .rounded(px(radius::MD))
        .activate(cx, move |this, _, cx| {
            this.push_sys_log(t!("logs.migrating", label = label_for_log.clone()).to_string());
            cx.notify();
        })
        .child(Icon::new(icon).size(px(size::ICON_SM)))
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
        ui_button(
            self,
            SharedString::from(format!("tool-btn-{id}")),
            ButtonTone::Secondary,
            false,
            cx,
        )
        .gap(px(spacing::N6))
        .px(px(spacing::N16))
        .rounded(px(radius::MD))
        .activate(cx, move |this, _, cx| {
            action(this, cx);
            cx.notify();
        })
        .child(Icon::new(icon).size(px(size::ICON_SM)))
        .child(label)
        .into_any_element()
    }

    /// MOTD 游戏内效果预览：按 § 码渲染颜色/样式，深色输出区。
    pub(crate) fn motd_preview(&self) -> AnyElement {
        let segments = parse_motd(&self.tools.motd_text);
        if segments.is_empty() {
            return div()
                .flex()
                .items_center()
                .px(px(spacing::N14))
                .py(px(spacing::N10))
                .rounded(px(radius::SM))
                .bg(rgba(color::OVERLAY_35))
                .text_size(px(font::SM))
                .text_color(rgba(color::WHITE_50))
                .child(t!("tools.preview.empty").to_string())
                .into_any_element();
        }
        let mut lines: Vec<Vec<AnyElement>> = vec![Vec::new()];
        for segment in &segments {
            let text_color = segment.color.unwrap_or(color::WHITE);
            let text: String = if segment.obfuscated {
                segment
                    .text
                    .chars()
                    .map(|ch| if ch == '\n' { '\n' } else { '?' })
                    .collect()
            } else {
                segment.text.clone()
            };
            let mut parts = text.split('\n').peekable();
            while let Some(part) = parts.next() {
                if !part.is_empty() {
                    let mut span = div()
                        .text_size(px(font::MD))
                        .text_color(rgba(text_color))
                        .child(part.to_string());
                    if segment.bold {
                        span = span.font_weight(FontWeight::BOLD);
                    }
                    if segment.italic {
                        span = span.italic();
                    }
                    if segment.underline {
                        span = span.underline();
                    }
                    if segment.strikethrough {
                        span = span.line_through();
                    }
                    if let Some(last) = lines.last_mut() {
                        last.push(span.into_any_element());
                    }
                }
                if parts.peek().is_some() {
                    lines.push(Vec::new());
                }
            }
        }
        let rows: Vec<AnyElement> = lines
            .into_iter()
            .map(|spans| div().flex().flex_row().children(spans).into_any_element())
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .px(px(spacing::N14))
            .py(px(spacing::N10))
            .rounded(px(radius::SM))
            .bg(rgba(color::OVERLAY_35))
            .line_height(relative(font::LH_LOOSE))
            .children(rows)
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
                    .size(px(size::ICON_ACTION))
                    .rounded(px(radius::XS))
                    .bg(rgba(*color))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let mut text = this.tools.motd_input.read(cx).value().to_string();
                        text.push_str(&format!("§{code}"));
                        this.tools.motd_input.update(cx, |state, cx| {
                            state.set_value(text.clone(), window, cx);
                        });
                        this.tools.motd_text = text;
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();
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
                ui_button(
                    self,
                    SharedString::from(format!("motd-style-{code}")),
                    ButtonTone::Ghost,
                    false,
                    cx,
                )
                .size(px(size::ICON_BOX_MD))
                .px(px(0.))
                .activate(cx, move |this, window, cx| {
                    let mut text = this.tools.motd_input.read(cx).value().to_string();
                    text.push_str(&format!("§{code}"));
                    this.tools.motd_input.update(cx, |state, cx| {
                        state.set_value(text.clone(), window, cx);
                    });
                    this.tools.motd_text = text;
                    cx.notify();
                })
                .child(Icon::new(*icon).size(px(size::ICON_SM)))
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
        let count = self.tools.motd_text.chars().count();
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(
                div()
                    .min_h(px(84.))
                    .child(Textarea::new(&self.tools.motd_input)),
            )
            .child(self.motd_preview())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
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
                    .gap(px(spacing::N6))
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
                    .gap(px(spacing::N16))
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
            .gap(px(spacing::N6))
            .px(px(spacing::N16))
            .py(px(spacing::N8))
            .rounded(px(radius::MD))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .cursor_pointer()
            .text_size(px(font::SM))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgba(self.palette.text_secondary))
            .on_click(cx.listener(|this, _, _, cx| {
                this.tools.tool_dl_max_files = this
                    .tools
                    .tool_dl_files_input
                    .read(cx)
                    .value()
                    .trim()
                    .parse()
                    .unwrap_or(3);
                this.tools.tool_dl_segments = this
                    .tools
                    .tool_dl_segments_input
                    .read(cx)
                    .value()
                    .trim()
                    .parse()
                    .unwrap_or(8);
                this.push_sys_log(format!(
                    "{}: {} / {}",
                    t!("tools.download.start"),
                    this.tools.tool_dl_max_files,
                    this.tools.tool_dl_segments
                ));
                cx.notify();
            }))
            .child(Icon::new(IconName::Download).size(px(size::ICON_SM)))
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
            .gap(px(spacing::N12))
            .child(controls::text_area(
                self,
                &self.tools.tool_dl_urls_input,
                84.,
                self.dl_urls_focused,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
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
                            .child(controls::text_field(self, &self.tools.tool_dl_dir_input)),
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
                    .gap(px(spacing::N16))
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("tools.download.concurrent").to_string()),
                    )
                    .child(
                        div()
                            .w(px(56.))
                            .child(Input::new(&self.tools.tool_dl_files_input).h(px(30.))),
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
                            .child(Input::new(&self.tools.tool_dl_segments_input).h(px(30.))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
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
            .gap(px(spacing::N12))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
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
                            .child(controls::text_field(self, &self.tools.tool_seed_input)),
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
            .gap(px(spacing::N12))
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
        let edition = self.tools.tool_status_edition.clone();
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
                this.tools.tool_status_edition = if index == 1 { "bedrock" } else { "java" }.into();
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
            .gap(px(spacing::N12))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tools.tool_status_input)),
                    )
                    .child(div().w(px(120.)).child(edition_select))
                    .child(check),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .text_size(px(font::XS))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(Icon::new(IconName::Radio).size(px(size::ICON_SM)))
                    .child(t!("tools.status.hint").to_string()),
            )
            .into_any_element()
    }

    pub(crate) fn settings_tools_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(index) = self.settings_tool {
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
                .gap(px(spacing::N16))
                .h_full()
                .min_h(px(0.))
                .with_animation(
                    SharedString::from(format!("tool-detail-{index}")),
                    Animation::new(motion::NORMAL).with_easing(motion::ease),
                    move |el, delta| el.opacity(delta),
                )
                .child(
                    self.hoverable(
                        "tool-back",
                        HoverConfig::new()
                            .bg(color::TRANSPARENT, self.palette.surface_hover)
                            .radius(radius::SM),
                        cx,
                    )
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .px(px(spacing::N8))
                    .py(px(spacing::N4))
                    .w(px(96.))
                    .rounded(px(radius::SM))
                    .cursor_pointer()
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_secondary))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings_tool = None;
                        this.hover_states.clear();
                        cx.notify();
                    }))
                    .child(Icon::new(IconName::ArrowLeft).size(px(size::ICON_SM)))
                    .child(t!("settings.tools.back").to_string()),
                )
                .child(self.tool_card(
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
                .gap(px(spacing::N6))
                .min_h(px(100.))
                .p(px(spacing::N16))
                .rounded(px(radius::LG))
                .border_1()
                .border_color(rgba(self.palette.border_default))
                .cursor_pointer()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(size::CREDIT_ICON_BOX))
                        .mb(px(spacing::N2))
                        .rounded(px(radius::SM))
                        .bg(rgba(self.palette.brand_bg))
                        .child(
                            Icon::new(tool.icon)
                                .size(px(size::ICON_BOX))
                                .text_color(rgba(self.palette.brand)),
                        ),
                )
                .child(
                    div()
                        .text_size(px(font::MD))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(self.palette.text_primary))
                        .child(t!(tool.title_key).to_string()),
                )
                .child(
                    div()
                        .text_size(px(font::SM))
                        .line_height(relative(font::LH_NORMAL))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!(tool.desc_key).to_string()),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings_tool = Some(index);
                    cx.notify();
                }))
                .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N16))
            .overflow_hidden()
            .with_animation(
                SharedString::from("tools-list"),
                Animation::new(motion::NORMAL).with_easing(motion::ease),
                |el, delta| el.opacity(delta),
            )
            .child(
                div()
                    .text_size(px(font::XXL))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgba(self.palette.text_primary))
                    .child(t!("tools.tabs.title").to_string()),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(3)
                    .gap(px(spacing::N12))
                    .children(cards),
            )
            .into_any_element()
    }
}
