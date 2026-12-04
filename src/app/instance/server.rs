use super::*;

impl Shell {
    pub(crate) fn load_instance_server(
        &mut self,
        version_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.instance.server_loaded_for.as_deref() == Some(version_id) {
            return;
        }
        let cfg = elytra_domain::game::version::dir::version_server_section(version_id)
            .ok()
            .and_then(|section| elytra_domain::persist::read::<VersionServer>(&section).ok())
            .unwrap_or_default();
        let server = cfg.server.unwrap_or_default();
        let port = cfg.port.map(|port| port.to_string()).unwrap_or_default();
        self.instance
            .server_input
            .update(cx, |state, cx| state.set_value(server, window, cx));
        self.instance
            .port_input
            .update(cx, |state, cx| state.set_value(port, window, cx));
        self.instance.server_loaded_for = Some(version_id.to_string());
        self.instance.server_saved = false;
        cx.notify();
    }

    pub(crate) fn schedule_instance_server_save(
        &mut self,
        version_id: &str,
        cx: &mut Context<Self>,
    ) {
        self.instance.server_save_gen = self.instance.server_save_gen.wrapping_add(1);
        let generation = self.instance.server_save_gen;
        self.instance.server_saved = false;
        let version_id = version_id.to_string();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(400))
                .await;
            this.update(cx, |this, cx| {
                if this.instance.server_save_gen != generation {
                    return;
                }
                let server = this
                    .instance
                    .server_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                let port = this
                    .instance
                    .port_input
                    .read(cx)
                    .value()
                    .trim()
                    .parse::<u16>()
                    .ok();
                let saved = elytra_domain::game::version::dir::version_server_section(&version_id)
                    .and_then(|section| {
                        elytra_domain::persist::save(
                            &section,
                            &VersionServer {
                                server: (!server.is_empty()).then_some(server),
                                port,
                            },
                        )
                        .map_err(|error| elytra_domain::error::CoreError::new(error.to_string()))
                    });
                if let Err(error) = saved {
                    let message = format_error_text(&error.to_string());
                    this.push_sys_log(message.clone());
                    this.show_toast(message, cx);
                } else {
                    this.instance.server_saved = true;
                    this.instance.server_save_gen = this.instance.server_save_gen.wrapping_add(1);
                    let saved_generation = this.instance.server_save_gen;
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(1500))
                            .await;
                        this.update(cx, |this, cx| {
                            if this.instance.server_save_gen == saved_generation {
                                this.instance.server_saved = false;
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .detach();
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
