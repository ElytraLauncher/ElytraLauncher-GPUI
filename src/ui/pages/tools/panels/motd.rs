use super::*;

const LABEL_W: f32 = 48.0;
const TEXTAREA_MIN_H: f32 = 72.0;
const PREVIEW_SIZE: f32 = 30.0;

impl Shell {
    pub(crate) fn motd_preview(&self) -> AnyElement {
        self.motd_preview_text(&self.tools.motd_text)
    }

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
                    .size(px(PREVIEW_SIZE))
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
                    .min_h(px(TEXTAREA_MIN_H))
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
                            .w(px(LABEL_W)),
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
                            .w(px(LABEL_W)),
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
                            .w(px(LABEL_W)),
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
                            .w(px(LABEL_W)),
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
}
