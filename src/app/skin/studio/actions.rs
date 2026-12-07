use super::*;

impl Shell {
    pub(crate) fn studio_begin_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        self.skin.studio.dragging = true;
        self.skin.studio.drag_last = Some((f32::from(position.x), f32::from(position.y)));
        cx.notify();
    }

    pub(crate) fn studio_drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        if !self.skin.studio.dragging {
            return;
        }
        let current = (f32::from(position.x), f32::from(position.y));
        let Some(last) = self.skin.studio.drag_last else {
            self.skin.studio.drag_last = Some(current);
            return;
        };
        let dx = current.0 - last.0;
        let dy = current.1 - last.1;
        self.skin.studio.drag_last = Some(current);
        self.skin.studio.yaw -= dx * 0.010_472; // 0.6° / px
        let limit = PITCH_LIMIT_DEG.to_radians();
        self.skin.studio.pitch = (self.skin.studio.pitch + dy * 0.008_727).clamp(-limit, limit);
        if self.skin.studio.drag_render_at.elapsed().as_millis() >= 16 {
            self.skin.studio.drag_render_at = Instant::now();
            self.render_studio();
        }
        cx.notify();
    }

    pub(crate) fn studio_end_drag(&mut self, cx: &mut Context<Self>) {
        if self.skin.studio.dragging {
            self.skin.studio.dragging = false;
            self.skin.studio.drag_last = None;
            self.render_studio();
            cx.notify();
        }
    }

    pub(crate) fn studio_reset_view(&mut self, cx: &mut Context<Self>) {
        self.skin.studio.yaw = DEFAULT_YAW_DEG.to_radians();
        self.skin.studio.pitch = DEFAULT_PITCH_DEG.to_radians();
        self.skin.studio.zoom = 1.0;
        self.render_studio();
        cx.notify();
    }

    pub(crate) fn studio_zoom_by(&mut self, factor: f32, cx: &mut Context<Self>) {
        self.skin.studio.zoom = (self.skin.studio.zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        self.render_studio();
        cx.notify();
    }

    pub(crate) fn select_studio_skin(
        &mut self,
        selection: StudioSelection,
        cx: &mut Context<Self>,
    ) {
        let studio = &mut self.skin.studio;
        studio.selected = selection.clone();
        match selection {
            StudioSelection::Official => {
                studio.preview_pixels = studio.official_pixels.clone().unwrap_or_default();
                studio.preview_slim = studio.official_model.eq_ignore_ascii_case("slim");
            }
            StudioSelection::Local(id) => {
                if let Some(item) = studio.local.iter().find(|item| item.id == id) {
                    if let Some(pixels) = decode_skin(&item.skin) {
                        studio.preview_pixels = pixels;
                    }
                    studio.preview_slim = item.variant.eq_ignore_ascii_case("SLIM");
                }
            }
        }
        self.render_studio();
        cx.notify();
    }

    pub(crate) fn studio_use_cape(&mut self, id: String, cx: &mut Context<Self>) {
        if self.skin.studio.cape_busy || id == self.skin.studio.selected_cape {
            return;
        }
        let previous = self.skin.studio.selected_cape.clone();
        self.skin.studio.selected_cape = id.clone();
        self.refresh_studio_cape_preview();
        self.skin.studio.cape_busy = true;
        self.skin.studio.error = None;
        self.render_studio();
        cx.notify();

        let (tx, rx) = futures::channel::oneshot::channel();
        let cape_id = id.clone();
        elytra_domain::util::spawn(async move {
            let result = async {
                let token = ms_account::valid_access_token().await?;
                if cape_id.is_empty() {
                    ms_account::disable_cape(&token).await
                } else {
                    ms_account::set_active_cape(&token, &cape_id).await
                }
            }
            .await
            .map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(String::new()));
            this.update(cx, |this, cx| {
                this.skin.studio.cape_busy = false;
                match result {
                    Ok(()) => {
                        if id.is_empty() {
                            this.show_toast(t!("skin.studio.capeRemoved").to_string(), cx);
                        } else {
                            let alias = this
                                .skin
                                .studio
                                .capes
                                .iter()
                                .find(|cape| cape.id == id)
                                .map(|cape| {
                                    if cape.alias.is_empty() {
                                        cape.id.chars().take(8).collect::<String>()
                                    } else {
                                        cape.alias.clone()
                                    }
                                })
                                .unwrap_or_default();
                            this.show_toast(
                                t!("skin.studio.capeSwitched", name = alias).to_string(),
                                cx,
                            );
                        }
                        this.load_studio_capes(cx);
                    }
                    Err(error) => {
                        this.skin.studio.selected_cape = previous;
                        this.refresh_studio_cape_preview();
                        this.render_studio();
                        this.skin.studio.error = Some(
                            t!("skin.studio.capeFailed", error = format_error_text(&error))
                                .to_string(),
                        );
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn studio_pick_skin(&mut self, cx: &mut Context<Self>) {
        if self.skin.studio.apply_busy {
            return;
        }
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            this.update(cx, |this, cx| {
                if this.skin.studio.apply_busy {
                    return;
                }
                this.skin.studio.pending_skin = Some(path);
                this.skin.studio.picked_model = None;
                this.skin.studio.model_dialog_open = true;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn studio_close_model_dialog(&mut self, cx: &mut Context<Self>) {
        self.skin.studio.model_dialog_open = false;
        self.skin.studio.picked_model = None;
        self.skin.studio.pending_skin = None;
        cx.notify();
    }

    pub(crate) fn studio_confirm_upload(&mut self, cx: &mut Context<Self>) {
        let Some(model) = self.skin.studio.picked_model.take() else {
            return;
        };
        let Some(path) = self.skin.studio.pending_skin.take() else {
            return;
        };
        self.skin.studio.model_dialog_open = false;
        self.studio_upload_path(path, model, cx);
    }

    pub(crate) fn studio_apply_selected(&mut self, cx: &mut Context<Self>) {
        let Some(item) = self.skin.studio.selected_local().cloned() else {
            return;
        };
        self.studio_upload_path(PathBuf::from(item.path), item.variant, cx);
    }

    fn studio_upload_path(&mut self, path: PathBuf, variant: String, cx: &mut Context<Self>) {
        if self.skin.studio.apply_busy || self.accounts.ms_account.is_none() {
            return;
        }
        self.skin.studio.apply_busy = true;
        self.skin.studio.error = None;
        cx.notify();
        let uuid = self
            .accounts
            .ms_account
            .as_ref()
            .map(|account| account.uuid.clone())
            .unwrap_or_default();
        let (tx, rx) = futures::channel::oneshot::channel();
        elytra_domain::util::spawn(async move {
            let result = async {
                let token = ms_account::valid_access_token().await?;
                let path_text = path.to_string_lossy().to_string();
                ms_account::upload_skin(&token, &path_text, &variant).await?;
                tokio::time::sleep(APPLY_SETTLE).await;
                let (url, model) = mojang::skin_profile_with_fallback(&uuid).await?;
                let skin = ms_account::fetch_b64(&url, "skin").await?;
                Ok::<_, elytra_domain::error::CoreError>((skin, model))
            }
            .await
            .map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(String::new()));
            this.update(cx, |this, cx| {
                this.skin.studio.apply_busy = false;
                match result {
                    Ok((skin, model)) => {
                        this.skin.studio.official_pixels = decode_skin(&skin);
                        this.skin.studio.official_skin = skin;
                        this.skin.studio.official_model = model;
                        this.skin.studio.selected = StudioSelection::Official;
                        this.skin.studio.preview_pixels =
                            this.skin.studio.official_pixels.clone().unwrap_or_default();
                        this.skin.studio.preview_slim =
                            this.skin.studio.official_model.eq_ignore_ascii_case("slim");
                        this.ensure_studio_thumbnails();
                        this.render_studio();
                        this.auto_cache_official_skin(cx);
                        this.refresh_premium_avatar(cx);
                        this.show_toast(t!("skin.studio.skinUpdated").to_string(), cx);
                    }
                    Err(error) => {
                        this.skin.studio.error = Some(
                            t!(
                                "skin.studio.changeFailed",
                                error = format_error_text(&error)
                            )
                            .to_string(),
                        );
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn studio_delete_local(&mut self, id: String, cx: &mut Context<Self>) {
        match local_skins::remove(&id) {
            Ok(list) => {
                let removed = self
                    .skin
                    .studio
                    .local
                    .iter()
                    .find(|item| item.id == id)
                    .map(|item| item.name.clone())
                    .unwrap_or_default();
                self.skin.studio.local = list;
                if self.skin.studio.selected == StudioSelection::Local(id.clone()) {
                    self.select_studio_skin(StudioSelection::Official, cx);
                }
                self.ensure_studio_thumbnails();
                self.show_toast(t!("skin.studio.deleted", name = removed).to_string(), cx);
                cx.notify();
            }
            Err(error) => {
                self.skin.studio.error = Some(
                    t!(
                        "skin.studio.deleteFailed",
                        error = format_error_text(&error.to_string())
                    )
                    .to_string(),
                );
                cx.notify();
            }
        }
    }

    pub(crate) fn studio_export(&mut self, cx: &mut Context<Self>) {
        if self.skin.studio.official_skin.is_empty() {
            return;
        }
        let name = self
            .accounts
            .ms_account
            .as_ref()
            .map(|account| format!("{}.png", account.name))
            .unwrap_or_else(|| "skin.png".to_string());
        let skin = self.skin.studio.official_skin.clone();
        let directory = elytra_domain::util::downloads_dir();
        let rx = cx.prompt_for_new_path(&directory, Some(&name));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else {
                return;
            };
            let path = png_export_path(path).to_string_lossy().to_string();
            this.update(cx, |this, cx| {
                match local_skins::export_png(&path, &skin) {
                    Ok(()) => this.show_toast(t!("skin.studio.skinSaved").to_string(), cx),
                    Err(error) => {
                        this.skin.studio.error = Some(
                            t!(
                                "skin.studio.saveFailed",
                                error = format_error_text(&error.to_string())
                            )
                            .to_string(),
                        );
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
