//! 皮肤像素 → 3D 预览与 512×512 放大图。

use std::sync::Arc;

use gpui_kit::*;

use crate::ui::skin::skin3d::render_skin_preview_animated;
use crate::ui::texture::swap_rb;

/// 64×64 RGBA → 3D 预览图。
pub(crate) fn render_skin3d(
    pixels: &[u8],
    yaw: f32,
    pitch: f32,
    slim: bool,
    animation: usize,
    phase: f32,
    unit: f32,
) -> Option<Arc<RenderImage>> {
    let image = render_skin_preview_animated(pixels, yaw, pitch, unit, slim, animation, phase);
    let mut rgba = image.pixels;
    swap_rb(&mut rgba);
    let buffer = image::RgbaImage::from_raw(image.width, image.height, rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// 64×64 RGBA → 512×512 最近邻放大图像（BGRA 序）。
pub(crate) fn build_skin_image(pixels: &[u8]) -> Option<Arc<RenderImage>> {
    let mut rgba = vec![0u8; 512 * 512 * 4];
    for y in 0..512u32 {
        for x in 0..512u32 {
            let src_x = x / 8;
            let src_y = y / 8;
            let src = ((src_y * 64 + src_x) * 4) as usize;
            let dst = ((y * 512 + x) * 4) as usize;
            rgba[dst] = pixels[src + 2];
            rgba[dst + 1] = pixels[src + 1];
            rgba[dst + 2] = pixels[src];
            rgba[dst + 3] = pixels[src + 3];
        }
    }
    let buffer = image::RgbaImage::from_raw(512, 512, rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}
