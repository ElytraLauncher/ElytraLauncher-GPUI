//! 皮肤像素解码与内置默认皮肤（衣柜与头像共用）。

use std::path::Path;

/// 编译期内置默认皮肤（头像 / 衣柜兜底共用）。
pub const STEVE_SKIN: &[u8] = include_bytes!("../../../assets/steve.png");
pub const ALEX_SKIN: &[u8] = include_bytes!("../../../assets/alex.png");

/// 读取为 64×64 RGBA（尺寸不符按最近邻取样）。
pub fn skin_pixels(path: &Path) -> Vec<u8> {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| skin_pixels_from_bytes(&bytes))
        .unwrap_or_else(|| vec![0u8; 64 * 64 * 4])
}

/// PNG/JPEG 等图片字节 → 64×64 RGBA（尺寸不符按最近邻取样）。
pub fn skin_pixels_from_bytes(bytes: &[u8]) -> Option<Vec<u8>> {
    let rgba = image::load_from_memory(bytes).ok()?.to_rgba8();
    if rgba.width() == 0 || rgba.height() == 0 {
        return None;
    }
    let mut buffer = vec![0u8; 64 * 64 * 4];
    for y in 0..64u32 {
        for x in 0..64u32 {
            let pixel = rgba.get_pixel(x.min(rgba.width() - 1), y.min(rgba.height() - 1));
            let offset = ((y * 64 + x) * 4) as usize;
            buffer[offset..offset + 4].copy_from_slice(&pixel.0);
        }
    }
    Some(buffer)
}

/// 披风贴图 → 64×32 RGBA（尺寸不符按最近邻取样）。
pub fn cape_pixels_from_bytes(bytes: &[u8]) -> Option<Vec<u8>> {
    let rgba = image::load_from_memory(bytes).ok()?.to_rgba8();
    if rgba.width() == 0 || rgba.height() == 0 {
        return None;
    }
    let mut buffer = vec![0u8; 64 * 32 * 4];
    for y in 0..32u32 {
        for x in 0..64u32 {
            let pixel = rgba.get_pixel(x.min(rgba.width() - 1), y.min(rgba.height() - 1));
            let offset = ((y * 64 + x) * 4) as usize;
            buffer[offset..offset + 4].copy_from_slice(&pixel.0);
        }
    }
    Some(buffer)
}

/// 内置默认皮肤（steve）像素，RGBA。仅测试使用。
#[cfg(test)]
pub fn default_pixels() -> Vec<u8> {
    skin_pixels_from_bytes(STEVE_SKIN).unwrap_or_default()
}
