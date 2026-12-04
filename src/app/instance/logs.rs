use super::*;

impl Shell {
    pub(crate) fn load_instance_log(&mut self, version_id: &str, cx: &mut Context<Self>) {
        if self.instance.log_loading {
            return;
        }
        self.instance.log_loading = true;
        let game_dir = self.game_dir.clone();
        let version_id = version_id.to_string();
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let text = elytra_domain::launcher::process::read_game_log(&game_dir, &version_id);
            let _ = tx.send(text);
        });
        cx.spawn(async move |this, cx| {
            let text = rx.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                this.instance.log_loading = false;
                this.instance.log = Some(if text.trim().is_empty() {
                    t!("settings.version.setup.logs.empty").to_string()
                } else {
                    text
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn open_instance_log_dir(&self, version_id: &str, cx: &mut Context<Self>) {
        let version_dir = self.game_dir.join("versions").join(version_id);
        let logs = version_dir.join("logs");
        let target = if logs.is_dir() { logs } else { version_dir };
        let _ = std::fs::create_dir_all(&target);
        cx.open_with_system(&target);
    }
}
