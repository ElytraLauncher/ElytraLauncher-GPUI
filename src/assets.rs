//! 应用自有资源：编译期嵌入 `assets/`，避免 release 依赖工作目录或旁边目录。
//! GPUI Kit 的图标/字体继续回退到 `AllAssets`。

use std::borrow::Cow;

use gpui_kit::assets::AllAssets;
use gpui_kit::*;

#[derive(rust_embed::RustEmbed)]
#[folder = "assets"]
struct Files;

pub(crate) struct AppAssets;

/// 读取编译期嵌入的原始资源。
pub(crate) fn embedded(path: &str) -> Option<Cow<'static, [u8]>> {
    let key = path.strip_prefix("assets/").unwrap_or(path);
    Files::get(key).map(|file| file.data)
}

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(data) = embedded(path) {
            return Ok(Some(data));
        }
        AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = AllAssets.list(path)?;
        let prefix = path.strip_prefix("assets/").unwrap_or(path);
        paths.extend(
            Files::iter()
                .filter(|name| name.starts_with(prefix))
                .map(|name| SharedString::from(format!("assets/{name}"))),
        );
        Ok(paths)
    }
}
