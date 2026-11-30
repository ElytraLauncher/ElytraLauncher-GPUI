//! 设置页：启动器日志卡。读取在后台线程完成，避免大文件阻塞 UI。

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::ui::ds::scroll::ScrollableElement;
use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::components::card::{SectionCard, section_card};
use crate::ui::components::controls;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

/// 只读日志尾部：大日志不整体载入内存，UI 只展示最近 200 行。
const LOG_TAIL_BYTES: u64 = 512 * 1024;
const LOG_TAIL_LINES: usize = 200;

impl Shell {
    pub(crate) fn settings_log_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let small_btn = |id: &'static str,
                         icon: IconName,
                         label: String,
                         action: controls::ActionHandler|
         -> AnyElement {
            action_button(
                self,
                SharedString::from(format!("slog-{id}")),
                Some(icon),
                label,
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .activate(cx, move |this, _, cx| {
                action(this, cx);
                cx.notify();
            })
            .into_any_element()
        };
        let log_dir = elytra_domain::util::config_dir();
        let open_dir = small_btn(
            "open-dir",
            IconName::FolderOpen,
            t!("settings.log.openDir").to_string(),
            std::rc::Rc::new(move |this: &mut Shell, cx: &mut Context<Shell>| {
                cx.open_with_system(&log_dir);
                this.push_sys_log(
                    t!("logs.openDir", path = log_dir.display().to_string()).to_string(),
                );
            }),
        );
        let refresh = small_btn(
            "refresh",
            IconName::RefreshCw,
            t!("settings.log.refresh").to_string(),
            std::rc::Rc::new(|this: &mut Shell, cx: &mut Context<Shell>| {
                this.load_launcher_log(cx);
            }),
        );
        let text = if self.log_loading {
            t!("settings.log.loading").to_string()
        } else {
            self.log_text.clone().unwrap_or_else(|| {
                if self.sys_log.is_empty() {
                    t!("settings.log.empty").to_string()
                } else {
                    self.sys_log.join("\n")
                }
            })
        };
        let actions = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .flex_none()
            .child(open_dir)
            .child(refresh)
            .into_any_element();
        let log_view = Surface::page()
            .flex_1()
            .min_h(px(size::LOG_VIEW_MIN_H))
            .min_w(px(0.))
            .overflow_hidden()
            .child(
                div()
                    .id("slog-pre")
                    .size_full()
                    .p(px(spacing::N12))
                    .overflow_x_hidden()
                    .overflow_y_scrollbar()
                    .child(
                        Text::new(wrap_log_text(&text))
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .line_height(font::LH_CODE)
                            .font_family("Consolas")
                            .whitespace_normal()
                            .w_full()
                            .max_w(relative(1.0))
                            .min_w(px(0.)),
                    ),
            )
            .into_any_element();
        section_card(
            self,
            SectionCard::new(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .child(log_view)
                    .into_any_element(),
            )
            .title(t!("settings.log.title").to_string())
            .subtitle(t!("settings.log.subtitle").to_string())
            .actions(actions)
            .compact()
            .fill(),
        )
    }
}

impl Shell {
    pub(crate) fn load_launcher_log(&mut self, cx: &mut Context<Self>) {
        if self.log_loading {
            return;
        }
        self.log_loading = true;
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let text = read_log_tail(&elytra_domain::util::config_dir().join("launcher.log"));
            let _ = tx.send(text);
        });
        cx.spawn(async move |this, cx| {
            let text = rx.await.ok().flatten();
            this.update(cx, |this, cx| {
                this.log_loading = false;
                this.log_text = Some(match text {
                    Some(text) if !text.trim().is_empty() => text,
                    _ if !this.sys_log.is_empty() => this.sys_log.join("\n"),
                    _ => t!("settings.log.empty").to_string(),
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

/// 为超长路径/堆栈插入软换行点，避免单行撑开日志面板。
fn wrap_log_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 80);
    for (line_index, line) in text.lines().enumerate() {
        if line_index > 0 {
            out.push('\n');
        }
        let mut width = 0;
        for ch in line.chars() {
            if width >= 80 && !ch.is_whitespace() {
                out.push('\u{200b}');
                width = 0;
            }
            out.push(ch);
            width += 1;
        }
    }
    out
}

/// 读取文件尾部并裁到最近 `LOG_TAIL_LINES` 行；路径缺失/不可读返回 None。
fn read_log_tail(path: &Path) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let start = len.saturating_sub(LOG_TAIL_BYTES);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::with_capacity((len - start) as usize);
    file.read_to_end(&mut bytes).ok()?;
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    if start > 0
        && let Some(index) = text.find('\n')
    {
        text = text[index + 1..].to_string();
    }
    let lines: Vec<&str> = text.lines().collect();
    let tail = lines.len().saturating_sub(LOG_TAIL_LINES);
    Some(lines[tail..].join("\n"))
}

#[cfg(test)]
mod tests {
    use super::read_log_tail;

    #[test]
    fn log_tail_keeps_last_lines() {
        let dir = std::env::temp_dir().join(format!("elytra-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("launcher.log");
        let body: String = (0..250).map(|i| format!("line-{i}\n")).collect();
        std::fs::write(&path, body).unwrap();
        let tail = read_log_tail(&path).unwrap();
        assert!(tail.starts_with("line-50\n"));
        assert!(tail.ends_with("line-249"));
        assert_eq!(tail.lines().count(), 200);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn log_tail_reads_small_file_whole() {
        let dir = std::env::temp_dir().join(format!("elytra-log-small-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("launcher.log");
        std::fs::write(&path, "a\nb\nc").unwrap();
        assert_eq!(read_log_tail(&path).as_deref(), Some("a\nb\nc"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
