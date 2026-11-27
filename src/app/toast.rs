//! 应用顶层提示（右上角堆叠）：同屏最多 5 条、超出排队，hover 暂停自动关闭，可手动关闭。
//! 定时器由 GPUI 后台执行器驱动；每次 arm 递增 token，旧计时器到点时自然失效。

use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use super::*;

const DEFAULT_MS: u64 = 4000;
const MAX_VISIBLE: usize = 5;
const MIN_RESUME_MS: u64 = 600;
/// 收起动画时长；与 UI 侧的动画保持一致。
pub(crate) const LEAVE_MS: u64 = 280;
const NOTIFY_INTERVAL: Duration = Duration::from_secs(2);

static LAST_NOTIFY: LazyLock<Mutex<Option<Instant>>> = LazyLock::new(|| Mutex::new(None));

pub(crate) struct ToastItem {
    pub(crate) id: u64,
    pub(crate) message: String,
    pub(crate) remaining: Duration,
    pub(crate) deadline: Option<Instant>,
    pub(crate) token: u64,
    pub(crate) closing: bool,
}

#[derive(Default)]
pub(crate) struct ToastState {
    pub(crate) visible: Vec<ToastItem>,
    pending: VecDeque<ToastItem>,
    next_id: u64,
    next_token: u64,
}

impl Shell {
    /// 弹出一条提示；同屏已满则排队。`message` 由调用方负责本地化。
    pub(crate) fn show_toast(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.show_toast_ms(message, DEFAULT_MS, cx);
    }

    /// 窗口失焦时才发系统通知；2 秒节流，避免批量任务连续弹窗。
    pub(crate) fn notify_if_unfocused(
        &self,
        title: impl Into<String>,
        body: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        let body = body.into();
        if body.trim().is_empty() {
            return;
        }
        let focused = cx
            .active_window()
            .and_then(|window| {
                window
                    .update(cx, |_, window, _| window.is_window_active())
                    .ok()
            })
            .unwrap_or(false);
        if focused {
            return;
        }
        let last = &*LAST_NOTIFY;
        if let Ok(mut last) = last.lock() {
            if last.is_some_and(|at| at.elapsed() < NOTIFY_INTERVAL) {
                return;
            }
            *last = Some(Instant::now());
        }
        cx.show_system_notification(SystemNotification {
            tag: "elytra-task".into(),
            title: title.into().into(),
            body: body.into(),
            actions: Vec::new(),
        });
    }

    pub(crate) fn show_toast_ms(
        &mut self,
        message: impl Into<String>,
        duration_ms: u64,
        cx: &mut Context<Self>,
    ) {
        self.toast.next_id += 1;
        let id = self.toast.next_id;
        let duration = Duration::from_millis(duration_ms.max(MIN_RESUME_MS));
        let item = ToastItem {
            id,
            message: message.into(),
            remaining: duration,
            deadline: None,
            token: 0,
            closing: false,
        };
        if self.toast.visible.len() < MAX_VISIBLE {
            self.toast.visible.push(item);
            self.arm_toast(id, duration, cx);
        } else {
            self.toast.pending.push_back(item);
        }
        cx.notify();
    }

    pub(crate) fn dismiss_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        self.begin_toast_close(id, cx);
    }

    pub(crate) fn pause_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(item) = self
            .toast
            .visible
            .iter_mut()
            .find(|item| item.id == id && !item.closing)
        else {
            return;
        };
        if let Some(deadline) = item.deadline.take() {
            item.remaining = deadline.saturating_duration_since(Instant::now());
            self.toast.next_token += 1;
            item.token = self.toast.next_token;
            cx.notify();
        }
    }

    pub(crate) fn resume_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        let remaining = self
            .toast
            .visible
            .iter()
            .find(|item| item.id == id && !item.closing && item.deadline.is_none())
            .map(|item| item.remaining.max(Duration::from_millis(MIN_RESUME_MS)));
        if let Some(remaining) = remaining {
            self.arm_toast(id, remaining, cx);
        }
    }

    fn arm_toast(&mut self, id: u64, delay: Duration, cx: &mut Context<Self>) {
        let Some(item) = self
            .toast
            .visible
            .iter_mut()
            .find(|item| item.id == id && !item.closing)
        else {
            return;
        };
        self.toast.next_token += 1;
        let token = self.toast.next_token;
        item.token = token;
        item.remaining = delay;
        item.deadline = Some(Instant::now() + delay);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            this.update(cx, |this, cx| {
                let current = this
                    .toast
                    .visible
                    .iter()
                    .any(|item| item.id == id && item.token == token && !item.closing);
                if current {
                    this.begin_toast_close(id, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn begin_toast_close(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(item) = self.toast.visible.iter_mut().find(|item| item.id == id) else {
            return;
        };
        if item.closing {
            return;
        }
        item.closing = true;
        item.deadline = None;
        self.toast.next_token += 1;
        item.token = self.toast.next_token;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(LEAVE_MS))
                .await;
            this.update(cx, |this, cx| {
                this.toast.visible.retain(|item| item.id != id);
                this.pump_toasts(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn pump_toasts(&mut self, cx: &mut Context<Self>) {
        while self.toast.visible.len() < MAX_VISIBLE {
            let Some(item) = self.toast.pending.pop_front() else {
                break;
            };
            let id = item.id;
            let delay = item.remaining;
            self.toast.visible.push(item);
            self.arm_toast(id, delay, cx);
        }
    }
}
