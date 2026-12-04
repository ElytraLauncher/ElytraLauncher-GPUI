//! 联机：elytra-online 会话、`online-state` 事件快照与 host/join/stop 动作。

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use elytra_domain::events::ONLINE_STATE;
use elytra_domain::task::EventSink;
use elytra_online as online;
use elytra_online::{OnlineSnapshot, Profile};
use gpui_kit::*;
use rust_i18n::t;
use serde::Deserialize;

use crate::app::Shell;
use crate::ui::format::format_error_text;

#[derive(Clone, Default)]
pub(crate) struct OnlineView {
    /// idle / waiting / hosting / joining。
    pub status: String,
    pub room_code: String,
    pub local_port: Option<u16>,
    pub players: Vec<Profile>,
    pub path: Option<String>,
    pub latency_ms: Option<i32>,
    pub allow_relay: bool,
    pub busy: bool,
    pub error_host: Option<String>,
    pub error_guest: Option<String>,
}

impl OnlineView {
    pub(crate) fn is_idle(&self) -> bool {
        self.status.is_empty() || self.status == "idle"
    }

    pub(crate) fn is_joining(&self) -> bool {
        self.status == "joining"
    }

    pub(crate) fn is_hosting(&self) -> bool {
        self.status == "waiting" || self.status == "hosting"
    }

    pub(crate) fn status_label(&self) -> String {
        match self.status.as_str() {
            "hosting" => t!("tools.online.statusHosting").to_string(),
            "joining" => t!("tools.online.statusJoining").to_string(),
            "waiting" => t!("tools.online.statusWaiting").to_string(),
            _ => t!("tools.online.statusIdle").to_string(),
        }
    }
}

#[derive(Deserialize)]
struct SnapshotWire {
    status: String,
    room_code: Option<String>,
    local_port: Option<u16>,
    players: Vec<Profile>,
    path: Option<String>,
    latency_ms: Option<i32>,
    allow_relay: bool,
}

impl OnlineView {
    fn apply_wire(&mut self, wire: SnapshotWire) {
        self.status = wire.status;
        self.room_code = wire.room_code.unwrap_or_default();
        self.local_port = wire.local_port;
        self.players = wire.players;
        self.path = wire.path;
        self.latency_ms = wire.latency_ms;
        self.allow_relay = wire.allow_relay;
    }

    fn apply_snapshot(&mut self, snapshot: OnlineSnapshot) {
        self.status = snapshot.status.to_string();
        self.room_code = snapshot.room_code.unwrap_or_default();
        self.local_port = snapshot.local_port;
        self.players = snapshot.players;
        self.path = snapshot.path.map(str::to_string);
        self.latency_ms = snapshot.latency_ms;
        self.allow_relay = snapshot.allow_relay;
    }
}

enum OnlineEvent {
    Snapshot(OnlineView),
    Host(Result<OnlineView, String>),
    Join(Result<u16, String>),
    Stop(Result<(), String>),
}

struct OnlineSink(Sender<OnlineEvent>);

impl EventSink for OnlineSink {
    fn send(&self, event: &'static str, payload: serde_json::Value) {
        if event != ONLINE_STATE {
            return;
        }
        let Ok(wire) = serde_json::from_value::<SnapshotWire>(payload) else {
            return;
        };
        let mut view = OnlineView::default();
        view.apply_wire(wire);
        let _ = self.0.send(OnlineEvent::Snapshot(view));
    }
}

pub(crate) struct OnlineState {
    pub(crate) view: OnlineView,
    sink: Arc<dyn EventSink>,
    events: Sender<OnlineEvent>,
    receiver: Option<Receiver<OnlineEvent>>,
}

impl OnlineState {
    pub(crate) fn new() -> Self {
        let (events, receiver) = mpsc::channel();
        let sink = Arc::new(OnlineSink(events.clone()));
        Self {
            view: OnlineView::default(),
            sink,
            events,
            receiver: Some(receiver),
        }
    }
}

impl Shell {
    pub(crate) fn install_online_consumer(&mut self, cx: &mut Context<Self>) {
        let Some(receiver) = self.online.session.receiver.take() else {
            return;
        };
        let initial = self.online.session.events.clone();
        elytra_domain::util::spawn(async move {
            let snapshot = online::status().await;
            let mut view = OnlineView::default();
            view.apply_snapshot(snapshot);
            let _ = initial.send(OnlineEvent::Snapshot(view));
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                let mut events = Vec::new();
                while let Ok(event) = receiver.try_recv() {
                    events.push(event);
                }
                if events.is_empty() {
                    continue;
                }
                this.update(cx, |this, cx| {
                    let view = &mut this.online.session.view;
                    let mut changed = false;
                    let mut toast: Option<String> = None;
                    for event in events {
                        changed = true;
                        match event {
                            OnlineEvent::Snapshot(snapshot) => {
                                let busy = view.busy;
                                let error_host = view.error_host.take();
                                let error_guest = view.error_guest.take();
                                view.apply_snapshot_view(snapshot);
                                view.busy = busy;
                                view.error_host = error_host;
                                view.error_guest = error_guest;
                                if view.is_joining() {
                                    this.accounts.online_tab = 1;
                                } else if view.is_hosting() {
                                    this.accounts.online_tab = 0;
                                }
                            }
                            OnlineEvent::Host(result) => {
                                view.busy = false;
                                match result {
                                    Ok(snapshot) => {
                                        view.apply_snapshot_view(snapshot);
                                        toast = Some(t!("tools.online.hostStarted").to_string());
                                    }
                                    Err(error) => view.error_host = Some(error),
                                }
                            }
                            OnlineEvent::Join(result) => {
                                view.busy = false;
                                match result {
                                    Ok(port) => {
                                        view.local_port = Some(port);
                                        view.status = "joining".to_string();
                                        this.accounts.online_tab = 1;
                                        toast = Some(t!("tools.online.joined").to_string());
                                    }
                                    Err(error) => view.error_guest = Some(error),
                                }
                            }
                            OnlineEvent::Stop(result) => {
                                view.busy = false;
                                match result {
                                    Ok(()) => {
                                        *view = OnlineView {
                                            allow_relay: this.settings.online.allow_relay,
                                            ..OnlineView::default()
                                        };
                                        toast = Some(t!("tools.online.stopped").to_string());
                                    }
                                    Err(error) => view.error_host = Some(error),
                                }
                            }
                        }
                    }
                    if let Some(message) = toast {
                        this.show_toast(message, cx);
                    }
                    if changed {
                        cx.notify();
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    pub(crate) fn online_start_host(&mut self, cx: &mut Context<Self>) {
        let view = &mut self.online.session.view;
        if view.busy || !view.is_idle() {
            return;
        }
        view.busy = true;
        view.error_host = None;
        let sink = self.online.session.sink.clone();
        let events = self.online.session.events.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result = online::start_host(sink).await;
            let event = match result {
                Ok(snapshot) => {
                    let mut view = OnlineView::default();
                    view.apply_snapshot(snapshot);
                    OnlineEvent::Host(Ok(view))
                }
                Err(error) => OnlineEvent::Host(Err(format_error_text(&error.to_string()))),
            };
            let _ = events.send(event);
        });
    }

    pub(crate) fn online_join(&mut self, cx: &mut Context<Self>) {
        let room = self
            .accounts
            .online_room_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if room.is_empty() {
            return;
        }
        let view = &mut self.online.session.view;
        if view.busy || !view.is_idle() {
            return;
        }
        view.busy = true;
        view.error_guest = None;
        let sink = self.online.session.sink.clone();
        let events = self.online.session.events.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result = online::join(sink, &room).await;
            let event = match result {
                Ok(port) => OnlineEvent::Join(Ok(port)),
                Err(error) => OnlineEvent::Join(Err(format_error_text(&error.to_string()))),
            };
            let _ = events.send(event);
        });
    }

    pub(crate) fn online_stop(&mut self, cx: &mut Context<Self>) {
        let view = &mut self.online.session.view;
        if view.busy || view.is_idle() {
            return;
        }
        view.busy = true;
        view.error_host = None;
        view.error_guest = None;
        let sink = self.online.session.sink.clone();
        let events = self.online.session.events.clone();
        cx.notify();
        elytra_domain::util::spawn(async move {
            let result = online::stop(sink.as_ref()).await;
            let event = match result {
                Ok(()) => OnlineEvent::Stop(Ok(())),
                Err(error) => OnlineEvent::Stop(Err(format_error_text(&error.to_string()))),
            };
            let _ = events.send(event);
        });
    }

    pub(crate) fn online_copy_room(&mut self, cx: &mut Context<Self>) {
        let room = self.online.session.view.room_code.clone();
        if room.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(room));
        self.show_toast(t!("tools.online.roomCodeCopied").to_string(), cx);
    }
}

impl OnlineView {
    fn apply_snapshot_view(&mut self, other: OnlineView) {
        *self = other;
    }
}
