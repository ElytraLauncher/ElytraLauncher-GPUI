//! 游戏目录实时监听：激活目录 `versions/` 与聚焦实例的一级资源目录。
//! 事件在后台线程汇总，UI 侧按当前页面/实例过滤后刷新对应列表。

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};

use elytra_domain::game::version::watch;
use elytra_domain::task::EventSink;

use crate::app::model::versions::scan_versions;
use crate::app::*;
use crate::ui::pages::instance::DetailTab;

enum WatchEvent {
    Versions,
    VersionDirs { version: String, kinds: Vec<String> },
}

struct WatchSink(Sender<WatchEvent>);

impl EventSink for WatchSink {
    fn send(&self, event: &'static str, payload: serde_json::Value) {
        let message = match event {
            elytra_domain::events::VERSIONS_CHANGED => WatchEvent::Versions,
            elytra_domain::events::VERSION_DIR_CHANGED => {
                let version = payload["version"].as_str().unwrap_or_default().to_string();
                let kinds = payload["kinds"]
                    .as_array()
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|kind| kind.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default();
                WatchEvent::VersionDirs { version, kinds }
            }
            _ => return,
        };
        let _ = self.0.send(message);
    }
}

impl Shell {
    pub(crate) fn install_game_dir_watch(&mut self, cx: &mut Context<Self>) {
        let (tx, rx) = std::sync::mpsc::channel();
        watch::init_with_sink(Arc::new(WatchSink(tx)));
        watch::retarget();
        self.spawn_watch_consumer(rx, cx);
    }

    fn spawn_watch_consumer(&mut self, rx: Receiver<WatchEvent>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(200))
                    .await;
                let mut events = Vec::new();
                while let Ok(event) = rx.try_recv() {
                    events.push(event);
                }
                if events.is_empty() {
                    continue;
                }
                this.update(cx, |this, cx| {
                    for event in events {
                        this.apply_watch_event(event, cx);
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn apply_watch_event(&mut self, event: WatchEvent, cx: &mut Context<Self>) {
        match event {
            WatchEvent::Versions => {
                let previous = self
                    .selected
                    .and_then(|index| self.versions.get(index))
                    .map(|version| version.id.clone());
                self.versions = scan_versions(&self.game_dir);
                self.selected = previous
                    .and_then(|id| self.versions.iter().position(|version| version.id == id))
                    .or((!self.versions.is_empty()).then_some(0));
                self.ensure_launch_tab_for_selection();
                if self.active == Nav::Launch {
                    self.refresh_launch_items_with_details(cx);
                } else {
                    self.refresh_launch_items();
                }
                if self.active == Nav::InstanceManage && self.instance.detail {
                    self.refresh_detail_items();
                }
            }
            WatchEvent::VersionDirs { version, kinds } => {
                if self.current_version_id().as_deref() != Some(version.as_str()) {
                    return;
                }
                let current_kind = if self.active == Nav::InstanceManage && self.instance.detail {
                    Some(self.instance.detail_tab.dir_name())
                } else if self.active == Nav::Launch {
                    Some(self.launch_tab.dir_name())
                } else {
                    None
                };
                let changed = current_kind.is_some_and(|kind| {
                    !kind.is_empty() && kinds.iter().any(|changed| changed == kind)
                });
                if !changed {
                    return;
                }
                if self.active == Nav::InstanceManage && self.instance.detail {
                    self.refresh_detail_items();
                    if self.instance.detail_tab == DetailTab::Mods {
                        self.instance.updates.clear();
                        self.instance.updates_checked = false;
                        self.load_instance_file_details(&version, "mods", true, cx);
                    } else if matches!(
                        self.instance.detail_tab,
                        DetailTab::Resourcepacks | DetailTab::Shaderpacks | DetailTab::Datapacks
                    ) {
                        let kind = self.instance.detail_tab.dir_name();
                        self.load_instance_file_details(&version, kind, true, cx);
                    }
                } else if self.active == Nav::Launch {
                    self.refresh_launch_items_with_details(cx);
                }
            }
        }
    }
}
