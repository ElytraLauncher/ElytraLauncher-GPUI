use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::format::format_error_text;

impl Shell {
    pub(crate) fn load_instance_upgrade(&mut self, version_id: &str, cx: &mut Context<Self>) {
        self.instance.upgrade_loading = true;
        self.instance.upgrade_error = None;
        self.instance.upgrade_report = None;
        self.instance.upgrade_disable_unknown = false;
        match elytra_domain::game::version::upgrade::upgrade_info(version_id) {
            Ok(info) => {
                self.instance.upgrade_target_mc = self
                    .install
                    .vanilla_latest_release
                    .clone()
                    .unwrap_or_else(|| info.mc_version.clone());
                self.instance.upgrade_target_loader = match info.loader.as_str() {
                    "fabric" | "forge" | "neoforge" | "quilt" => info.loader.clone(),
                    _ => "vanilla".to_string(),
                };
                self.instance.upgrade_loader_version =
                    if self.instance.upgrade_target_loader == "vanilla" {
                        String::new()
                    } else {
                        info.loader_version.clone().unwrap_or_default()
                    };
                self.instance.upgrade_info = Some(info);
            }
            Err(error) => {
                self.instance.upgrade_info = None;
                self.instance.upgrade_error = Some(format_error_text(&error.to_string()));
            }
        }
        self.instance.upgrade_loading = false;
        if self.install.vanilla_versions.is_empty() && !self.install.vanilla_loading {
            self.load_vanilla_list(cx);
        }
        let loader = self.instance.upgrade_target_loader.clone();
        let mc = self.instance.upgrade_target_mc.clone();
        if loader != "vanilla" && self.instance.upgrade_loader_versions.is_empty() && !mc.is_empty()
        {
            self.load_instance_upgrade_loader_versions(&loader, &mc, cx);
        }
        cx.notify();
    }

    pub(crate) fn load_instance_upgrade_loader_versions(
        &mut self,
        loader: &str,
        mc: &str,
        cx: &mut Context<Self>,
    ) {
        use elytra_domain::game::loader::version_query::{
            fabric_versions, forge_versions, neoforge_versions, quilt_versions,
        };
        if loader == "vanilla" || mc.is_empty() {
            self.instance.upgrade_loader_versions.clear();
            self.instance.upgrade_loader_version.clear();
            self.instance.upgrade_loader_loading = false;
            cx.notify();
            return;
        }
        let preferred = self
            .instance
            .upgrade_info
            .as_ref()
            .filter(|info| info.loader == loader)
            .and_then(|info| info.loader_version.clone())
            .unwrap_or_default();
        self.instance.upgrade_loader_loading = true;
        self.instance.upgrade_loader_versions.clear();
        self.instance.upgrade_loader_version.clear();
        cx.notify();
        let expected_loader = loader.to_string();
        let expected_mc = mc.to_string();
        let loader = loader.to_string();
        let mc = mc.to_string();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| error.to_string())
                .and_then(|runtime| {
                    runtime
                        .block_on(async {
                            match loader.as_str() {
                                "fabric" => fabric_versions(&mc).await,
                                "quilt" => quilt_versions(&mc).await,
                                "forge" => forge_versions(&mc).await,
                                "neoforge" => neoforge_versions(&mc).await,
                                _ => Ok(Vec::new()),
                            }
                        })
                        .map_err(|error| error.to_string())
                });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.loader.meta").to_string()));
            this.update(cx, |this, cx| {
                if this.instance.upgrade_target_loader != expected_loader
                    || this.instance.upgrade_target_mc != expected_mc
                {
                    return;
                }
                this.instance.upgrade_loader_loading = false;
                match result {
                    Ok(list) => {
                        this.instance.upgrade_loader_version = if list.contains(&preferred) {
                            preferred.clone()
                        } else {
                            list.first().cloned().unwrap_or_default()
                        };
                        this.instance.upgrade_loader_versions = list;
                        this.instance.upgrade_error = None;
                    }
                    Err(error) => {
                        this.instance.upgrade_loader_versions.clear();
                        this.instance.upgrade_loader_version.clear();
                        this.instance.upgrade_error = Some(format_error_text(&error));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
