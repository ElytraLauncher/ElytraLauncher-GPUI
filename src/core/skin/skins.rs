//! 本地皮肤衣柜（exe 旁 skins/*.png）。

use crate::core::platform::dialogs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct SkinItem {
    pub name: String,
    pub path: PathBuf,
}

pub fn skins_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
        .unwrap_or_default()
        .join("skins")
}

pub fn load_skins() -> Vec<SkinItem> {
    let mut items = Vec::new();
    if let Ok(entries) = std::fs::read_dir(skins_dir()) {
        for entry in entries.flatten() {
            let path = entry.path();
            let is_png = path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("png"))
                .unwrap_or(false);
            if is_png {
                let name = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or("skin")
                    .to_string();
                items.push(SkinItem { name, path });
            }
        }
    }
    items.sort_by(|a, b| a.name.cmp(&b.name));
    items
}

pub fn import_skin() -> Option<SkinItem> {
    let file = dialogs::pick_file()?;
    let dir = skins_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let stem = file
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("skin");
    let mut name = stem.to_string();
    let mut counter = 1;
    while dir.join(format!("{name}.png")).exists() {
        name = format!("{stem}_{counter}");
        counter += 1;
    }
    let dest = dir.join(format!("{name}.png"));
    std::fs::copy(&file, &dest).ok()?;
    Some(SkinItem { name, path: dest })
}

pub fn delete_skin(item: &SkinItem) -> bool {
    std::fs::remove_file(&item.path).is_ok()
}

/// 读取为 64×64 RGBA（尺寸不符按最近邻取样）。
pub fn skin_pixels(path: &Path) -> Vec<u8> {
    let mut buffer = vec![0u8; 64 * 64 * 4];
    if let Ok(image) = image::open(path) {
        let rgba = image.to_rgba8();
        if rgba.width() == 0 || rgba.height() == 0 {
            return buffer;
        }
        for y in 0..64u32 {
            for x in 0..64u32 {
                let pixel = rgba.get_pixel(x.min(rgba.width() - 1), y.min(rgba.height() - 1));
                let offset = ((y * 64 + x) * 4) as usize;
                buffer[offset..offset + 4].copy_from_slice(&pixel.0);
            }
        }
    }
    buffer
}

/// 内置默认皮肤（steve）像素，RGBA。
pub fn default_pixels() -> Vec<u8> {
    skin_pixels(Path::new("assets/steve.png"))
}
