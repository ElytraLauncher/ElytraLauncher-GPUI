use super::*;

impl Shell {
    pub(crate) fn open_skins(&mut self, cx: &mut Context<Self>) {
        if self.accounts.auth_mode != AuthMode::Premium || self.accounts.ms_account.is_none() {
            self.show_toast(t!("skin.studio.premiumOnly").to_string(), cx);
            self.active = Nav::Launch;
            cx.notify();
            return;
        }
        self.active = Nav::Skins;
        self.load_studio(cx);
    }

    pub(crate) fn load_studio(&mut self, cx: &mut Context<Self>) {
        self.skin.studio.load_gen += 1;
        let generation = self.skin.studio.load_gen;
        {
            let studio = &mut self.skin.studio;
            studio.phase = StudioPhase::Loading;
            studio.official_skin.clear();
            studio.official_model = "classic".into();
            studio.official_pixels = None;
            studio.official_error = None;
            studio.local.clear();
            studio.local_error = None;
            studio.capes.clear();
            studio.capes_error = None;
            studio.selected = StudioSelection::Official;
            studio.selected_cape.clear();
            studio.preview = None;
            studio.preview_pixels.clear();
            studio.preview_cape_pixels = None;
            studio.yaw = DEFAULT_YAW_DEG.to_radians();
            studio.pitch = DEFAULT_PITCH_DEG.to_radians();
            studio.zoom = 1.0;
            studio.error = None;
            studio.thumbnails.clear();
        }
        let Some(account) = self.accounts.ms_account.clone() else {
            return;
        };
        let uuid = account.uuid.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        elytra_domain::util::spawn(async move {
            let official = async {
                let (url, model) = mojang::skin_profile_with_fallback(&uuid).await?;
                let skin = ms_account::fetch_b64(&url, "skin").await?;
                Ok::<_, elytra_domain::error::CoreError>((skin, model))
            }
            .await
            .map_err(|error| error.to_string());
            let local = elytra_domain::util::spawn_blocking(local_skins::list_views)
                .await
                .unwrap_or_default();
            let _ = tx.send((official, local));
        });
        cx.spawn(async move |this, cx| {
            let Ok((official, local)) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                if this.skin.studio.load_gen != generation {
                    return;
                }
                this.apply_studio_load(official, local);
                this.skin.studio.phase = StudioPhase::Ready;
                this.render_studio();
                this.load_studio_capes(cx);
                this.auto_cache_official_skin(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn apply_studio_load(
        &mut self,
        official: Result<(String, String), String>,
        local: Vec<LocalSkinView>,
    ) {
        let studio = &mut self.skin.studio;
        studio.local = local;
        match official {
            Ok((skin, model)) => {
                studio.official_pixels = decode_skin(&skin);
                studio.official_skin = skin;
                studio.official_model = model;
            }
            Err(error) => {
                let (skin, pixels) = default_official_skin();
                studio.official_skin = skin;
                studio.official_model = "classic".into();
                studio.official_pixels = Some(pixels);
                studio.official_error = Some(
                    t!(
                        "skin.studio.errors.officialLoad",
                        error = format_error_text(&error)
                    )
                    .to_string(),
                );
            }
        }
        studio.preview_pixels = studio.official_pixels.clone().unwrap_or_default();
        studio.preview_slim = studio.official_model.eq_ignore_ascii_case("slim");
        self.ensure_studio_thumbnails();
    }

    pub(crate) fn ensure_studio_thumbnails(&mut self) {
        let studio = &self.skin.studio;
        let mut jobs: Vec<(String, String, bool)> = Vec::new();
        if !studio.official_skin.is_empty() {
            let slim = studio.official_model.eq_ignore_ascii_case("slim");
            jobs.push((
                studio.thumb_key(&studio.official_skin, slim),
                studio.official_skin.clone(),
                slim,
            ));
        }
        for item in &studio.local {
            if item.skin.is_empty() {
                continue;
            }
            let slim = item.variant.eq_ignore_ascii_case("SLIM");
            jobs.push((studio.thumb_key(&item.skin, slim), item.skin.clone(), slim));
        }
        for (key, skin, slim) in jobs {
            if self.skin.studio.thumbnails.contains_key(&key) {
                continue;
            }
            let Some(pixels) = decode_skin(&skin) else {
                continue;
            };
            let image = skin3d::render_full(
                &pixels,
                slim,
                0,
                0.0,
                DEFAULT_YAW_DEG.to_radians(),
                DEFAULT_PITCH_DEG.to_radians(),
                8.0,
                0.86,
                None,
            );
            if let Some(image) = rgba_to_render_image(image.width, image.height, image.pixels) {
                self.skin.studio.thumbnails.insert(key, image);
            }
        }
    }

    pub(crate) fn auto_cache_official_skin(&mut self, cx: &mut Context<Self>) {
        let studio = &self.skin.studio;
        if studio.official_skin.is_empty()
            || self.accounts.auth_mode != AuthMode::Premium
            || self.accounts.ms_account.is_none()
        {
            return;
        }
        if studio
            .local
            .iter()
            .any(|item| item.source == "microsoft" && item.skin == studio.official_skin)
        {
            return;
        }
        let name = t!("skin.studio.currentSkinName").to_string();
        let skin = studio.official_skin.clone();
        let variant = if studio.official_model.eq_ignore_ascii_case("slim") {
            "SLIM"
        } else {
            "CLASSIC"
        }
        .to_string();
        let generation = studio.load_gen;
        let task = elytra_domain::util::spawn_blocking(move || {
            local_skins::save(&name, &skin, &variant, "microsoft")
        });
        cx.spawn(async move |this, cx| {
            let _ = task.await;
            this.update(cx, |this, cx| {
                if this.skin.studio.load_gen != generation {
                    return;
                }
                this.skin.studio.local = local_skins::list_views();
                this.ensure_studio_thumbnails();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn load_studio_capes(&mut self, cx: &mut Context<Self>) {
        if self.accounts.auth_mode != AuthMode::Premium || self.accounts.ms_account.is_none() {
            return;
        }
        let generation = self.skin.studio.load_gen;
        let (tx, rx) = futures::channel::oneshot::channel();
        elytra_domain::util::spawn(async move {
            let result = async {
                let token = ms_account::valid_access_token().await?;
                ms_account::fetch_capes(&token).await
            }
            .await
            .map_err(|error| error.to_string());
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let Ok(result) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                if this.skin.studio.load_gen != generation {
                    return;
                }
                match result {
                    Ok(list) => {
                        let mut capes = Vec::with_capacity(list.len());
                        for cape in list {
                            let pixels = decode_cape(&cape.texture);
                            let thumb = pixels.as_deref().and_then(cape_thumb);
                            capes.push(StudioCape {
                                id: cape.id,
                                alias: cape.alias,
                                active: cape.active,
                                pixels,
                                thumb,
                            });
                        }
                        let active = capes
                            .iter()
                            .find(|cape| cape.active)
                            .map(|cape| cape.id.clone())
                            .unwrap_or_default();
                        this.skin.studio.capes = capes;
                        this.skin.studio.selected_cape = active;
                        this.refresh_studio_cape_preview();
                        this.skin.studio.capes_error = None;
                        this.render_studio();
                    }
                    Err(error) => {
                        this.skin.studio.capes_error = Some(
                            t!(
                                "skin.studio.errors.capesLoad",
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

    pub(crate) fn refresh_studio(&mut self, cx: &mut Context<Self>) {
        self.load_studio(cx);
        self.show_toast(t!("skin.studio.refreshed").to_string(), cx);
    }

    pub(crate) fn refresh_studio_cape_preview(&mut self) {
        let selected = self.skin.studio.selected_cape.clone();
        self.skin.studio.preview_cape_pixels = self
            .skin
            .studio
            .capes
            .iter()
            .find(|cape| cape.id == selected)
            .and_then(|cape| cape.pixels.clone());
    }

    pub(crate) fn render_studio(&mut self) {
        let studio = &mut self.skin.studio;
        if studio.preview_pixels.is_empty() {
            studio.preview = None;
            return;
        }
        let swing = 12.0
            + match studio.animation {
                1 => studio.animation_phase.sin() * 0.6,
                2 => studio.animation_phase.sin() * 3.4,
                _ => 0.0,
            };
        let cape = studio
            .preview_cape_pixels
            .as_deref()
            .map(|pixels| skin3d::CapeRender {
                pixels,
                swing_deg: swing,
            });
        let image = skin3d::render_full(
            &studio.preview_pixels,
            studio.preview_slim,
            studio.animation,
            studio.animation_phase,
            studio.yaw,
            studio.pitch,
            if studio.animation == 0 { 12.0 } else { 8.0 },
            BASE_FILL * studio.zoom,
            cape.as_ref(),
        );
        studio.preview = rgba_to_render_image(image.width, image.height, image.pixels);
    }

    pub(crate) fn set_studio_animation(&mut self, animation: usize, cx: &mut Context<Self>) {
        self.skin.studio.animation = animation;
        self.skin.studio.animation_gen = self.skin.studio.animation_gen.wrapping_add(1);
        let generation = self.skin.studio.animation_gen;
        self.render_studio();
        cx.notify();
        if animation == 0 {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let alive = this.update(cx, |this, cx| {
                    if this.skin.studio.animation_gen != generation
                        || this.skin.studio.animation == 0
                    {
                        return false;
                    }
                    this.skin.studio.animation_phase = (this.skin.studio.animation_phase
                        + skin3d::animation_phase_step(this.skin.studio.animation))
                        % std::f32::consts::TAU;
                    this.render_studio();
                    cx.notify();
                    true
                });
                if !matches!(alive, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }
}
