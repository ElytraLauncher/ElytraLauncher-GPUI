//! 整合包安装：领域任务负责快照、重试与进度，GPUI 只做任务卡桥接。

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use elytra_domain::game::modpack::{
    ModpackRequest, ModpackTarget, PackInspection, PackSource, cache_key, inspect_pack,
    resolve_version_meta,
};
use elytra_domain::task::modpack::{initial_step_specs, run_install};
use elytra_domain::task::store::JobSpec;
use elytra_domain::task::{ModpackInstallSpec, TaskText, spawn_task_with_sink};
use elytra_domain::util::sanitize_fs_name;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::install::task_bridge::{DomainTaskUi, sink};
use crate::app::model::versions::scan_versions;
use crate::app::settings::download;
use crate::app::{Shell, TaskTarget};
use crate::ui::components::dialog;
use crate::ui::ds::button::{ButtonTone, button as ui_button};
use crate::ui::format::format_error_text;
use crate::ui::theme::*;

/// 本地整合包与既有实例匹配的原因。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModpackMatchKind {
    Source,
    Name,
    Identity,
}

/// 等待用户选择“更新现有实例”还是“新建实例”。
pub(crate) struct ModpackChoice {
    pub request: ModpackRequest,
    pub title: String,
    pub inspection: PackInspection,
    pub existing: String,
    pub matched: ModpackMatchKind,
}

impl Shell {
    /// 导入本地整合包到指定游戏目录：异步文件对话框，避免阻塞 GPUI 主线程；取消不改变当前目录。
    pub(crate) fn import_modpack(
        &mut self,
        game_dir: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prompt = t!("settings.version.select.importModpack").to_string();
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            this.update(cx, |this, cx| {
                this.start_local_modpack_import(game_dir, path, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn start_local_modpack_import(
        &mut self,
        game_dir: PathBuf,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) {
        let supported = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("mrpack") || extension.eq_ignore_ascii_case("zip")
            });
        if !supported {
            self.show_toast(
                t!("settings.version.select.modpackUnsupported").to_string(),
                cx,
            );
            return;
        }
        if self.game_dir != game_dir {
            self.set_game_dir(game_dir.clone());
        }
        let name = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .filter(|stem| !stem.trim().is_empty())
            .unwrap_or_else(|| t!("download.tabs.modpack").to_string());
        let title = t!("download.detail.modpackTaskName", name = name.clone()).to_string();
        let request = ModpackRequest {
            name,
            source: PackSource::Local {
                path: path.display().to_string(),
            },
            icon_url: None,
            target: ModpackTarget::Auto,
        };
        // 先只读解析包内 JSON/JAR，判断 MC/loader/包名并与本地实例匹配，再决定是否弹选择框。
        let inspect_path = path.clone();
        let inspect_request = request.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(inspect_pack(&inspect_path, &inspect_request));
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await;
            this.update(cx, |this, cx| match result {
                Ok(Ok(inspection)) => {
                    this.choose_or_install_modpack(game_dir, request, title, inspection, cx);
                }
                Ok(Err(error)) => {
                    this.show_toast(format_error_text(&error.to_string()), cx);
                }
                Err(_) => {
                    this.show_toast(t!("errors.unknown").to_string(), cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// 有匹配实例时交给用户选择更新/新建；否则直接按自动模式提交。
    fn choose_or_install_modpack(
        &mut self,
        game_dir: PathBuf,
        request: ModpackRequest,
        title: String,
        inspection: PackInspection,
        cx: &mut Context<Self>,
    ) {
        if self.game_dir != game_dir {
            self.set_game_dir(game_dir.clone());
        }
        let versions_dir = game_dir.join("versions");
        let by_source = find_pack_version(&game_dir, &cache_key(&request));
        let by_name = versions_dir
            .join(&inspection.display_name)
            .is_dir()
            .then(|| inspection.display_name.clone());
        let by_identity = find_identity_version(&game_dir, &inspection.identity);
        let matched = if let Some(existing) = by_source {
            Some((existing, ModpackMatchKind::Source))
        } else if let Some(existing) = by_name {
            Some((existing, ModpackMatchKind::Name))
        } else {
            by_identity.map(|existing| (existing, ModpackMatchKind::Identity))
        };
        let Some((existing, matched)) = matched else {
            self.launch_modpack_install(request, title, Some(inspection.display_name.clone()), cx);
            return;
        };
        self.modpack_choice = Some(ModpackChoice {
            request,
            title,
            inspection,
            existing,
            matched,
        });
        cx.notify();
    }

    pub(crate) fn start_modpack_install(
        &mut self,
        request: ModpackRequest,
        title: String,
        scope_prefix: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let specs = initial_step_specs(&request);
        let ui = DomainTaskUi::new(specs.len() as u64, title.clone());
        let request_name = request.name.clone();
        let pack_key = cache_key(&request);
        let target_prefix = scope_prefix
            .filter(|prefix| !prefix.trim().is_empty())
            .unwrap_or_else(|| sanitize_fs_name(&request_name, "modpack"));
        let target = TaskTarget::version_prefix(self.game_dir.clone(), target_prefix.clone());
        let existing_ids = version_ids(&self.game_dir);
        let spec = JobSpec::ModpackInstall(ModpackInstallSpec {
            request: request.clone(),
        });
        let text = TaskText::new(
            "task.backend.name.modpack",
            &[("name", request_name.clone())],
        );
        download::sync(&self.game_dir);
        let result = spawn_task_with_sink(
            sink(&ui),
            title.clone(),
            text,
            specs,
            spec,
            move |sink, cancel, progress| {
                elytra_domain::util::spawn(async move {
                    run_install(sink, &cancel, &progress, &request).await;
                });
            },
        );
        match result {
            Ok(id) => {
                self.register_domain_task(id, title, &ui, Some(target), cx);
                let monitor = ui.clone();
                cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(200))
                            .await;
                        let error = monitor.error.lock().ok().and_then(|error| error.clone());
                        let finished = monitor.done.load(Ordering::Relaxed)
                            || monitor.cancel.load(Ordering::Relaxed)
                            || error.is_some();
                        let keep_going = this
                            .update(cx, |this, cx| {
                                if finished
                                    && !monitor.cancel.load(Ordering::Relaxed)
                                    && monitor
                                        .error
                                        .lock()
                                        .ok()
                                        .is_some_and(|error| error.is_none())
                                {
                                    this.versions = scan_versions(&this.game_dir);
                                    // 更新复用同源目录；新建则取提交后新增的标记目录。
                                    let selected = find_new_pack_version(
                                        &this.game_dir,
                                        &pack_key,
                                        &existing_ids,
                                    )
                                    .or_else(|| find_pack_version(&this.game_dir, &pack_key))
                                    .or_else(|| {
                                        this.versions
                                            .iter()
                                            .find(|version| {
                                                version.id == target_prefix
                                                    || version
                                                        .id
                                                        .starts_with(&format!("{target_prefix}-"))
                                                    || version
                                                        .id
                                                        .starts_with(&format!("{target_prefix}_"))
                                            })
                                            .map(|version| version.id.clone())
                                    });
                                    this.selected = selected.and_then(|id| {
                                        this.versions.iter().position(|version| version.id == id)
                                    });
                                }
                                cx.notify();
                                !finished
                            })
                            .unwrap_or(false);
                        if !keep_going {
                            break;
                        }
                    }
                })
                .detach();
            }
            Err(error) => {
                self.show_toast(format_error_text(&error.to_string()), cx);
            }
        }
    }

    /// 提交安装并给出统一的任务提示（选择框与直接导入共用）。
    fn launch_modpack_install(
        &mut self,
        request: ModpackRequest,
        title: String,
        scope_prefix: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.start_modpack_install(request, title, scope_prefix, cx);
        let message = t!("download.detail.modpackSubmitted").to_string();
        self.push_sys_log(message.clone());
        self.show_toast(message, cx);
        self.last_action = t!("settings.version.select.importModpack").to_string();
        cx.notify();
    }

    /// 选择框结果：update=true 复用现有实例，false 强制新建 `_n`；先播收起动画再提交。
    pub(crate) fn resolve_modpack_choice(&mut self, update: bool, cx: &mut Context<Self>) {
        if self.modpack_choice.is_none() || self.window.dialog_closing.is_some() {
            return;
        }
        self.window.dialog_closing = Some("modpack-choice");
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.window.dialog_closing != Some("modpack-choice") {
                    return;
                }
                this.window.dialog_closing = None;
                let Some(mut choice) = this.modpack_choice.take() else {
                    cx.notify();
                    return;
                };
                let (target, scope) = if update {
                    if choice.matched == ModpackMatchKind::Source {
                        // 同源复用走 Auto，让领域按标记把实例名更新到新包名。
                        (ModpackTarget::Auto, choice.inspection.display_name.clone())
                    } else {
                        (
                            ModpackTarget::Existing {
                                dir_name: choice.existing.clone(),
                            },
                            choice.existing.clone(),
                        )
                    }
                } else {
                    (ModpackTarget::New, choice.inspection.display_name.clone())
                };
                choice.request.target = target;
                this.launch_modpack_install(choice.request, choice.title, Some(scope), cx);
            })
            .ok();
        })
        .detach();
    }

    /// 取消选择：同样先播放收起动画。
    pub(crate) fn cancel_modpack_choice(&mut self, cx: &mut Context<Self>) {
        if self.modpack_choice.is_none() || self.window.dialog_closing.is_some() {
            return;
        }
        self.window.dialog_closing = Some("modpack-choice");
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.window.dialog_closing == Some("modpack-choice") {
                    this.window.dialog_closing = None;
                    this.modpack_choice = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 已存在匹配实例时让用户选择更新或新建。
    pub(crate) fn modpack_choice_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(choice) = self.modpack_choice.as_ref() else {
            return div().into_any_element();
        };
        let palette = &self.theme.palette;
        let loader = choice
            .inspection
            .loader
            .as_ref()
            .map(|loader| format!("{} {}", loader.kind.display_name(), loader.version))
            .or_else(|| choice.inspection.optifine.clone())
            .unwrap_or_else(|| "Vanilla".to_string());
        let reason = match choice.matched {
            ModpackMatchKind::Source => t!("download.modpackChoice.reasonSource").to_string(),
            ModpackMatchKind::Name => t!("download.modpackChoice.reasonName").to_string(),
            ModpackMatchKind::Identity => t!("download.modpackChoice.reasonIdentity").to_string(),
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(
                div()
                    .text_size(px(font::SM))
                    .line_height(relative(1.5))
                    .text_color(rgba(palette.text_primary))
                    .child(
                        t!(
                            "download.modpackChoice.summary",
                            pack = choice.inspection.display_name.clone(),
                            mc = choice.inspection.mc_version.clone(),
                            loader = loader,
                            existing = choice.existing.clone()
                        )
                        .to_string(),
                    ),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .line_height(relative(1.5))
                    .text_color(rgba(palette.text_tertiary))
                    .child(reason),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .line_height(relative(1.5))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("download.modpackChoice.hint").to_string()),
            )
            .into_any_element();
        let footer = vec![
            dialog::cancel_button(
                t!("download.modpackChoice.cancel").to_string(),
                palette,
                cx.listener(|this, _, _, cx| {
                    this.cancel_modpack_choice(cx);
                }),
            ),
            ui_button("modpack-choice-new", ButtonTone::Secondary, false, cx)
                .child(t!("download.modpackChoice.new").to_string())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.resolve_modpack_choice(false, cx);
                }))
                .into_any_element(),
            dialog::confirm_button(
                t!("download.modpackChoice.update").to_string(),
                palette,
                cx.listener(|this, _, _, cx| {
                    this.resolve_modpack_choice(true, cx);
                }),
            ),
        ];
        dialog::overlay(
            "modpack-choice",
            self.window.dialog_closing == Some("modpack-choice"),
            dialog::DialogSpec {
                title: t!("download.modpackChoice.title").to_string().into(),
                body,
                footer,
            },
            window,
            palette,
            cx.listener(|this, _, _, cx| {
                this.cancel_modpack_choice(cx);
            }),
        )
    }
}

/// 按包身份标记定位实例目录；多份同源实例（用户选过“新建实例”）取最新目录。
fn find_pack_version(game_dir: &Path, cache_key: &str) -> Option<String> {
    let entries = std::fs::read_dir(game_dir.join("versions")).ok()?;
    let mut best: Option<(std::time::SystemTime, String)> = None;
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(dir.join("elytra-pack.json")) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        if value["cache_key"].as_str() != Some(cache_key) {
            continue;
        }
        let mtime = std::fs::metadata(&dir)
            .and_then(|meta| meta.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        if best
            .as_ref()
            .is_none_or(|(best_mtime, _)| mtime > *best_mtime)
        {
            best = Some((mtime, entry.file_name().to_string_lossy().into_owned()));
        }
    }
    best.map(|(_, id)| id)
}

/// 提交后新增的同源实例（“新建实例”模式可能让旧目录继续保留相同 cache_key）。
fn find_new_pack_version(
    game_dir: &Path,
    cache_key: &str,
    existing_ids: &[String],
) -> Option<String> {
    let entries = std::fs::read_dir(game_dir.join("versions")).ok()?;
    for entry in entries.flatten() {
        let id = entry.file_name().to_string_lossy().into_owned();
        if existing_ids.iter().any(|existing| existing == &id) {
            continue;
        }
        let path = entry.path();
        let Ok(text) = std::fs::read_to_string(path.join("elytra-pack.json")) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        if value["cache_key"].as_str() == Some(cache_key) {
            return Some(id);
        }
    }
    None
}

/// 本地实例的 MC + loader 身份；用于“相同游戏版本/loader”匹配。
fn find_identity_version(game_dir: &Path, identity: &str) -> Option<String> {
    if identity.is_empty() {
        return None;
    }
    let entries = std::fs::read_dir(game_dir.join("versions")).ok()?;
    for entry in entries.flatten() {
        if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            continue;
        }
        let id = entry.file_name().to_string_lossy().into_owned();
        let (mc, loader, version) = resolve_version_meta(&entry.path(), &id);
        let local = if loader == "vanilla" {
            mc
        } else if let Some(version) = version {
            format!("{mc}-{loader}-{version}")
        } else {
            format!("{mc}-{loader}")
        };
        if local == identity {
            return Some(id);
        }
    }
    None
}

/// 当前 `versions/` 目录名快照，用于区分“更新已有实例”和“新建实例”。
fn version_ids(game_dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(game_dir.join("versions")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}
