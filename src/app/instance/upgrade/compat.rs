use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::format::format_error_text;

impl Shell {
    pub(crate) fn check_instance_upgrade_compat(
        &mut self,
        version_id: &str,
        cx: &mut Context<Self>,
    ) {
        if self.instance.upgrade_checking {
            return;
        }
        let loader = self.instance.upgrade_target_loader.clone();
        let mc = self.instance.upgrade_target_mc.clone();
        if mc.is_empty() || (loader != "vanilla" && self.instance.upgrade_loader_version.is_empty())
        {
            return;
        }
        self.instance.upgrade_checking = true;
        self.instance.upgrade_error = None;
        cx.notify();
        let mods_dir = self.game_dir.join("versions").join(version_id).join("mods");
        let loader_version =
            (loader != "vanilla").then(|| self.instance.upgrade_loader_version.clone());
        let expected_loader = loader.clone();
        let expected_mc = mc.clone();
        let expected_version = loader_version.clone().unwrap_or_default();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => Ok(runtime.block_on(async move {
                    let files = elytra_domain::game::updates::scan_mod_files(&mods_dir);
                    elytra_domain::game::updates::check_upgrade_compat(
                        &mods_dir,
                        &files,
                        &mc,
                        &loader,
                        loader_version.as_deref(),
                    )
                    .await
                })),
                Err(error) => Err(error.to_string()),
            };
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err(t!("errors.unknown").to_string()));
            this.update(cx, |this, cx| {
                if this.instance.upgrade_target_loader != expected_loader
                    || this.instance.upgrade_target_mc != expected_mc
                    || (expected_loader != "vanilla"
                        && this.instance.upgrade_loader_version != expected_version)
                {
                    this.instance.upgrade_checking = false;
                    this.instance.upgrade_report = None;
                    cx.notify();
                    return;
                }
                this.instance.upgrade_checking = false;
                match result {
                    Ok(report) => {
                        this.instance.upgrade_report = Some(report);
                        this.instance.upgrade_error = None;
                    }
                    Err(error) => {
                        this.instance.upgrade_report = None;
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
