//! 工具面板：状态、MOTD、下载、种子与地图预览。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::input::Textarea;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::maps::{MapCamera, MapView};
use crate::app::{AuxColorTarget, PopupId, Shell};
use crate::mc::motd::{
    escape_server_properties, gradient_motd, parse_motd, strip_codes, visible_length,
};
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::card::{SectionCard, section_card};
use crate::ui::ds::button::{ButtonTone, IconActionTone, button as ui_button, icon_action};
use crate::ui::ds::divider::Divider;
use crate::ui::ds::progress::{ProgressBar, ProgressTone};
use crate::ui::ds::spinner::Spinner;
use crate::ui::ds::surface::{Surface, interactive_card};
use crate::ui::ds::tag::{Tag, TagTone};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::{StatusDot, Tone};
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::format::fmt_size;
use crate::ui::theme::*;

use crate::ui::components::color::color_swatch;
use crate::ui::components::color_picker::color_picker_popup;
use crate::ui::components::controls;
use crate::ui::ds::field::number_input;
use crate::ui::ds::state::{EmptyState, empty_hint, empty_state};
use elytra_domain::tooldl::{ToolDlSnapshot, ToolDlStatus};

impl Shell {
    /// 工具详情卡（对齐 Tauri `.tool-card`）：紧凑密度 + 标题/副标题。
    pub(crate) fn tool_card(
        &self,
        title: String,
        subtitle: String,
        content: AnyElement,
    ) -> AnyElement {
        section_card(
            self,
            SectionCard::new(content)
                .title(title)
                .subtitle(subtitle)
                .compact(),
        )
    }

    pub(crate) fn tool_button_action(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        disabled: bool,
        action: controls::ActionHandler,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        ui_button(
            SharedString::from(format!("tool-btn-{id}")),
            ButtonTone::Secondary,
            disabled,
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
        self.motd_preview_text(&self.tools.motd_text)
    }

    /// 按任意 § 文本渲染一段 MOTD 效果（用于渐变实时预览）。
    pub(crate) fn motd_preview_text(&self, input: &str) -> AnyElement {
        let segments = parse_motd(input);
        if segments.is_empty() {
            return Text::new(t!("tools.preview.empty").to_string())
                .size(TextSize::Sm)
                .text_color(rgba(color::WHITE_50))
                .flex()
                .items_center()
                .px(px(spacing::N14))
                .py(px(spacing::N10))
                .rounded(px(radius::SM))
                .bg(rgba(color::OVERLAY_35))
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
                    let mut span = Text::new(part.to_string())
                        .size(TextSize::Md)
                        .text_color(rgba(text_color));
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
        let insert_code =
            |code: &str, this: &mut Shell, window: &mut Window, cx: &mut Context<Shell>| {
                let mut text = this.tools.motd_input.read(cx).value().to_string();
                text.push_str(code);
                this.tools.motd_input.update(cx, |state, cx| {
                    state.set_value(text.clone(), window, cx);
                });
                this.tools.motd_text = text;
                cx.notify();
            };
        let open_picker = |this: &mut Shell,
                           target: AuxColorTarget,
                           color: u32,
                           anchor: Bounds<Pixels>,
                           window: &Window,
                           cx: &mut Context<Shell>| {
            if this.popup_is_open(&PopupId::ColorPicker(target)) {
                this.close_aux_color_picker(cx);
            } else {
                this.open_aux_color_picker(target, color, anchor, window, cx);
            }
        };
        let mut swatches: Vec<AnyElement> = COLORS
            .iter()
            .map(|(color, code)| {
                let code = code.to_string();
                color_swatch(
                    SharedString::from(format!("motd-color-{code}")),
                    *color,
                    false,
                    size::ICON_ACTION,
                    cx,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    insert_code(&format!("§{code}"), this, window, cx);
                }))
                .into_any_element()
            })
            .collect();
        let custom_color = self.tools.motd_custom_color;
        let custom_anchor = std::rc::Rc::new(std::cell::Cell::new(Bounds::default()));
        let custom_anchor_canvas = canvas(
            {
                let anchor = custom_anchor.clone();
                move |bounds, _, _| anchor.set(bounds)
            },
            |_, _, _, _| {},
        )
        .size_full();
        let custom_trigger = div()
            .relative()
            .id("motd-custom-color")
            .size(px(size::ICON_ACTION))
            .cursor_pointer()
            .child(
                Surface::outline()
                    .relative()
                    .size_full()
                    .rounded(px(radius::XS))
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(hsla(0.0, 0.9, 0.55, 1.0), 0.),
                        linear_color_stop(hsla(0.72, 0.9, 0.55, 1.0), 1.),
                    ))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .child(custom_anchor_canvas),
                    ),
            )
            .on_click(cx.listener({
                let anchor = custom_anchor.clone();
                move |this, _, window, cx| {
                    open_picker(
                        this,
                        AuxColorTarget::MotdColor,
                        custom_color,
                        anchor.get(),
                        window,
                        cx,
                    );
                }
            }))
            .into_any_element();
        swatches.push(custom_trigger);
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
                    SharedString::from(format!("motd-style-{code}")),
                    ButtonTone::Ghost,
                    false,
                    cx,
                )
                .size(px(size::ICON_BOX_MD))
                .px(px(0.))
                .activate(cx, move |this, window, cx| {
                    insert_code(&format!("§{code}"), this, window, cx);
                })
                .child(Icon::new(*icon).size(px(size::ICON_SM)))
                .into_any_element()
            })
            .collect();
        let clear = ui_button("motd-clear", ButtonTone::Secondary, false, cx)
            .gap(px(spacing::N6))
            .h(px(size::INPUT_H))
            .px(px(spacing::N14))
            .activate(cx, |this, window, cx| {
                let text = strip_codes(&this.tools.motd_text);
                this.tools.motd_text = text.clone();
                this.tools.motd_input.update(cx, |state, cx| {
                    state.set_value(text, window, cx);
                });
                cx.notify();
            })
            .child(Icon::new(IconName::Eraser).size(px(size::ICON_SM)))
            .child(t!("tools.motd.clearFormat").to_string());
        let copy_raw = self.tool_button_action(
            "motd-copy-raw",
            IconName::Copy,
            t!("tools.motd.copyRaw").to_string(),
            false,
            std::rc::Rc::new(|this, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                    this.tools.motd_text.clone(),
                ));
                this.push_sys_log(t!("tools.motd.copiedRaw").to_string());
                this.show_toast(t!("tools.motd.copiedRaw").to_string(), cx);
                cx.notify();
            }),
            cx,
        );
        let copy_escaped = self.tool_button_action(
            "motd-copy-escaped",
            IconName::Copy,
            t!("tools.motd.copyEscaped").to_string(),
            false,
            std::rc::Rc::new(|this, cx| {
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                    escape_server_properties(&this.tools.motd_text),
                ));
                this.push_sys_log(t!("tools.motd.copiedEscaped").to_string());
                this.show_toast(t!("tools.motd.copiedEscaped").to_string(), cx);
                cx.notify();
            }),
            cx,
        );
        let grad_from = self.tools.motd_grad_from;
        let grad_to = self.tools.motd_grad_to;
        let grad_swatch =
            |id: &'static str, color: u32, target: AuxColorTarget, cx: &mut Context<Shell>| {
                let anchor = std::rc::Rc::new(std::cell::Cell::new(Bounds::default()));
                let anchor_canvas = canvas(
                    {
                        let anchor = anchor.clone();
                        move |bounds, _, _| anchor.set(bounds)
                    },
                    |_, _, _, _| {},
                )
                .size_full();
                div()
                    .relative()
                    .id(id)
                    .size(px(30.))
                    .cursor_pointer()
                    .child(
                        Surface::outline()
                            .relative()
                            .size_full()
                            .rounded(px(radius::XS))
                            .bg(rgba(color))
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .size_full()
                                    .child(anchor_canvas),
                            ),
                    )
                    .on_click(cx.listener({
                        let anchor = anchor.clone();
                        move |this, _, window, cx| {
                            let color = match target {
                                AuxColorTarget::MotdGradFrom => this.tools.motd_grad_from,
                                AuxColorTarget::MotdGradTo => this.tools.motd_grad_to,
                                _ => this.tools.motd_custom_color,
                            };
                            open_picker(this, target, color, anchor.get(), window, cx);
                        }
                    }))
                    .into_any_element()
            };
        let apply_gradient = ui_button("motd-gradient", ButtonTone::Secondary, false, cx)
            .gap(px(spacing::N6))
            .h(px(size::INPUT_H))
            .px(px(spacing::N14))
            .activate(cx, |this, window, cx| {
                let text = gradient_motd(
                    &this.tools.motd_text,
                    this.tools.motd_grad_from,
                    this.tools.motd_grad_to,
                );
                this.tools.motd_text = text.clone();
                this.tools.motd_input.update(cx, |state, cx| {
                    state.set_value(text, window, cx);
                });
                cx.notify();
            })
            .child(t!("tools.motd.applyGradient").to_string());
        let broadcast = self.settings.online.broadcast.clone();
        let online_label = if broadcast.trim().is_empty() {
            t!("tools.motd.onlineAuto").to_string()
        } else {
            t!("tools.motd.onlineCustom").to_string()
        };
        let set_advertise = ui_button(
            "motd-set-advertise",
            ButtonTone::Secondary,
            self.tools.motd_text.trim().is_empty(),
            cx,
        )
        .gap(px(spacing::N6))
        .h(px(size::INPUT_H))
        .px(px(spacing::N14))
        .activate(cx, |this, _, cx| {
            this.settings.online.broadcast = this.tools.motd_text.clone();
            this.settings.save();
            this.push_sys_log(t!("tools.motd.advertiseSet").to_string());
            this.show_toast(t!("tools.motd.advertiseSet").to_string(), cx);
            cx.notify();
        })
        .child(Icon::new(IconName::Save).size(px(size::ICON_SM)))
        .child(t!("tools.motd.setAdvertise").to_string());
        let count = visible_length(&self.tools.motd_text);
        let gradient_plain = strip_codes(&self.tools.motd_text);
        let gradient_sample_text = if gradient_plain.trim().is_empty() {
            t!("tools.motd.gradientPreview").to_string()
        } else {
            gradient_plain
        };
        let gradient_sample = gradient_motd(&gradient_sample_text, grad_from, grad_to);
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(
                div()
                    .min_h(px(72.))
                    .child(Textarea::new(&self.tools.motd_input)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(
                        Text::new(t!("tools.motd.color").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs)
                            .w(px(48.)),
                    )
                    .children(swatches),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(
                        Text::new(t!("tools.motd.style").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs)
                            .w(px(48.)),
                    )
                    .children(style_buttons)
                    .child(div().flex_1())
                    .child(clear),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(
                        Text::new(t!("tools.motd.gradient").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs)
                            .w(px(48.)),
                    )
                    .child(grad_swatch(
                        "motd-grad-from",
                        grad_from,
                        AuxColorTarget::MotdGradFrom,
                        cx,
                    ))
                    .child(Text::new("→").tone(TextTone::Tertiary).size(TextSize::Sm))
                    .child(grad_swatch(
                        "motd-grad-to",
                        grad_to,
                        AuxColorTarget::MotdGradTo,
                        cx,
                    ))
                    .child(apply_gradient),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.motd.gradientPreview").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs)
                            .w(px(48.)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(self.motd_preview_text(&gradient_sample)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        Text::new(t!("tools.motd.preview").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm),
                    )
                    .child(
                        Text::new(
                            t!("tools.motd.charCount", count = count.to_string()).to_string(),
                        )
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm),
                    ),
            )
            .child(self.motd_preview())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(copy_raw)
                    .child(copy_escaped),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .pt(px(spacing::N8))
                    .child(Divider::horizontal().absolute().top_0().left_0())
                    .child(
                        Icon::new(IconName::Server)
                            .size(px(size::ICON_SM))
                            .text_color(rgba(Tone::Neutral.color(cx))),
                    )
                    .child(
                        Text::new(format!(
                            "{}{}",
                            t!("tools.motd.onlineCurrent"),
                            online_label
                        ))
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm)
                        .flex_1(),
                    )
                    .child(set_advertise),
            )
            .child({
                let root_bounds = self.tools.aux_picker_root.clone();
                div().absolute().top_0().left_0().size_full().child(
                    canvas(move |bounds, _, _| root_bounds.set(bounds), |_, _, _, _| {})
                        .size_full(),
                )
            })
            .children(if self.tools.aux_picker_target.is_some() {
                Some(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| this.close_aux_color_picker(cx)),
                        ),
                )
            } else {
                None
            })
            .children(if self.tools.aux_picker_target.is_some() {
                let pos = self.tools.aux_picker_pos;
                Some(
                    div()
                        .absolute()
                        .left(px(f32::from(pos.x)))
                        .top(px(f32::from(pos.y)))
                        .child(color_picker_popup(
                            self,
                            &self.tools.aux_picker,
                            std::rc::Rc::new(|this, window, cx, color| {
                                this.commit_aux_color(color, window, cx)
                            }),
                            std::rc::Rc::new(|this, cx| this.close_aux_color_picker(cx)),
                            cx,
                        )),
                )
            } else {
                None
            })
            .into_any_element()
    }

    pub(crate) fn tool_download_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let start = ui_button("tdl-start", ButtonTone::Primary, false, cx)
            .gap(px(spacing::N6))
            .on_click(cx.listener(|this, _, window, cx| {
                this.start_tool_download(window, cx);
            }))
            .child(Icon::new(IconName::Download).size(px(size::ICON_SM)))
            .child(t!("tools.download.start").to_string());
        let clear = self.tool_button_action(
            "tdl-clear",
            IconName::Trash,
            t!("tools.download.clearFinished").to_string(),
            false,
            std::rc::Rc::new(|this, cx| this.clear_tool_downloads(cx)),
            cx,
        );
        let pick_dir = ui_button("tdl-pick-dir", ButtonTone::Secondary, false, cx)
            .gap(px(spacing::N6))
            .px(px(spacing::N16))
            .rounded(px(radius::MD))
            .on_click(cx.listener(|this, _, window, cx| this.pick_tool_dl_dir(window, cx)))
            .child(Icon::new(IconName::FolderOpen).size(px(size::ICON_SM)))
            .child(
                Text::new(t!("tools.download.chooseDir").to_string())
                    .tone(TextTone::Secondary)
                    .size(TextSize::Sm)
                    .weight(FontWeight::MEDIUM),
            );
        let tasks: Vec<AnyElement> = self
            .tools
            .tool_dl_tasks
            .iter()
            .map(|task| self.tool_download_task_card(task, cx))
            .collect();
        let task_list: AnyElement = if tasks.is_empty() {
            empty_state(
                self,
                EmptyState::panel(t!("tools.download.empty").to_string(), 120.),
            )
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N8))
                .w_full()
                .min_w(px(0.))
                .children(tasks)
                .into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(controls::text_area(
                self,
                &self.tools.tool_dl_urls_input,
                84.,
                self.download.urls_focused,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.download.saveDir").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(56.)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(controls::text_field(self, &self.tools.tool_dl_dir_input)),
                    )
                    .child(pick_dir),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N16))
                    .child(
                        Text::new(t!("tools.download.concurrent").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm),
                    )
                    .child(number_input(self, &self.tools.tool_dl_files_input, 56.))
                    .child(
                        Text::new(t!("tools.download.segments").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm),
                    )
                    .child(number_input(self, &self.tools.tool_dl_segments_input, 56.)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(start)
                    .child(clear),
            )
            .child(task_list)
            .into_any_element()
    }

    fn tool_download_task_card(&self, task: &ToolDlSnapshot, cx: &mut Context<Self>) -> AnyElement {
        let status = task.status;
        let (status_label, status_tone) = match status {
            ToolDlStatus::Queued => (
                t!("tools.download.statusQueued").to_string(),
                TagTone::Neutral,
            ),
            ToolDlStatus::Downloading => (
                t!("tools.download.statusDownloading").to_string(),
                TagTone::Brand,
            ),
            ToolDlStatus::Paused => (
                t!("tools.download.statusPaused").to_string(),
                TagTone::Warning,
            ),
            ToolDlStatus::Done => (
                t!("tools.download.statusDone").to_string(),
                TagTone::Success,
            ),
            ToolDlStatus::Error => (
                t!("tools.download.statusError").to_string(),
                TagTone::Danger,
            ),
            ToolDlStatus::Cancelled => (
                t!("tools.download.statusCancelled").to_string(),
                TagTone::Neutral,
            ),
        };
        let mode = match status {
            ToolDlStatus::Queued => t!("tools.download.modeWaiting").to_string(),
            ToolDlStatus::Downloading
                if task.segments == 0 || (!task.ranged && task.segments > 1) =>
            {
                t!("tools.download.modeProbing").to_string()
            }
            ToolDlStatus::Downloading if task.ranged => t!(
                "tools.download.modeSegments",
                count = task.segments.max(1).to_string()
            )
            .to_string(),
            ToolDlStatus::Downloading => t!("tools.download.modeSingle").to_string(),
            _ => String::new(),
        };
        let percent = if task.total > 0 {
            (task.downloaded as f32 / task.total as f32 * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };
        let mut meta = Vec::new();
        if task.total > 0 {
            meta.push(format!(
                "{} / {}",
                fmt_size(task.downloaded),
                fmt_size(task.total)
            ));
        } else if task.downloaded > 0 {
            meta.push(fmt_size(task.downloaded));
        }
        if task.speed > 0 {
            meta.push(format!("{}/s", fmt_size(task.speed)));
            if task.total > task.downloaded {
                let remaining = (task.total - task.downloaded) / task.speed;
                meta.push(
                    t!(
                        "tools.download.remaining",
                        eta = fmt_download_eta(remaining)
                    )
                    .to_string(),
                );
            }
        }
        let progress_tone = match status {
            ToolDlStatus::Done => ProgressTone::Success,
            ToolDlStatus::Error => ProgressTone::Danger,
            _ => ProgressTone::Brand,
        };
        let id = task.id.clone();
        let mut actions: Vec<AnyElement> = Vec::new();
        if status == ToolDlStatus::Downloading {
            let action_id = id.clone();
            actions.push(
                icon_action(
                    self,
                    SharedString::from(format!("tdl-pause-{id}")),
                    IconName::Pause,
                    IconActionTone::Neutral,
                    size::ICON_BOX,
                    cx,
                )
                .tip(t!("tools.download.pause"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.pause_tool_download(&action_id, cx);
                }))
                .into_any_element(),
            );
        }
        if matches!(status, ToolDlStatus::Paused | ToolDlStatus::Error) {
            let action_id = id.clone();
            actions.push(
                icon_action(
                    self,
                    SharedString::from(format!("tdl-resume-{id}")),
                    IconName::Play,
                    IconActionTone::Neutral,
                    size::ICON_BOX,
                    cx,
                )
                .tip(t!("tools.download.resume"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.resume_tool_download(&action_id, cx);
                }))
                .into_any_element(),
            );
        }
        if matches!(status, ToolDlStatus::Queued | ToolDlStatus::Downloading) {
            let action_id = id.clone();
            actions.push(
                icon_action(
                    self,
                    SharedString::from(format!("tdl-cancel-{id}")),
                    IconName::X,
                    IconActionTone::Neutral,
                    size::ICON_BOX,
                    cx,
                )
                .tip(t!("tools.download.cancel"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.cancel_tool_download(&action_id, cx);
                }))
                .into_any_element(),
            );
        }
        if status == ToolDlStatus::Done {
            let action_id = id.clone();
            actions.push(
                icon_action(
                    self,
                    SharedString::from(format!("tdl-folder-{id}")),
                    IconName::FolderOpen,
                    IconActionTone::Neutral,
                    size::ICON_BOX,
                    cx,
                )
                .tip(t!("tools.download.openFolder"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_tool_download_folder(&action_id, cx);
                }))
                .into_any_element(),
            );
        }
        if matches!(
            status,
            ToolDlStatus::Done | ToolDlStatus::Error | ToolDlStatus::Cancelled
        ) {
            let action_id = id.clone();
            actions.push(
                icon_action(
                    self,
                    SharedString::from(format!("tdl-remove-{id}")),
                    IconName::Trash,
                    IconActionTone::Neutral,
                    size::ICON_BOX,
                    cx,
                )
                .tip(t!("tools.download.remove"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.remove_tool_download(&action_id, cx);
                }))
                .into_any_element(),
            );
        }
        let mut card = Surface::card()
            .flex()
            .flex_col()
            .gap(px(spacing::N6))
            .w_full()
            .min_w(px(0.))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .w_full()
                    .min_w(px(0.))
                    .child(
                        Text::new(task.file_name.clone())
                            .tone(TextTone::Primary)
                            .size(TextSize::Sm)
                            .weight(FontWeight::MEDIUM)
                            .flex_1()
                            .min_w(px(0.))
                            .truncate(),
                    )
                    .child(Tag::tone(status_label, status_tone).tiny())
                    .children(
                        (!mode.is_empty())
                            .then(|| Text::new(mode).tone(TextTone::Tertiary).size(TextSize::Xxs)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N2))
                            .children(actions),
                    ),
            );
        if matches!(
            status,
            ToolDlStatus::Queued | ToolDlStatus::Downloading | ToolDlStatus::Paused
        ) {
            card = card.child(
                ProgressBar::new(
                    SharedString::from(format!("tdl-progress-{}", task.id)),
                    percent,
                    4.0,
                )
                .tone(progress_tone),
            );
        }
        if !meta.is_empty() {
            card = card.child(
                Text::new(meta.join(" · "))
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xs)
                    .w_full()
                    .min_w(px(0.))
                    .whitespace_normal(),
            );
        }
        if let Some(error) = task.error.as_deref() {
            card = card.child(
                Text::new(crate::ui::format::format_error_text(error))
                    .tone(TextTone::Danger)
                    .size(TextSize::Xs)
                    .w_full()
                    .min_w(px(0.))
                    .whitespace_normal(),
            );
        }
        card.into_any_element()
    }

    pub(crate) fn tool_status_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let edition = self.tools.tool_status_edition.clone();
        let edition_label = match edition.as_str() {
            "bedrock" => t!("tools.status.editionBedrock").to_string(),
            "java" => t!("tools.status.editionJava").to_string(),
            _ => t!("tools.status.editionAuto").to_string(),
        };
        let edition_select = controls::select_field(
            self,
            "status-edition",
            edition_label,
            vec![
                ("auto".into(), t!("tools.status.editionAuto").to_string()),
                ("java".into(), t!("tools.status.editionJava").to_string()),
                (
                    "bedrock".into(),
                    t!("tools.status.editionBedrock").to_string(),
                ),
            ],
            std::rc::Rc::new(|index, this, cx| {
                this.tools.tool_status_edition = ["auto", "java", "bedrock"][index.min(2)].into();
                // 版本切换后旧结果不再可信，同时让在途探测的响应失效。
                this.tools.tool_status_gen = this.tools.tool_status_gen.wrapping_add(1);
                this.tools.tool_status_loading = false;
                this.tools.tool_status_result = None;
                this.tools.tool_status_favicon = None;
                this.tools.tool_status_error = None;
                this.tools.tool_status_elapsed_ms = 0;
                cx.notify();
            }),
            cx,
        );
        let loading = self.tools.tool_status_loading;
        let check = self.tool_button_action(
            "status-check",
            IconName::RefreshCw,
            if loading {
                t!("tools.status.checking").to_string()
            } else {
                t!("tools.status.check").to_string()
            },
            loading,
            std::rc::Rc::new(|this, cx| this.check_server_status(cx)),
            cx,
        );
        let error = self.tools.tool_status_error.clone();
        let result = self.tools.tool_status_result.clone();
        let favicon = self.tools.tool_status_favicon.clone();
        let elapsed_ms = self.tools.tool_status_elapsed_ms;
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .w_full()
            .min_w(px(0.));
        if loading {
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(Spinner::new().size(px(size::ICON_SM)).tone(TextTone::Brand))
                    .child(
                        Text::new(t!("tools.status.checking").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm),
                    ),
            );
        } else if let Some(error) = error {
            body = body.child(
                Text::new(error)
                    .tone(TextTone::Danger)
                    .size(TextSize::Sm)
                    .w_full()
                    .min_w(px(0.))
                    .whitespace_normal(),
            );
        } else if let Some(status) = result {
            let online_label = match status.edition.as_str() {
                "bedrock" => t!("tools.status.onlineBedrock").to_string(),
                "java" => t!("tools.status.onlineJava").to_string(),
                _ => t!("tools.status.noResponse").to_string(),
            };
            let sample = status.player_sample.clone();
            let more = status.online_players.saturating_sub(sample.len() as u32);
            body = body.child(
                Surface::page()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N10))
                    .w_full()
                    .min_w(px(0.))
                    .p(px(spacing::N12))
                    .rounded(px(radius::SM))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N10))
                            .w_full()
                            .min_w(px(0.))
                            .children(favicon.map(|icon| {
                                img(ImageSource::Render(icon))
                                    .size(px(48.))
                                    .flex_none()
                                    .rounded(px(radius::SM))
                                    .into_any_element()
                            }))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(spacing::N2))
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(spacing::N8))
                                            .flex_wrap()
                                            .child(StatusDot::new(Tone::Success, 6.0))
                                            .child(
                                                Text::new(online_label)
                                                    .tone(TextTone::Success)
                                                    .size(TextSize::Sm)
                                                    .weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(
                                                Text::new(format!("{elapsed_ms} ms"))
                                                    .tone(TextTone::Tertiary)
                                                    .size(TextSize::Xs),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(spacing::N8))
                                            .flex_wrap()
                                            .child(
                                                Text::new(status.version_name.clone())
                                                    .tone(TextTone::Secondary)
                                                    .size(TextSize::Sm),
                                            )
                                            .children(status.protocol.map(|protocol| {
                                                Text::new(t!(
                                                    "tools.status.protocol",
                                                    protocol = protocol.to_string()
                                                ))
                                                .tone(TextTone::Tertiary)
                                                .size(TextSize::Xs)
                                                .into_any_element()
                                            })),
                                    )
                                    .child(
                                        Text::new(t!(
                                            "tools.status.playersOnline",
                                            online = status.online_players.to_string(),
                                            max = status.max_players.to_string()
                                        ))
                                        .tone(TextTone::Secondary)
                                        .size(TextSize::Sm),
                                    ),
                            ),
                    )
                    .child(
                        Text::new("MOTD")
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs)
                            .weight(FontWeight::SEMIBOLD),
                    )
                    .child(self.motd_preview_text(&status.motd))
                    .children((!sample.is_empty()).then(|| {
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(spacing::N4))
                            .w_full()
                            .min_w(px(0.))
                            .child(
                                Text::new(t!("tools.status.playerSample").to_string())
                                    .tone(TextTone::Tertiary)
                                    .size(TextSize::Xs),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N4))
                                    .flex_wrap()
                                    .children(sample.into_iter().map(|name| {
                                        Tag::tone(name, TagTone::Neutral).tiny().into_any_element()
                                    }))
                                    .children((more > 0).then(|| {
                                        Text::new(t!(
                                            "tools.status.andMore",
                                            count = more.to_string()
                                        ))
                                        .tone(TextTone::Tertiary)
                                        .size(TextSize::Xs)
                                        .into_any_element()
                                    })),
                            )
                    })),
            );
        } else {
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .child(Icon::new(IconName::Radio).size(px(size::ICON_SM)))
                    .child(empty_hint(self, t!("tools.status.hint").to_string())),
            );
        }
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
                    .child(
                        div()
                            .w(relative(0.16))
                            .min_w(px(110.))
                            .max_w(px(170.))
                            .child(edition_select),
                    )
                    .child(check),
            )
            .child(body)
            .into_any_element()
    }
}

/// 地图右上角缩放控件（+ / − / 重置）。
pub(crate) fn map_zoom_controls(
    shell: &Shell,
    view: &MapView,
    prefix: &'static str,
    reset: Option<MapCamera>,
    horizontal: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let view_in = view.clone();
    let zoom_in = icon_action(
        shell,
        format!("{prefix}-zoom-in"),
        IconName::Plus,
        IconActionTone::Neutral,
        26.,
        cx,
    )
    .on_click(cx.listener(move |_, _, _, cx| {
        view_in.zoom_center(1.25);
        cx.notify();
    }));
    let view_out = view.clone();
    let zoom_out = icon_action(
        shell,
        format!("{prefix}-zoom-out"),
        IconName::Minus,
        IconActionTone::Neutral,
        26.,
        cx,
    )
    .on_click(cx.listener(move |_, _, _, cx| {
        view_out.zoom_center(0.8);
        cx.notify();
    }));
    let view_reset = view.clone();
    let reset_btn = reset.map(|reset| {
        icon_action(
            shell,
            format!("{prefix}-zoom-reset"),
            IconName::RotateCcw,
            IconActionTone::Neutral,
            26.,
            cx,
        )
        .on_click(cx.listener(move |_, _, _, cx| {
            view_reset.set_camera(reset);
            cx.notify();
        }))
    });
    let bar = interactive_card(format!("{prefix}-zoom-bar"), cx)
        .flex()
        .gap(px(spacing::N2))
        .p(px(spacing::N2))
        .rounded(px(radius::MD))
        .shadow_md()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
    let bar = if horizontal {
        bar.flex_row()
    } else {
        bar.flex_col()
    };
    bar.child(zoom_in)
        .child(zoom_out)
        .children(reset_btn)
        .into_any_element()
}

fn fmt_download_eta(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// 地图空白态：无边框、居中；与旧前端 `.wp-center` / `.smt-map` 空态一致。
pub(crate) fn map_empty(_shell: &Shell, icon: IconName, title: String, hint: String) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(spacing::N8))
        .p(px(spacing::N24))
        .child(Icon::new(icon).size(px(44.)))
        .child(
            Text::new(title)
                .tone(TextTone::Secondary)
                .size(TextSize::Base),
        )
        .children(
            (!hint.is_empty()).then(|| Text::new(hint).tone(TextTone::Tertiary).size(TextSize::Xs)),
        )
        .into_any_element()
}
