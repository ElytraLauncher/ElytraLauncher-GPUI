//! 账号头像：离线用户名 → Steve/Alex 默认皮肤 3D 头部；在线皮肤 PNG → 3D 头部。
//! 输出为 96×96，主头像与历史列表共用。

use std::sync::Arc;

use base64::Engine as _;
use gpui_kit::*;

use crate::ui::skin::skin3d::render_head;
use crate::ui::skin::skins::{ALEX_SKIN, STEVE_SKIN, skin_pixels_from_bytes};

/// 离线头像：按用户名哈希确定性选择 Steve/Alex（与游戏内默认皮肤一致）。
pub(crate) fn offline_head(name: &str) -> Option<Arc<RenderImage>> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let skin = if elytra_domain::util::fnv1a64(name) % 2 == 1 {
        ALEX_SKIN
    } else {
        STEVE_SKIN
    };
    head_from_bytes(skin)
}

/// 皮肤 PNG base64（sessionserver / 第三方皮肤源）→ 头像。
pub(crate) fn head_from_base64(encoded: &str) -> Option<Arc<RenderImage>> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    head_from_bytes(&bytes)
}

pub(crate) fn head_from_bytes(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let pixels = skin_pixels_from_bytes(bytes)?;
    head_from_pixels(&pixels)
}

fn head_from_pixels(pixels: &[u8]) -> Option<Arc<RenderImage>> {
    let image = render_head(pixels, 0.0, 0.0, 96);
    let mut rgba = image.pixels;
    // GPUI 纹理按 BGRA 解释。
    for chunk in rgba.as_chunks_mut::<4>().0 {
        chunk.swap(0, 2);
    }
    let buffer = image::RgbaImage::from_raw(image.width, image.height, rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}
