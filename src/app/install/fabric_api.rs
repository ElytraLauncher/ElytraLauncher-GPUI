use super::*;
use elytra_domain::game::loader::version_query::{FabricApiVersion, fabric_api_versions};
use std::collections::HashMap;

const CACHE_LIMIT: usize = 8;

#[derive(Default)]
pub(crate) struct FabricApiState {
    pub(crate) versions: Option<Vec<FabricApiVersion>>,
    pub(crate) selected: Option<usize>,
    pub(crate) expanded: bool,
    pub(crate) loading: bool,
    pub(crate) failed: bool,
    pub(crate) request: u64,
    pub(crate) cache: HashMap<String, Vec<FabricApiVersion>>,
}

impl FabricApiState {
    pub(crate) fn reset_view(&mut self) {
        self.versions = None;
        self.selected = None;
        self.expanded = false;
        self.loading = false;
        self.failed = false;
        self.request = self.request.wrapping_add(1);
    }

    pub(crate) fn selected_version(&self) -> Option<&FabricApiVersion> {
        let versions = self.versions.as_ref()?;
        versions.get(self.selected?)
    }

    fn apply_list(&mut self, list: Vec<FabricApiVersion>) {
        self.loading = false;
        self.failed = false;
        self.selected = (!list.is_empty()).then_some(0);
        self.versions = Some(list);
    }

    fn cache_put(&mut self, mc_version: String, list: Vec<FabricApiVersion>) {
        if self.cache.len() >= CACHE_LIMIT
            && !self.cache.contains_key(&mc_version)
            && let Some(key) = self.cache.keys().next().cloned()
        {
            self.cache.remove(&key);
        }
        self.cache.insert(mc_version, list);
    }
}

impl InstallState {
    pub(crate) fn fabric_api_unready(&self) -> bool {
        if self.main_loader() != Some(0) {
            return false;
        }
        if self.vd_fabric_api.selected.is_some() || self.vd_fabric_api.failed {
            return false;
        }
        self.vd_fabric_api.loading
            || self
                .vd_fabric_api
                .versions
                .as_ref()
                .is_none_or(|versions| versions.is_empty())
    }
}

impl Shell {
    pub(crate) fn fetch_fabric_api(&mut self, cx: &mut Context<Self>) {
        let Some(mc) = self.install.vd_selected.clone() else {
            return;
        };
        if self.install.main_loader() != Some(0) || self.install.vd_fabric_api.loading {
            return;
        }
        if let Some(list) = self.install.vd_fabric_api.cache.get(&mc).cloned() {
            self.install.vd_fabric_api.apply_list(list);
            cx.notify();
            return;
        }

        self.install.vd_fabric_api.request = self.install.vd_fabric_api.request.wrapping_add(1);
        let request = self.install.vd_fabric_api.request;
        self.install.vd_fabric_api.loading = true;
        self.install.vd_fabric_api.failed = false;
        self.install.vd_fabric_api.versions = None;
        self.install.vd_fabric_api.selected = None;
        self.install.vd_fabric_api.expanded = false;
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        let fetch_mc = mc.clone();
        std::thread::spawn(move || {
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| error.to_string())
                .and_then(|runtime| {
                    runtime
                        .block_on(fabric_api_versions(&fetch_mc))
                        .map_err(|error| error.to_string())
                });
            let _ = tx.send(result);
        });

        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.loader.fabricApi").to_string()));
            this.update(cx, |this, cx| {
                if this.install.vd_fabric_api.request != request
                    || this.install.vd_selected.as_deref() != Some(mc.as_str())
                    || this.install.main_loader() != Some(0)
                {
                    return;
                }
                match result {
                    Ok(list) => {
                        this.install.vd_fabric_api.cache_put(mc, list.clone());
                        this.install.vd_fabric_api.apply_list(list);
                    }
                    Err(_) => {
                        this.install.vd_fabric_api.loading = false;
                        this.install.vd_fabric_api.failed = true;
                        this.install.vd_fabric_api.versions = None;
                        this.install.vd_fabric_api.selected = None;
                        this.show_toast(t!("errors.loader.fabricApi").to_string(), cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn select_fabric_api(&mut self, index: usize, cx: &mut Context<Self>) {
        if self
            .install
            .vd_fabric_api
            .versions
            .as_ref()
            .is_some_and(|versions| index < versions.len())
        {
            self.install.vd_fabric_api.selected = Some(index);
            self.install.vd_fabric_api.expanded = false;
            cx.notify();
        }
    }

    pub(crate) fn clear_fabric_api(&mut self, cx: &mut Context<Self>) {
        self.install.vd_fabric_api.selected = self
            .install
            .vd_fabric_api
            .versions
            .as_ref()
            .and_then(|versions| (!versions.is_empty()).then_some(0));
        cx.notify();
    }

    pub(crate) fn toggle_fabric_api(&mut self, cx: &mut Context<Self>) {
        self.install.vd_fabric_api.expanded = !self.install.vd_fabric_api.expanded;
        cx.notify();
    }
}
