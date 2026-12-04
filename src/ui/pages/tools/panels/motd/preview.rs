use super::super::*;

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
}
