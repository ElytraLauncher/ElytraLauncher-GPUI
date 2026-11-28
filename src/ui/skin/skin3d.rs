//! 皮肤 3D 软渲染：移植 Tauri `store/skin/skinRender.ts` 的算法
//! （正交投影 + 画家算法 + Mojang UV 布局）。

/// 渲染输出（RGBA，行优先）。
pub struct SkinImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// 3D 预览姿态：animation 0=无、1=待机、2=行走，phase 为弧度。
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub animation: usize,
    pub phase: f32,
}

type HitBuffer = Vec<Option<(u32, u32, u8)>>;

/// 动画相位每 16ms 帧增量：保持原 30fps 时的角速度。
pub(crate) fn animation_phase_step(animation: usize) -> f32 {
    // 每 16ms 一帧；保持在 30fps 时代相同的角速度。
    if animation == 1 { 0.105 } else { 0.15 }
}

/// 3D 直绘拾取参数：屏幕坐标、目标图层与当前姿态。
#[derive(Clone, Copy, Debug)]
pub struct PickSpec {
    pub screen: (f32, f32),
    pub layer: u8,
    pub pose: Pose,
}

struct PickBuffer {
    layer: u8,
    hits: HitBuffer,
    depths: Vec<f32>,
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
    /// 绕 X 轴摆动弧度(四肢动画),枢轴在盒子顶部中心。
    swing: f32,
    /// 披风面：采样独立 64×32 贴图，不参与皮肤像素拾取。
    cape: bool,
    /// 披风的图案面朝 -z，需要交换前后 UV。
    flip_z: bool,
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
    let uv_z_plus: UvRect = if b.flip_z {
        (u + uvd + uvw + uvd, v + uvd, uvw, uvh)
    } else {
        (u + uvd, v + uvd, uvw, uvh)
    };
    let uv_z_minus: UvRect = if b.flip_z {
        (u + uvd, v + uvd, uvw, uvh)
    } else {
        (u + uvd + uvw + uvd, v + uvd, uvw, uvh)
    };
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
fn build_player(slim: bool, legacy: bool, animation: usize, phase: f32) -> Vec<VoxelBox> {
    let arm_w = if slim { 3.0_f32 } else { 4.0_f32 };
    let arm_d = 4.0_f32;
    let arm_x = if slim { 5.5_f32 } else { 6.0_f32 };
    let right_arm_uv = UV_RIGHT_ARM;
    let right_leg_uv = UV_RIGHT_LEG;
    let left_arm_uv = if legacy { right_arm_uv } else { UV_LEFT_ARM };
    let left_leg_uv = if legacy { right_leg_uv } else { UV_LEFT_LEG };
    let mk = |cx: f32, cy: f32, w: f32, h: f32, d: f32, uv: (f32, f32), inflate: f32| VoxelBox {
        cx,
        cy,
        cz: 0.0,
        w,
        h,
        d,
        u: uv.0,
        v: uv.1,
        inflate,
        swing: 0.0,
        cape: false,
        flip_z: false,
    };
    let mut boxes = vec![
        mk(0.0, 28.0, 8.0, 8.0, 8.0, UV_HEAD, 0.0),
        mk(0.0, 28.0, 8.0, 8.0, 8.0, UV_HAT, INFLATE_HEAD),
        mk(0.0, 18.0, 8.0, 12.0, 4.0, UV_BODY, 0.0),
        mk(0.0, 18.0, 8.0, 12.0, 4.0, UV_JACKET, INFLATE_LIMB),
        mk(-arm_x, 18.0, arm_w, 12.0, arm_d, right_arm_uv, 0.0),
        mk(
            -arm_x,
            18.0,
            arm_w,
            12.0,
            arm_d,
            UV_RIGHT_SLEEVE,
            INFLATE_LIMB,
        ),
        mk(arm_x, 18.0, arm_w, 12.0, arm_d, left_arm_uv, 0.0),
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
        ),
        mk(-2.0, 6.0, 4.0, 12.0, 4.0, right_leg_uv, 0.0),
        mk(-2.0, 6.0, 4.0, 12.0, 4.0, UV_RIGHT_PANTS, INFLATE_LIMB),
        mk(2.0, 6.0, 4.0, 12.0, 4.0, left_leg_uv, 0.0),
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
        ),
    ];
    // 摆动以肩/髋顶部为枢轴;手脚反相,行走时更自然。
    match animation {
        1 => {
            let idle = phase.sin() * 0.06;
            boxes[4].swing = idle;
            boxes[5].swing = idle;
            boxes[6].swing = -idle;
            boxes[7].swing = -idle;
        }
        2 => {
            let walk = phase.sin() * 0.6;
            boxes[4].swing = walk;
            boxes[5].swing = walk;
            boxes[6].swing = -walk;
            boxes[7].swing = -walk;
            boxes[8].swing = -walk;
            boxes[9].swing = -walk;
            boxes[10].swing = walk;
            boxes[11].swing = walk;
        }
        _ => {}
    }
    boxes
}

/// 头像专用模型：只保留头部本体与帽子层（Tauri `buildHead` 等价）。
fn build_head() -> Vec<VoxelBox> {
    let mk = |uv: (f32, f32), inflate: f32| VoxelBox {
        cx: 0.0,
        cy: 0.0,
        cz: 0.0,
        w: 8.0,
        h: 8.0,
        d: 8.0,
        u: uv.0,
        v: uv.1,
        inflate,
        swing: 0.0,
        cape: false,
        flip_z: false,
    };
    vec![mk(UV_HEAD, 0.0), mk(UV_HAT, INFLATE_HEAD)]
}

/// 披风模型：10×16×1 板，挂在肩后；图案面朝 -z（flip_z）。
fn build_cape(swing_deg: f32) -> VoxelBox {
    VoxelBox {
        cx: 0.0,
        cy: 16.0,
        cz: -2.5,
        w: 10.0,
        h: 16.0,
        d: 1.0,
        u: 0.0,
        v: 0.0,
        inflate: 0.0,
        swing: swing_deg.to_radians(),
        cape: true,
        flip_z: true,
    }
}

/// 全身构图参数：衣柜舞台与缩略图共用。
pub struct CapeRender<'a> {
    /// 64×32 RGBA 披风贴图。
    pub pixels: &'a [u8],
    /// 下垂外张角度（Tauri 基础 12° + 动画摆动）。
    pub swing_deg: f32,
}

/// 20×34 体素构图（衣柜舞台/缩略图）；`fill` 为模型占画布比例。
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
    let mut boxes = build_player(slim, false, animation, phase);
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

struct PaintedFace {
    points: [(f32, f32); 4],
    zs: [f32; 4],
    uv: UvRect,
    shade: f32,
    layer: u8,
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

/// 拾取结果：皮肤纹理坐标 + 所在图层。
pub struct PickResult {
    pub x: u32,
    pub y: u32,
    pub layer: u8,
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
    animation: usize,
    phase: f32,
) -> SkinImage {
    render_impl(
        pixels,
        yaw,
        pitch,
        unit,
        slim,
        None,
        Pose { animation, phase },
    )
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

fn render_impl(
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
        build_player(slim, false, pose.animation, pose.phase),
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
fn render_boxes(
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
