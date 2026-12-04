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

mod actions;
mod load;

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
