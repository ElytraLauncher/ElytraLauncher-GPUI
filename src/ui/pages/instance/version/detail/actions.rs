use super::*;

impl Shell {
    pub(super) fn version_detail_actions(
        &self,
        version: &crate::app::model::versions::VersionEntry,
        cx_ref: &Context<Self>,
    ) -> AnyElement {
        let setup_id = version.id.clone();
        let icon_id = version.id.clone();
        let rename_id = version.id.clone();
        div()
            .flex()
            .items_center()
            .gap(px(spacing::N2))
            .child(
                self.detail_icon_button("detail-setup", IconName::Settings2, cx_ref)
                    .tip(t!("launch.action.setup"))
                    .on_click(cx_ref.listener(move |this, _, _, cx| {
                        this.open_instance_settings(&setup_id, cx);
                    })),
            )
            .child(
                self.detail_icon_button("detail-icon", IconName::ImagePlus, cx_ref)
                    .tip(t!("launch.action.addIcon"))
                    .on_click(cx_ref.listener(move |this, _, window, cx| {
                        let version_dir = this.game_dir.join("versions").join(&icon_id);
                        let rx = cx.prompt_for_paths(PathPromptOptions {
                            files: true,
                            directories: false,
                            multiple: false,
                            prompt: None,
                        });
                        cx.spawn_in(window, async move |this, cx| {
                            let result = rx.await;
                            this.update_in(cx, |this, _window, cx| {
                                let Ok(Ok(Some(paths))) = result else {
                                    return;
                                };
                                let Some(path) = paths.into_iter().next() else {
                                    return;
                                };
                                match std::fs::read(&path) {
                                    Ok(bytes)
                                        if bytes.len() <= 1024 * 1024
                                            && elytra_domain::util::is_supported_image(&bytes) =>
                                    {
                                        let target = version_dir.join(
                                            elytra_domain::game::version::icon::CUSTOM_ICON_NAME,
                                        );
                                        match std::fs::write(target, bytes) {
                                            Ok(()) => {
                                                this.push_sys_log(
                                                    t!("launch.version.iconUpdated").to_string(),
                                                );
                                                this.show_toast(
                                                    t!("launch.version.iconUpdated").to_string(),
                                                    cx,
                                                );
                                            }
                                            Err(error) => {
                                                let message = t!(
                                                    "errors.version.iconWrite",
                                                    error = error.to_string()
                                                )
                                                .to_string();
                                                this.push_sys_log(message.clone());
                                                this.show_toast(message, cx);
                                            }
                                        }
                                    }
                                    Ok(_) => {
                                        let message = t!("errors.version.iconFormat").to_string();
                                        this.push_sys_log(message.clone());
                                        this.show_toast(message, cx);
                                    }
                                    Err(error) => {
                                        let message = t!(
                                            "errors.version.iconRead",
                                            error = error.to_string()
                                        )
                                        .to_string();
                                        this.push_sys_log(message.clone());
                                        this.show_toast(message, cx);
                                    }
                                }
                                cx.notify();
                            })
                            .ok();
                        })
                        .detach();
                    })),
            )
            .child(
                self.detail_icon_button("detail-rename", IconName::Pencil, cx_ref)
                    .tip(t!("launch.action.rename"))
                    .on_click(cx_ref.listener(move |this, _, window, cx| {
                        this.instance.version_rename_target = Some(rename_id.clone());
                        this.instance.version_rename_error = None;
                        this.close_all_transient_popups(cx);
                        this.instance.version_rename_open = true;
                        this.instance.version_rename_state.update(cx, |state, cx| {
                            state.set_value(rename_id.clone(), window, cx);
                        });
                        cx.notify();
                    })),
            )
            .into_any_element()
    }
}
