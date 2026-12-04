//! 衣柜（皮肤 / 披风）状态与操作：官方当前皮肤、本地衣柜、披风、3D 舞台。
//! 网络与文件操作走 elytra-core；UI 只消费结果并刷新预览。

use super::*;
use crate::ui::format::format_error_text;
use crate::ui::skin::{skin3d, skins};
use crate::ui::texture::rgba_to_render_image;
use base64::Engine as _;
use elytra_domain::auth::account as ms_account;
use elytra_domain::auth::skins as local_skins;
use elytra_domain::auth::{mojang, skins::LocalSkinView};
use std::time::{Duration, Instant};

/// 与 Tauri `DEFAULT_VIEW_YAW` / `DEFAULT_VIEW_PITCH` 一致（度）。
const DEFAULT_YAW_DEG: f32 = 30.0;
const DEFAULT_PITCH_DEG: f32 = 15.0;
const PITCH_LIMIT_DEG: f32 = 60.0;
const ZOOM_MIN: f32 = 0.4;
const ZOOM_MAX: f32 = 4.0;
const BASE_FILL: f32 = 0.532;
/// 换肤后等待 Mojang 纹理生效。
const APPLY_SETTLE: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StudioPhase {
    Loading,
    Ready,
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum StudioSelection {
    Official,
    Local(String),
}

#[derive(Clone)]
pub(crate) struct StudioCape {
    pub(crate) id: String,
    pub(crate) alias: String,
    pub(crate) active: bool,
    pub(crate) pixels: Option<Vec<u8>>,
    pub(crate) thumb: Option<Arc<RenderImage>>,
}

pub(crate) struct StudioState {
    pub(crate) phase: StudioPhase,
    pub(crate) official_skin: String,
    pub(crate) official_model: String,
    pub(crate) official_pixels: Option<Vec<u8>>,
    pub(crate) official_error: Option<String>,
    pub(crate) local: Vec<LocalSkinView>,
    pub(crate) local_error: Option<String>,
    pub(crate) tab: usize,
    pub(crate) capes: Vec<StudioCape>,
    pub(crate) capes_error: Option<String>,
    pub(crate) selected: StudioSelection,
    pub(crate) selected_cape: String,
    pub(crate) apply_busy: bool,
    pub(crate) cape_busy: bool,
    pub(crate) model_dialog_open: bool,
    pub(crate) pending_skin: Option<PathBuf>,
    pub(crate) picked_model: Option<String>,
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
    pub(crate) zoom: f32,
    pub(crate) animation: usize,
    pub(crate) animation_phase: f32,
    pub(crate) animation_gen: u64,
    pub(crate) dragging: bool,
    pub(crate) drag_last: Option<(f32, f32)>,
    pub(crate) drag_render_at: Instant,
    pub(crate) preview: Option<Arc<RenderImage>>,
    pub(crate) preview_pixels: Vec<u8>,
    pub(crate) preview_slim: bool,
    pub(crate) preview_cape_pixels: Option<Vec<u8>>,
    pub(crate) thumbnails: HashMap<String, Arc<RenderImage>>,
    pub(crate) load_gen: u64,
    pub(crate) error: Option<String>,
}

impl StudioState {
    pub(crate) fn new() -> Self {
        Self {
            phase: StudioPhase::Ready,
            official_skin: String::new(),
            official_model: "classic".into(),
            official_pixels: None,
            official_error: None,
            local: Vec::new(),
            local_error: None,
            tab: 0,
            capes: Vec::new(),
            capes_error: None,
            selected: StudioSelection::Official,
            selected_cape: String::new(),
            apply_busy: false,
            cape_busy: false,
            model_dialog_open: false,
            pending_skin: None,
            picked_model: None,
            yaw: DEFAULT_YAW_DEG.to_radians(),
            pitch: DEFAULT_PITCH_DEG.to_radians(),
            zoom: 1.0,
            animation: 0,
            animation_phase: 0.0,
            animation_gen: 0,
            dragging: false,
            drag_last: None,
            drag_render_at: Instant::now(),
            preview: None,
            preview_pixels: Vec::new(),
            preview_slim: false,
            preview_cape_pixels: None,
            thumbnails: HashMap::new(),
            load_gen: 0,
            error: None,
        }
    }

    pub(crate) fn selected_local(&self) -> Option<&LocalSkinView> {
        let StudioSelection::Local(id) = &self.selected else {
            return None;
        };
        self.local.iter().find(|item| &item.id == id)
    }

    pub(crate) fn current_slim(&self) -> bool {
        match self.selected_local() {
            Some(item) => item.variant.eq_ignore_ascii_case("SLIM"),
            None => self.official_model.eq_ignore_ascii_case("slim"),
        }
    }

    pub(crate) fn can_apply(&self) -> bool {
        self.selected_local().is_some() && !self.apply_busy
    }

    pub(crate) fn thumb_key(&self, skin: &str, slim: bool) -> String {
        format!("{}|{}", if slim { "S" } else { "C" }, skin)
    }
}

fn decode_skin(skin: &str) -> Option<Vec<u8>> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(skin)
        .ok()?;
    skins::skin_pixels_from_bytes(&bytes)
}

fn decode_cape(texture: &str) -> Option<Vec<u8>> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(texture)
        .ok()?;
    skins::cape_pixels_from_bytes(&bytes)
}

fn default_official_skin() -> (String, Vec<u8>) {
    let skin = base64::engine::general_purpose::STANDARD.encode(skins::STEVE_SKIN);
    let pixels = skins::skin_pixels_from_bytes(skins::STEVE_SKIN).unwrap_or_default();
    (skin, pixels)
}

/// 披风卡片缩略图：64×32 贴图的 (0,0)-(10,16) 正面区域放大到 40×64。
fn cape_thumb(pixels: &[u8]) -> Option<Arc<RenderImage>> {
    let mut rgba = vec![0u8; 40 * 64 * 4];
    for y in 0..64u32 {
        for x in 0..40u32 {
            let sx = x * 10 / 40;
            let sy = y * 16 / 64;
            let src = ((sy * 64 + sx) * 4) as usize;
            let dst = ((y * 40 + x) * 4) as usize;
            if src + 4 <= pixels.len() {
                rgba[dst..dst + 4].copy_from_slice(&pixels[src..src + 4]);
            }
        }
    }
    rgba_to_render_image(40, 64, rgba)
}

impl Shell {
    /// 打开衣柜（仅正版账号；与 Tauri 一致，非正版提示后回到启动页）。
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

    /// 生成缺失的 3D 卡片缩略图（官方当前 + 本地条目）。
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

    fn auto_cache_official_skin(&mut self, cx: &mut Context<Self>) {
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

    fn load_studio_capes(&mut self, cx: &mut Context<Self>) {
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

    fn refresh_studio_cape_preview(&mut self) {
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
        let directory = export_directory();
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
