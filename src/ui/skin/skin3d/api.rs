use super::mesh::{build_cape, build_head, build_player};
use super::raster::{PickBuffer, render_boxes, render_impl};
use super::types::{CapeRender, PickResult, PickSpec, Pose, SkinImage};

/// 动画相位每 16ms 帧增量：保持原 30fps 时的角速度。
pub(crate) fn animation_phase_step(animation: usize) -> f32 {
    // 每 16ms 一帧；保持在 30fps 时代相同的角速度。
    if animation == 1 { 0.105 } else { 0.15 }
}

/// 3D 直绘拾取参数：屏幕坐标、目标图层与当前姿态。
#[allow(clippy::too_many_arguments)]
pub fn render_full(
    pixels: &[u8],
    slim: bool,
    animation: usize,
    phase: f32,
    yaw: f32,
    pitch: f32,
    ppv: f32,
    fill: f32,
    cape: Option<&CapeRender<'_>>,
) -> SkinImage {
    let mut boxes = build_player(slim, false, animation, phase, 0);
    if let Some(cape) = cape {
        boxes.push(build_cape(cape.swing_deg));
    }
    render_boxes(
        pixels,
        boxes,
        yaw,
        pitch,
        20.0,
        34.0,
        (20.0 * ppv) as u32,
        (34.0 * ppv) as u32,
        fill,
        None,
        cape.map(|cape| cape.pixels),
    )
}

/// 渲染皮肤（`yaw`/`pitch` 为弧度；`unit` 为每体素像素数）。仅测试使用。
#[cfg(test)]
pub fn render_skin(pixels: &[u8], yaw: f32, pitch: f32, unit: f32, slim: bool) -> SkinImage {
    render_impl(pixels, yaw, pitch, unit, slim, None, Pose::default())
}

/// 带姿态的预览渲染：animation 0=无、1=待机、2=行走，phase 为弧度。
pub fn render_skin_preview_animated(
    pixels: &[u8],
    yaw: f32,
    pitch: f32,
    unit: f32,
    slim: bool,
    pose: Pose,
) -> SkinImage {
    render_impl(pixels, yaw, pitch, unit, slim, None, pose)
}

/// 3D 直绘拾取：给定预览坐标（逻辑像素），返回皮肤像素与图层。
pub fn pick_skin(
    pixels: &[u8],
    yaw: f32,
    pitch: f32,
    unit: f32,
    slim: bool,
    spec: PickSpec,
) -> Option<PickResult> {
    // 预览尺寸 = 20×36 体素（与渲染一致），unit 由调用方按显示尺寸换算。
    let mut pick = PickBuffer {
        layer: spec.layer,
        hits: Vec::new(),
        depths: Vec::new(),
    };
    let image = render_impl(pixels, yaw, pitch, unit, slim, Some(&mut pick), spec.pose);
    let px = spec.screen.0.floor() as i64;
    let py = spec.screen.1.floor() as i64;
    if px < 0 || py < 0 || px >= image.width as i64 || py >= image.height as i64 {
        return None;
    }
    let index = (py as u32 * image.width + px as u32) as usize;
    pick.hits
        .get(index)
        .copied()
        .flatten()
        .map(|(x, y, layer)| PickResult { x, y, layer })
}

/// 渲染头部头像（正方形画布；默认正脸平视）。模型只含头部与帽子层。
pub fn render_head(pixels: &[u8], yaw: f32, pitch: f32, size: u32) -> SkinImage {
    render_boxes(
        pixels,
        build_head(),
        yaw,
        pitch,
        9.0,
        9.0,
        size,
        size,
        0.98,
        None,
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_solid_skin() {
        let mut pixels = vec![255u8; 64 * 64 * 4];
        for index in (0..pixels.len()).step_by(4) {
            pixels[index] = 200;
            pixels[index + 1] = 40;
            pixels[index + 2] = 40;
            pixels[index + 3] = 255;
        }
        let image = render_skin(&pixels, 0.5, 0.15, 8.0, false);
        assert!(image.width > 0 && image.height > 0);
        let visible = image
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[3] > 0)
            .count();
        assert!(visible > 1000, "expected visible pixels, got {visible}");
    }

    #[test]
    fn hidden_parts_remove_their_boxes() {
        let all = build_player(false, false, 0, 0.0, 0);
        assert_eq!(all.len(), 12);
        let hidden = build_player(false, false, 0, 0.0, 1 | 2 | 4 | 8 | 16 | 32);
        assert!(hidden.is_empty(), "all parts hidden should leave no boxes");
    }

    #[test]
    fn transparent_skin_renders_checker() {
        // 预览渲染对透明像素垫棋盘格，因此模型覆盖区非空且完全不透明。
        let pixels = vec![0u8; 64 * 64 * 4];
        let image = render_skin(&pixels, 0.0, 0.0, 8.0, false);
        let visible = image
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[3] > 0)
            .count();
        assert!(visible > 1000, "expected checker pixels, got {visible}");
    }
}

#[cfg(test)]
mod debug_tests {
    use super::*;
    use crate::ui::skin::skins::default_pixels;

    #[test]
    fn head_avatar_is_square_and_visible() {
        let head = render_head(&default_pixels(), 0.0, 0.0, 96);
        assert_eq!((head.width, head.height), (96, 96));
        let visible = head.pixels.chunks(4).filter(|pixel| pixel[3] > 0).count();
        assert!(
            visible > 4000,
            "head should cover most of the canvas: {visible}"
        );
    }

    #[test]
    #[ignore]
    fn dump_preview() {
        let pixels = default_pixels();
        let image = render_skin(&pixels, 0.0, 0.0, 12.0, false);
        let buffer = image::RgbaImage::from_raw(image.width, image.height, image.pixels).unwrap();
        buffer.save("target/render-test2.png").unwrap();
    }
}
