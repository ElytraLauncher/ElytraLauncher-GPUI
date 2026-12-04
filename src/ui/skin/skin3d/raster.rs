use super::mesh::{UvRect, V3, VoxelBox, build_player, faces_of};
use super::types::{Pose, SkinImage};

type HitBuffer = Vec<Option<(u32, u32, u8)>>;

pub(super) struct PickBuffer {
    pub(super) layer: u8,
    pub(super) hits: HitBuffer,
    pub(super) depths: Vec<f32>,
}

#[derive(Clone, Copy, Debug)]
struct PaintedFace {
    points: [(f32, f32); 4],
    zs: [f32; 4],
    uv: UvRect,
    shade: f32,
    pub(super) layer: u8,
    cape: bool,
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
    texel_sized(pixels, 64, 64, x, y)
}

fn texel_sized(pixels: &[u8], width: u32, height: u32, x: i32, y: i32) -> Option<[u8; 4]> {
    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
        return None;
    }
    let offset = ((y as u32 * width + x as u32) * 4) as usize;
    let alpha = pixels.get(offset + 3).copied()?;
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

pub(super) fn render_impl(
    pixels: &[u8],
    yaw: f32,
    pitch: f32,
    unit: f32,
    slim: bool,
    pick: Option<&mut PickBuffer>,
    pose: Pose,
) -> SkinImage {
    render_boxes(
        pixels,
        build_player(slim, false, pose.animation, pose.phase, pose.hidden),
        yaw,
        pitch,
        20.0,
        36.0,
        (20.0 * unit) as u32,
        (36.0 * unit) as u32,
        0.92,
        pick,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_boxes(
    pixels: &[u8],
    boxes: Vec<VoxelBox>,
    yaw: f32,
    pitch: f32,
    design_w: f32,
    design_h: f32,
    width: u32,
    height: u32,
    fill: f32,
    mut pick: Option<&mut PickBuffer>,
    cape: Option<&[u8]>,
) -> SkinImage {
    let (sin_y, cos_y) = yaw.sin_cos();
    let (sin_p, cos_p) = pitch.sin_cos();
    let mut faces: Vec<PaintedFace> = Vec::new();
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    for voxel in boxes {
        let (swing_sin, swing_cos) = voxel.swing.sin_cos();
        let pivot = voxel.h / 2.0;
        for face in faces_of(&voxel) {
            // 法线与顶点做同一旋转,背面剔除与明暗才不会错位。
            let normal = if voxel.swing == 0.0 {
                face.normal
            } else {
                V3::new(
                    face.normal.x,
                    face.normal.y * swing_cos - face.normal.z * swing_sin,
                    face.normal.y * swing_sin + face.normal.z * swing_cos,
                )
            };
            // 背面剔除：法线转视空间后深度分量 > 0 才朝向观察者。
            let nz1 = normal.x * sin_y + normal.z * cos_y;
            let depth_normal = normal.y * sin_p + nz1 * cos_p;
            if depth_normal <= 1e-4 {
                continue;
            }
            let mut points = [(0.0_f32, 0.0_f32); 4];
            let mut zs = [0.0_f32; 4];
            for (index, corner) in face.corners.iter().enumerate() {
                let (mut ly, mut lz) = (corner.y, corner.z);
                if voxel.swing != 0.0 {
                    let dy = ly - pivot;
                    let ny = pivot + dy * swing_cos - lz * swing_sin;
                    let nz = dy * swing_sin + lz * swing_cos;
                    ly = ny;
                    lz = nz;
                }
                let wx = voxel.cx + corner.x;
                let wy = voxel.cy + ly;
                let wz = voxel.cz + lz;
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
                shade: shade_for(normal),
                layer: if voxel.inflate > 0.0 { 1 } else { 0 },
                cape: voxel.cape,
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
    let center_x = (min_x + max_x) / 2.0;
    let center_y = (min_y + max_y) / 2.0;
    let scale = (width as f32 / design_w).min(height as f32 / design_h) * fill;
    let off_x = width as f32 / 2.0 - center_x * scale;
    let off_y = height as f32 / 2.0 - center_y * scale;

    let mut color = vec![0u8; (width * height * 4) as usize];
    let mut z_buffer = vec![f32::NEG_INFINITY; (width * height) as usize];
    if let Some(pick) = pick.as_deref_mut() {
        pick.hits.clear();
        pick.hits.resize((width * height) as usize, None);
        pick.depths.clear();
        pick.depths
            .resize((width * height) as usize, f32::NEG_INFINITY);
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
                    let tx = (w0 * ua + w1 * ub + w2 * uc).floor() as i32;
                    let ty = (w0 * va + w1 * vb + w2 * vc).floor() as i32;
                    // 拾取按目标图层单独维护深度：外层挡住内层时仍能画内层。
                    if let Some(pick) = pick.as_deref_mut()
                        && face.layer == pick.layer
                        && z > pick.depths[index]
                    {
                        pick.depths[index] = z;
                        pick.hits[index] = Some((tx as u32, ty as u32, face.layer));
                    }
                    if z <= z_buffer[index] {
                        continue;
                    }
                    let sampled = if face.cape {
                        cape.and_then(|texture| texel_sized(texture, 64, 32, tx, ty))
                    } else {
                        texel(pixels, tx, ty)
                    };
                    let pixel = match sampled {
                        Some(pixel) => pixel,
                        None => {
                            // 披风透明像素直接丢弃，不垫皮肤棋盘。
                            if face.cape {
                                continue;
                            }
                            // 第二层透明处必须透出内层；只有内层空白才垫棋盘。
                            if face.layer > 0 {
                                continue;
                            }
                            // 棋盘按每个皮肤像素一格（与 Tauri checkerTexture 一致），
                            // 4 像素一组会显得非常粗糙。
                            let checker = (tx + ty).rem_euclid(2) == 0;
                            let tone = if checker { 204u8 } else { 182u8 };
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
