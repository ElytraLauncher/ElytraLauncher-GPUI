//! RGBA → GPUI 纹理的通用转换（BGRA 交换）。

use std::sync::Arc;

use gpui_kit::*;

pub(crate) fn to_rgba_parts(color: u32) -> [u8; 4] {
    [
        (color >> 24) as u8,
        (color >> 16) as u8,
        (color >> 8) as u8,
        color as u8,
    ]
}

/// BGRA 交换（GPUI 纹理按 BGRA 解释）。
pub(crate) fn swap_rb(pixels: &mut [u8]) {
    for chunk in pixels.as_chunks_mut::<4>().0 {
        chunk.swap(0, 2);
    }
}

/// RGBA 像素 → GPUI 纹理（自动 BGRA 交换）。
pub(crate) fn rgba_to_render_image(
    width: u32,
    height: u32,
    mut rgba: Vec<u8>,
) -> Option<Arc<RenderImage>> {
    swap_rb(&mut rgba);
    let buffer = image::RgbaImage::from_raw(width, height, rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}
