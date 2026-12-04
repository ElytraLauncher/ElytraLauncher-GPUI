#[derive(Clone, Copy, Debug)]
pub(super) struct V3 {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) z: f32,
}

impl V3 {
    pub(super) fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// 一个立方体：中心 + 尺寸 + UV 原点（左上角）+ 第二层膨胀。
#[derive(Clone, Copy)]
pub(super) struct VoxelBox {
    pub(super) cx: f32,
    pub(super) cy: f32,
    pub(super) cz: f32,
    pub(super) w: f32,
    pub(super) h: f32,
    pub(super) d: f32,
    pub(super) u: f32,
    pub(super) v: f32,
    pub(super) inflate: f32,
    /// 绕 X 轴摆动弧度(四肢动画),枢轴在盒子顶部中心。
    pub(super) swing: f32,
    /// 披风面：采样独立 64×32 贴图，不参与皮肤像素拾取。
    pub(super) cape: bool,
    /// 披风的图案面朝 -z，需要交换前后 UV。
    pub(super) flip_z: bool,
}

/// UV 矩形（左上角 + 宽高，皮肤像素）。
pub(super) type UvRect = (f32, f32, f32, f32);

#[derive(Clone, Copy)]
pub(super) struct FaceDef {
    pub(super) normal: V3,
    pub(super) uv: UvRect,
    /// 左下、右下、右上、左上（从面外看）。
    pub(super) corners: [V3; 4],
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

pub(super) fn corners_for(axis: u8, sign: f32, hw: f32, hh: f32, hd: f32) -> [V3; 4] {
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
pub(super) fn faces_of(b: &VoxelBox) -> [FaceDef; 6] {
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
pub(super) fn build_player(
    slim: bool,
    legacy: bool,
    animation: usize,
    phase: f32,
    hidden: u8,
) -> Vec<VoxelBox> {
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
    let parts = [1u8, 1, 2, 2, 4, 4, 8, 8, 16, 16, 32, 32];
    boxes
        .into_iter()
        .zip(parts)
        .filter_map(|(part_box, part)| (hidden & part == 0).then_some(part_box))
        .collect()
}

/// 头像专用模型：只保留头部本体与帽子层（Tauri `buildHead` 等价）。
pub(super) fn build_head() -> Vec<VoxelBox> {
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
pub(super) fn build_cape(swing_deg: f32) -> VoxelBox {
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
