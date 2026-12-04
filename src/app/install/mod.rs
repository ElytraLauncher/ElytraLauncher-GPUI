use super::*;

mod cleanup;
pub(crate) mod community;
mod loader;
mod loader_policy;
pub(crate) mod modpack;
pub(crate) mod state;
pub(crate) mod task_bridge;
pub(crate) mod task_target;
mod tasks;
pub(crate) mod version;
use crate::app::install::task_bridge::{DomainTaskUi, sink};
use crate::app::install::version::fetch_manifest;
use crate::app::settings::download;
use crate::ui::format::format_error_text;
use elytra_domain::game::loader::LoaderKind;
use elytra_domain::game::loader::version_query::{
    fabric_versions, forge_versions, neoforge_versions, optifine_versions, quilt_versions,
};
use elytra_domain::game::version::model::VersionMeta;
use elytra_domain::task::{DownloadTask, LoaderChoice, spawn_download};

/// 原版、加载器、JDK 安装与版本详情状态。
pub(crate) struct InstallState {
    pub(crate) tasks: Vec<InstallTaskState>,
    pub(crate) loader_open: bool,
    pub(crate) loader_kind: usize,
    pub(crate) loader_mc_input: Entity<InputState>,
    pub(crate) loader_versions: Vec<String>,
    pub(crate) loader_version_index: Option<usize>,
    pub(crate) loader_busy: bool,
    pub(crate) loader_error: Option<String>,
    pub(crate) vanilla_versions: Vec<VersionMeta>,
    pub(crate) vanilla_latest_release: Option<String>,
    pub(crate) vanilla_latest_snapshot: Option<String>,
    pub(crate) vanilla_loading: bool,
    pub(crate) vanilla_error: Option<String>,
    pub(crate) vd_selected: Option<String>,
    pub(crate) vd_dir_input: Entity<InputState>,
    pub(crate) vd_loaders: [Option<Vec<String>>; 5],
    pub(crate) vd_loader_selected: [Option<usize>; 5],
    pub(crate) vd_loader_expanded: [bool; 5],
    pub(crate) vd_loader_closing: Option<usize>,
    pub(crate) vd_loader_loading: [bool; 5],
    pub(crate) vd_loader_failed: [bool; 5],
    pub(crate) vd_install_busy: bool,
}

impl InstallState {
    pub(crate) fn loader_visible(&self, index: usize, main_loader: Option<usize>) -> bool {
        self.vd_selected
            .as_deref()
            .is_some_and(|mc| loader_policy::loader_visible(index, mc, main_loader))
    }

    pub(crate) fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        let loader_mc_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("settings.loader.mcPlaceholder").to_string())
        });
        let vd_dir_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("download.vanilla.dirPlaceholder").to_string())
        });
        Self {
            tasks: Vec::new(),
            loader_open: false,
            loader_kind: 0,
            loader_mc_input,
            loader_versions: Vec::new(),
            loader_version_index: None,
            loader_busy: false,
            loader_error: None,
            vanilla_versions: Vec::new(),
            vanilla_latest_release: None,
            vanilla_latest_snapshot: None,
            vanilla_loading: false,
            vanilla_error: None,
            vd_selected: None,
            vd_dir_input,
            vd_loaders: std::array::from_fn(|_| None),
            vd_loader_selected: std::array::from_fn(|_| None),
            vd_loader_expanded: std::array::from_fn(|_| false),
            vd_loader_closing: None,
            vd_loader_loading: std::array::from_fn(|_| false),
            vd_loader_failed: std::array::from_fn(|_| false),
            vd_install_busy: false,
        }
    }
}

impl Shell {
    /// 安装所选原版版本（含已选 ModLoader）。
    pub(crate) fn install_vanilla(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.install.vd_install_busy {
            return;
        }
        let Some(mc) = self.install.vd_selected.clone() else {
            return;
        };
        let dir_name = self
            .install
            .vd_dir_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let dir_name = if dir_name.is_empty() {
            mc.clone()
        } else {
            dir_name
        };
        let loader = self
            .install
            .vd_loader_selected
            .iter()
            .enumerate()
            .take(4)
            .find_map(|(index, selected)| selected.map(|version| (index, version)));
        let loader_spec = loader.and_then(|(index, version_index)| {
            let kind = ["fabric", "quilt", "forge", "neoforge"][index];
            let version = self.install.vd_loaders[index]
                .as_ref()
                .and_then(|list| list.get(version_index))
                .cloned()?;
            Some((kind.to_string(), version))
        });
        let optifine = self.install.vd_loader_selected[4].and_then(|version_index| {
            self.install.vd_loaders[4]
                .as_ref()
                .and_then(|list| list.get(version_index))
                .cloned()
        });
        if self.start_domain_vanilla_install(mc, dir_name, loader_spec, optifine, cx) {
            self.show_toast(t!("download.vanilla.queued").to_string(), cx);
            self.reset_vanilla_detail(window, cx);
        }
    }

    /// 选中加载器/清空后同步 Tauri 风格目录名，并避开已有完整版本目录。
    pub(crate) fn update_vd_dir_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mc) = self.install.vd_selected.clone() else {
            return;
        };
        let base = self
            .install
            .vd_loader_selected
            .iter()
            .enumerate()
            .take(4)
            .find_map(|(index, selected)| {
                let version_index = (*selected)?;
                let kind = ["fabric", "quilt", "forge", "neoforge"][index];
                let version = self.install.vd_loaders[index]
                    .as_ref()
                    .and_then(|list| list.get(version_index))
                    .cloned()?;
                Some(format!("{mc}-{kind}-{version}"))
            })
            .or_else(|| {
                let version_index = self.install.vd_loader_selected[4]?;
                let version = self.install.vd_loaders[4]
                    .as_ref()
                    .and_then(|list| list.get(version_index))
                    .cloned()?;
                Some(format!("{mc}-optifine-{version}"))
            })
            .unwrap_or(mc);
        let resolved =
            elytra_domain::game::version::dir::resolve_version_dir(&self.game_dir, &base).0;
        self.install
            .vd_dir_input
            .update(cx, |state, cx| state.set_value(resolved, window, cx));
        cx.notify();
    }

    fn reset_vanilla_detail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.install.vd_selected = None;
        self.install.vd_loaders = std::array::from_fn(|_| None);
        self.install.vd_loader_selected = std::array::from_fn(|_| None);
        self.install.vd_loader_expanded = std::array::from_fn(|_| false);
        self.install.vd_loader_closing = None;
        self.install.vd_loader_loading = std::array::from_fn(|_| false);
        self.install.vd_loader_failed = std::array::from_fn(|_| false);
        self.install
            .vd_dir_input
            .update(cx, |state, cx| state.set_value("", window, cx));
        cx.notify();
    }

    /// 用领域层完整下载任务安装原版/加载器组合（步骤、重试、暂停、快照均由 domain runner 负责）。
    fn start_domain_vanilla_install(
        &mut self,
        mc: String,
        dir_name: String,
        loader_spec: Option<(String, String)>,
        optifine: Option<String>,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.install.vd_install_busy {
            return false;
        }
        let Some(version_url) = self
            .install
            .vanilla_versions
            .iter()
            .find(|version| version.id == mc)
            .map(|version| version.url.clone())
        else {
            let message = t!("errors.versionInstall.notFound", version = mc).to_string();
            self.show_toast(message, cx);
            cx.notify();
            return false;
        };
        let loader_label = match (&loader_spec, &optifine) {
            (Some((kind, version)), Some(optifine)) => {
                let label = match kind.as_str() {
                    "quilt" => "Quilt",
                    "forge" => "Forge",
                    "neoforge" => "NeoForge",
                    _ => "Fabric",
                };
                Some(format!("{label} {version} + OptiFine {optifine}"))
            }
            (Some((kind, version)), None) => {
                let label = match kind.as_str() {
                    "quilt" => "Quilt",
                    "forge" => "Forge",
                    "neoforge" => "NeoForge",
                    _ => "Fabric",
                };
                Some(format!("{label} {version}"))
            }
            (None, Some(optifine)) => Some(format!("OptiFine {optifine}")),
            (None, None) => None,
        };
        let title = match &loader_label {
            Some(loader) => t!(
                "download.vanilla.taskNameWithLoader",
                mc = mc.clone(),
                loader = loader.clone()
            )
            .to_string(),
            None => format!("Minecraft {mc}"),
        };
        let loader = loader_spec.map(|(kind, version)| {
            let kind = match kind.as_str() {
                "quilt" => LoaderKind::Quilt,
                "forge" => LoaderKind::Forge,
                "neoforge" => LoaderKind::NeoForge,
                _ => LoaderKind::Fabric,
            };
            LoaderChoice { kind, version }
        });
        let task = DownloadTask {
            version_id: mc.clone(),
            version_url,
            mc_version: mc,
            loader,
            optifine_patch: optifine,
            version_dir_name: Some(dir_name),
            fabric_api: None,
            display_name: Some(title.clone()),
        };
        self.start_download_task(task, title, cx)
    }

    /// 提交领域完整下载任务（原版 + ModLoader + 附加组件），并挂到任务中心。
    pub(crate) fn start_download_task(
        &mut self,
        task: DownloadTask,
        title: String,
        cx: &mut Context<Self>,
    ) -> bool {
        download::sync(&self.game_dir);
        self.install.vd_install_busy = true;
        let target = task
            .version_dir_name
            .clone()
            .unwrap_or_else(|| task.version_id.clone());
        let ui = DomainTaskUi::new(0, title.clone());
        let started = match spawn_download(sink(&ui), task) {
            Ok(id) => {
                self.register_domain_task(
                    id,
                    title,
                    &ui,
                    Some(TaskTarget::version(self.game_dir.clone(), target.clone())),
                    cx,
                );
                self.monitor_download_task(ui, target, cx);
                self.install.vd_install_busy = false;
                true
            }
            Err(error) => {
                self.install.vd_install_busy = false;
                let message = format_error_text(&error.to_string());
                self.show_toast(message, cx);
                false
            }
        };
        cx.notify();
        started
    }

    /// 资源中心：加载原版版本列表。
    pub(crate) fn load_vanilla_list(&mut self, cx: &mut Context<Self>) {
        if self.install.vanilla_loading {
            return;
        }
        self.install.vanilla_loading = true;
        self.install.vanilla_error = None;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(fetch_manifest());
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.versionInstall.manifest").to_string()));
            this.update(cx, |this, cx| {
                this.install.vanilla_loading = false;
                match result {
                    Ok(manifest) => {
                        this.install.vanilla_latest_release = Some(manifest.latest.release.clone());
                        this.install.vanilla_latest_snapshot =
                            Some(manifest.latest.snapshot.clone());
                        this.install.vanilla_versions = manifest.versions;
                    }
                    Err(error) => this.install.vanilla_error = Some(error),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 打开原版版本详情（目录名默认 = 版本 id）。
    pub(crate) fn open_vanilla_detail(
        &mut self,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.install
            .vd_dir_input
            .update(cx, |state, cx| state.set_value(id.clone(), window, cx));
        self.install.vd_selected = Some(id);
        self.install.vd_loaders = std::array::from_fn(|_| None);
        self.install.vd_loader_selected = std::array::from_fn(|_| None);
        self.install.vd_loader_expanded = std::array::from_fn(|_| false);
        self.install.vd_loader_closing = None;
        self.install.vd_loader_loading = std::array::from_fn(|_| false);
        self.install.vd_loader_failed = std::array::from_fn(|_| false);
        self.update_vd_dir_name(window, cx);
        for index in 0..5 {
            self.fetch_vd_loader(index, cx);
        }
        cx.notify();
    }

    /// 拉取某个 loader 可用版本（按当前选中原版版本）。
    pub(crate) fn fetch_vd_loader(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(mc) = self.install.vd_selected.clone() else {
            return;
        };
        if !loader_policy::loader_supported(index, &mc) {
            return;
        }
        if self.install.vd_loader_loading[index] {
            return;
        }
        self.install.vd_loader_loading[index] = true;
        self.install.vd_loader_failed[index] = false;
        cx.notify();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| error.to_string())
                .and_then(|runtime| {
                    let mut last_error = String::new();
                    for attempt in 0..2 {
                        let result = runtime
                            .block_on(async {
                                match index {
                                    0 => fabric_versions(&mc).await,
                                    1 => quilt_versions(&mc).await,
                                    2 => forge_versions(&mc).await,
                                    3 => neoforge_versions(&mc).await,
                                    _ => optifine_versions(&mc).await,
                                }
                            })
                            .map_err(|error| error.to_string());
                        match result {
                            Ok(list) => return Ok(list),
                            Err(error) => {
                                last_error = error;
                                if attempt == 0 {
                                    std::thread::sleep(std::time::Duration::from_millis(300));
                                }
                            }
                        }
                    }
                    Err(last_error)
                });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.loader.meta").to_string()));
            this.update(cx, |this, cx| {
                this.install.vd_loader_loading[index] = false;
                match result {
                    Ok(list) => {
                        this.install.vd_loaders[index] = Some(list);
                        this.install.vd_loader_failed[index] = false;
                    }
                    Err(_) => {
                        // 保留卡片和继续操作入口，失败只提示 toast；重试必须点刷新按钮。
                        this.install.vd_loaders[index] = None;
                        this.install.vd_loader_failed[index] = true;
                        this.show_toast(t!("errors.loader.meta").to_string(), cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
