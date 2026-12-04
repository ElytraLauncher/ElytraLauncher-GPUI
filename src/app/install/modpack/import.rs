use std::path::PathBuf;

use elytra_domain::game::modpack::{
    ModpackRequest, ModpackTarget, PackInspection, PackSource, cache_key, inspect_pack,
};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::install::modpack::files::{find_identity_version, find_pack_version};
use crate::app::install::modpack::{ModpackChoice, ModpackMatchKind};
use crate::ui::format::format_error_text;

impl Shell {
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
}
