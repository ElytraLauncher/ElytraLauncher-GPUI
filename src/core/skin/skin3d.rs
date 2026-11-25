//! 皮肤 3D 软渲染：移植 Tauri `store/skin/skinRender.ts` 的算法
//! （正交投影 + 画家算法 + Mojang UV 布局）。

/// 渲染输出（RGBA，行优先）。
pub struct SkinImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[derive(Clone, Copy, Debug)]
struct V3 {
    x: f32,
    y: f32,
    z: f32,
}

impl V3 {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// 一个立方体：中心 + 尺寸 + UV 原点（左上角）+ 第二层膨胀。
#[derive(Clone, Copy)]
struct VoxelBox {
    cx: f32,
    cy: f32,
    cz: f32,
    w: f32,
    h: f32,
    d: f32,
    u: f32,
    v: f32,
    inflate: f32,
    mirror: bool,
}

/// UV 矩形（左上角 + 宽高，皮肤像素）。
type UvRect = (f32, f32, f32, f32);

#[derive(Clone, Copy)]
struct FaceDef {
    normal: V3,
    uv: UvRect,
    /// 左下、右下、右上、左上（从面外看）。
    corners: [V3; 4],
}

const INFLATE_HEAD: f32 = 0.5;
const INFLATE_LIMB: f32 = 0.25;

/// 1.8+ 64×64 布局（与 Tauri SKIN_UV 一致）。
const UV_HEAD: (f32, f32) = (0.0, 0.0);
const UV_HAT: (f32, f32) = (32.0, 0.0);
const UV_BODY: (f32, f32) = (16.0, 16.0);
const UV_JACKET: (f32, f32) = (16.0, 32.0);
const UV_RIGHT_ARM: (f32, f32) = (40.0, 16.0);
const UV_RIGHT_SLEEVE: (f32, f32) = (40.0, 32.0);
const UV_LEFT_ARM: (f32, f32) = (32.0, 48.0);
const UV_LEFT_SLEEVE: (f32, f32) = (48.0, 48.0);
const UV_RIGHT_LEG: (f32, f32) = (0.0, 16.0);
const UV_RIGHT_PANTS: (f32, f32) = (0.0, 32.0);
const UV_LEFT_LEG: (f32, f32) = (16.0, 48.0);
const UV_LEFT_PANTS: (f32, f32) = (0.0, 48.0);

fn corners_for(axis: u8, sign: f32, hw: f32, hh: f32, hd: f32) -> [V3; 4] {
    match axis {
        0 => [
            V3::new(sign * hw, -hh, sign * hd),
            V3::new(sign * hw, -hh, -sign * hd),
            V3::new(sign * hw, hh, -sign * hd),
            V3::new(sign * hw, hh, sign * hd),
        ],
        1 => [
            V3::new(-hw, sign * hh, -sign * hd),
            V3::new(hw, sign * hh, -sign * hd),
            V3::new(hw, sign * hh, sign * hd),
            V3::new(-hw, sign * hh, sign * hd),
        ],
        _ => [
            V3::new(-sign * hw, -hh, sign * hd),
            V3::new(sign * hw, -hh, sign * hd),
            V3::new(sign * hw, hh, sign * hd),
            V3::new(-sign * hw, hh, sign * hd),
        ],
    }
}

/// Mojang UV 展开：[深度][正面][深度][背面]，上下贴右上角。
fn faces_of(b: &VoxelBox) -> [FaceDef; 6] {
    let (u, v) = (b.u, b.v);
    let (uvw, uvh, uvd) = (b.w, b.h, b.d);
    let hw = b.w / 2.0 + b.inflate;
    let hh = b.h / 2.0 + b.inflate;
    let hd = b.d / 2.0 + b.inflate;
    let uv_z_minus: UvRect = (u + uvd + uvw + uvd, v + uvd, uvw, uvh);
    let uv_z_plus: UvRect = (u + uvd, v + uvd, uvw, uvh);
    [
        FaceDef {
            normal: V3::new(0.0, 1.0, 0.0),
            uv: (u + uvd, v, uvw, uvd),
            corners: corners_for(1, 1.0, hw, hh, hd),
        },
        FaceDef {
            normal: V3::new(0.0, -1.0, 0.0),
            uv: (u + uvd + uvw, v, uvw, uvd),
            corners: corners_for(1, -1.0, hw, hh, hd),
        },
        FaceDef {
            normal: V3::new(-1.0, 0.0, 0.0),
            uv: (u, v + uvd, uvd, uvh),
            corners: corners_for(0, -1.0, hw, hh, hd),
        },
        FaceDef {
            normal: V3::new(1.0, 0.0, 0.0),
            uv: (u + uvd + uvw, v + uvd, uvd, uvh),
            corners: corners_for(0, 1.0, hw, hh, hd),
        },
        FaceDef {
            normal: V3::new(0.0, 0.0, 1.0),
            uv: uv_z_plus,
            corners: corners_for(2, 1.0, hw, hh, hd),
        },
        FaceDef {
            normal: V3::new(0.0, 0.0, -1.0),
            uv: uv_z_minus,
            corners: corners_for(2, -1.0, hw, hh, hd),
        },
    ]
}

/// 组装玩家模型（原点：双脚间地面中心，y 向上，z 向正面）。
fn build_player(slim: bool, legacy: bool) -> Vec<VoxelBox> {
    let arm_w = if slim { 3.0_f32 } else { 4.0_f32 };
    let arm_d = 4.0_f32;
    let arm_x = if slim { 5.5_f32 } else { 6.0_f32 };
    let right_arm_uv = UV_RIGHT_ARM;
    let right_leg_uv = UV_RIGHT_LEG;
    let left_arm_uv = if legacy { right_arm_uv } else { UV_LEFT_ARM };
    let left_leg_uv = if legacy { right_leg_uv } else { UV_LEFT_LEG };
    let mk =
        |cx: f32, cy: f32, w: f32, h: f32, d: f32, uv: (f32, f32), inflate: f32, mirror: bool| {
            VoxelBox {
                cx,
                cy,
                cz: 0.0,
                w,
                h,
                d,
                u: uv.0,
                v: uv.1,
                inflate,
                mirror,
            }
        };
    vec![
        mk(0.0, 28.0, 8.0, 8.0, 8.0, UV_HEAD, 0.0, false),
        mk(0.0, 28.0, 8.0, 8.0, 8.0, UV_HAT, INFLATE_HEAD, false),
        mk(0.0, 18.0, 8.0, 12.0, 4.0, UV_BODY, 0.0, false),
        mk(0.0, 18.0, 8.0, 12.0, 4.0, UV_JACKET, INFLATE_LIMB, false),
        mk(-arm_x, 18.0, arm_w, 12.0, arm_d, right_arm_uv, 0.0, false),
        mk(
            -arm_x,
            18.0,
            arm_w,
            12.0,
            arm_d,
            UV_RIGHT_SLEEVE,
            INFLATE_LIMB,
            false,
        ),
        mk(arm_x, 18.0, arm_w, 12.0, arm_d, left_arm_uv, 0.0, legacy),
        mk(
            arm_x,
            18.0,
            arm_w,
            12.0,
            arm_d,
            if legacy {
                UV_RIGHT_SLEEVE
            } else {
                UV_LEFT_SLEEVE
            },
            INFLATE_LIMB,
            legacy,
        ),
        mk(-2.0, 6.0, 4.0, 12.0, 4.0, right_leg_uv, 0.0, false),
        mk(
            -2.0,
            6.0,
            4.0,
            12.0,
            4.0,
            UV_RIGHT_PANTS,
            INFLATE_LIMB,
            false,
        ),
        mk(2.0, 6.0, 4.0, 12.0, 4.0, left_leg_uv, 0.0, legacy),
        mk(
            2.0,
            6.0,
            4.0,
            12.0,
            4.0,
            if legacy {
                UV_RIGHT_PANTS
            } else {
                UV_LEFT_PANTS
            },
            INFLATE_LIMB,
            legacy,
        ),
    ]
}

struct PaintedFace {
    points: [(f32, f32); 4],
    zs: [f32; 4],
    uv: UvRect,
    shade: f32,
    layer: u8,
}

/// 正交投影（与 Tauri `project` 一致）。
fn project(
    x: f32,
    y: f32,
    z: f32,
    cos_y: f32,
    sin_y: f32,
    cos_p: f32,
    sin_p: f32,
) -> (f32, f32, f32) {
    let x1 = x * cos_y - z * sin_y;
    let z1 = x * sin_y + z * cos_y;
    let y2 = y * cos_p - z1 * sin_p;
    let z2 = y * sin_p + z1 * cos_p;
    (x1, -y2, z2)
}

fn shade_for(normal: V3) -> f32 {
    if normal.y > 0.0 {
        1.0
    } else if normal.y < 0.0 {
        0.55
    } else if normal.z > 0.0 {
        1.0
    } else if normal.z < 0.0 {
        0.85
    } else {
        0.66
    }
}

fn texel(pixels: &[u8], x: i32, y: i32) -> Option<[u8; 4]> {
    if x < 0 || y < 0 || x >= 64 || y >= 64 {
        return None;
    }
    let offset = ((y as u32 * 64 + x as u32) * 4) as usize;
    let alpha = pixels[offset + 3];
    if alpha <= 25 {
        return None;
    }
    Some([
        pixels[offset],
        pixels[offset + 1],
        pixels[offset + 2],
        alpha,
    ])
}

/// 拾取结果：皮肤纹理坐标 + 所在图层。
pub struct PickResult {
    pub x: u32,
    pub y: u32,
    pub layer: u8,
}

/// 渲染皮肤（`yaw`/`pitch` 为弧度；`unit` 为每体素像素数）。
pub fn render_skin(pixels: &[u8], yaw: f32, pitch: f32, unit: f32, slim: bool) -> SkinImage {
    render_impl(pixels, yaw, pitch, unit, slim, None)
}

/// 预览渲染：透明像素显示棋盘格。
pub fn render_skin_preview(
    pixels: &[u8],
    yaw: f32,
    pitch: f32,
    unit: f32,
    slim: bool,
) -> SkinImage {
    render_impl(pixels, yaw, pitch, unit, slim, None)
}

/// 3D 直绘拾取：给定预览坐标（逻辑像素），返回皮肤像素与图层。
pub fn pick_skin(
    pixels: &[u8],
    yaw: f32,
    pitch: f32,
    unit: f32,
    slim: bool,
    screen_x: f32,
    screen_y: f32,
) -> Option<PickResult> {
    // 预览尺寸 = 20×36 体素（与渲染一致），unit 由调用方按显示尺寸换算。
    let mut hits: Vec<Option<(u32, u32, u8)>> = Vec::new();
    let image = render_impl(pixels, yaw, pitch, unit, slim, Some(&mut hits));
    let px = screen_x.floor() as i64;
    let py = screen_y.floor() as i64;
    if px < 0 || py < 0 || px >= image.width as i64 || py >= image.height as i64 {
        return None;
    }
    let index = (py as u32 * image.width + px as u32) as usize;
    hits.get(index)
        .copied()
        .flatten()
        .map(|(x, y, layer)| PickResult { x, y, layer })
}

fn render_impl(
    pixels: &[u8],
    yaw: f32,
    pitch: f32,
    unit: f32,
    slim: bool,
    mut hits: Option<&mut Vec<Option<(u32, u32, u8)>>>,
) -> SkinImage {
    let (sin_y, cos_y) = yaw.sin_cos();
    let (sin_p, cos_p) = pitch.sin_cos();
    let mut faces: Vec<PaintedFace> = Vec::new();
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    for voxel in build_player(slim, false) {
        for face in faces_of(&voxel) {
            // 背面剔除：法线转视空间后深度分量 > 0 才朝向观察者。
            let nz1 = face.normal.x * sin_y + face.normal.z * cos_y;
            let depth_normal = face.normal.y * sin_p + nz1 * cos_p;
            if depth_normal <= 1e-4 {
                continue;
            }
            let mut points = [(0.0_f32, 0.0_f32); 4];
            let mut zs = [0.0_f32; 4];
            for (index, corner) in face.corners.iter().enumerate() {
                let wx = voxel.cx + corner.x;
                let wy = voxel.cy + corner.y;
                let wz = voxel.cz + corner.z;
                let (sx, sy, depth) = project(wx, wy, wz, cos_y, sin_y, cos_p, sin_p);
                points[index] = (sx, sy);
                zs[index] = depth;
                min_x = min_x.min(sx);
                max_x = max_x.max(sx);
                min_y = min_y.min(sy);
                max_y = max_y.max(sy);
            }
            faces.push(PaintedFace {
                points,
                zs,
                uv: face.uv,
                shade: shade_for(face.normal),
                layer: if voxel.inflate > 0.0 { 1 } else { 0 },
            });
        }
    }
    if faces.is_empty() {
        return SkinImage {
            width: 1,
            height: 1,
            pixels: vec![0; 4],
        };
    }
    // 固定构图：模型包围盒中心对齐画布中心。
    let width = (20.0 * unit) as u32;
    let height = (36.0 * unit) as u32;
    let center_x = (min_x + max_x) / 2.0;
    let center_y = (min_y + max_y) / 2.0;
    let fill = 0.92_f32;
    let scale = (width as f32 / 20.0).min(height as f32 / 36.0) * fill;
    let off_x = width as f32 / 2.0 - center_x * scale;
    let off_y = height as f32 / 2.0 - center_y * scale;

    let mut color = vec![0u8; (width * height * 4) as usize];
    let mut z_buffer = vec![f32::NEG_INFINITY; (width * height) as usize];
    if let Some(hit_buffer) = hits.as_mut() {
        hit_buffer.clear();
        hit_buffer.resize((width * height) as usize, None);
    }

    for face in &faces {
        // 四角纹理坐标：左下、右下、右上、左上（Tauri rasterizeFace 顺序）。
        let uvs = [
            (face.uv.0, face.uv.1 + face.uv.3),
            (face.uv.0 + face.uv.2, face.uv.1 + face.uv.3),
            (face.uv.0 + face.uv.2, face.uv.1),
            (face.uv.0, face.uv.1),
        ];
        let sx = [
            face.points[0].0 * scale + off_x,
            face.points[1].0 * scale + off_x,
            face.points[2].0 * scale + off_x,
            face.points[3].0 * scale + off_x,
        ];
        let sy = [
            face.points[0].1 * scale + off_y,
            face.points[1].1 * scale + off_y,
            face.points[2].1 * scale + off_y,
            face.points[3].1 * scale + off_y,
        ];
        for tri in [[0usize, 1, 2], [0, 2, 3]] {
            let ax = sx[tri[0]];
            let ay = sy[tri[0]];
            let bx = sx[tri[1]];
            let by = sy[tri[1]];
            let cx = sx[tri[2]];
            let cy = sy[tri[2]];
            let denom = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
            if denom.abs() < 1e-6 {
                continue;
            }
            let min_px = ax.min(bx).min(cx).floor().max(0.0) as u32;
            let max_px = ax.max(bx).max(cx).ceil().min(width as f32) as u32;
            let min_py = ay.min(by).min(cy).floor().max(0.0) as u32;
            let max_py = ay.max(by).max(cy).ceil().min(height as f32) as u32;
            let (ua, va) = uvs[tri[0]];
            let (ub, vb) = uvs[tri[1]];
            let (uc, vc) = uvs[tri[2]];
            let za = face.zs[tri[0]];
            let zb = face.zs[tri[1]];
            let zc = face.zs[tri[2]];
            for py in min_py..max_py {
                let fy = py as f32 + 0.5;
                for px in min_px..max_px {
                    let fx = px as f32 + 0.5;
                    let w0 = ((by - cy) * (fx - cx) + (cx - bx) * (fy - cy)) / denom;
                    let w1 = ((cy - ay) * (fx - cx) + (ax - cx) * (fy - cy)) / denom;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let z = w0 * za + w1 * zb + w2 * zc;
                    let index = (py * width + px) as usize;
                    if z <= z_buffer[index] {
                        continue;
                    }
                    let tx = (w0 * ua + w1 * ub + w2 * uc).floor() as i32;
                    let ty = (w0 * va + w1 * vb + w2 * vc).floor() as i32;
                    let pixel = match texel(pixels, tx, ty) {
                        Some(pixel) => pixel,
                        None => {
                            // 预览：透明像素垫棋盘格（4 像素一格），否则空白皮肤看起来是空白。
                            let checker =
                                ((tx.max(0) as u32 / 4) + (ty.max(0) as u32 / 4)) % 2 == 0;
                            let tone = if checker { 200u8 } else { 170u8 };
                            [tone, tone, tone, 255]
                        }
                    };
                    let shade = face.shade;
                    let offset = index * 4;
                    color[offset] = ((pixel[0] as f32 * shade) as u32).min(255) as u8;
                    color[offset + 1] = ((pixel[1] as f32 * shade) as u32).min(255) as u8;
                    color[offset + 2] = ((pixel[2] as f32 * shade) as u32).min(255) as u8;
                    color[offset + 3] = 255;
                    z_buffer[index] = z;
                    if let Some(hit_buffer) = hits.as_mut()
                        && let Some(slot) = hit_buffer.get_mut(index)
                    {
                        *slot = Some((tx as u32, ty as u32, face.layer));
                    }
                }
            }
        }
    }

    SkinImage {
        width,
        height,
        pixels: color,
    }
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
    use crate::core::skin::skins::default_pixels;

    #[test]
    #[ignore]
    fn dump_preview() {
        let pixels = default_pixels();
        let image = render_skin(&pixels, 0.0, 0.0, 12.0, false);
        let buffer = image::RgbaImage::from_raw(image.width, image.height, image.pixels).unwrap();
        buffer.save("target/render-test2.png").unwrap();
    }
}
