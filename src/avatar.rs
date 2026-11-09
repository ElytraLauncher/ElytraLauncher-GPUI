//! 离线账号默认头像：Steve 头部正面放大。

use std::sync::Arc;

use gpui_kit::*;

pub(crate) fn steve_avatar() -> Option<Arc<RenderImage>> {
    let img = image::open("assets/steve.png").ok()?.to_rgba8();
    // 头部正面 UV (8,8)-(16,16)，最近邻放大到 64×64；GPUI 按 BGRA 解释
    let mut rgba = vec![0u8; 64 * 64 * 4];
    for y in 0..64u32 {
        for x in 0..64u32 {
            let px = img.get_pixel(8 + x / 8, 8 + y / 8);
            let offset = ((y * 64 + x) * 4) as usize;
            rgba[offset] = px[2];
            rgba[offset + 1] = px[1];
            rgba[offset + 2] = px[0];
            rgba[offset + 3] = px[3];
        }
    }
    let buffer = image::RgbaImage::from_raw(64, 64, rgba)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}
