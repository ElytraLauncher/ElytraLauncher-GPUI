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
    /// 按位隐藏身体部位（1=头, 2=身, 4=右臂, 8=左臂, 16=右腿, 32=左腿）。
    pub hidden: u8,
}
#[derive(Clone, Copy, Debug)]
pub struct PickSpec {
    pub screen: (f32, f32),
    pub layer: u8,
    pub pose: Pose,
}

/// 全身构图参数：衣柜舞台与缩略图共用。
pub struct CapeRender<'a> {
    /// 64×32 RGBA 披风贴图。
    pub pixels: &'a [u8],
    /// 下垂外张角度（Tauri 基础 12° + 动画摆动）。
    pub swing_deg: f32,
}

/// 20×34 体素构图（衣柜舞台/缩略图）；`fill` 为模型占画布比例。
/// 拾取结果：皮肤纹理坐标 + 所在图层。
pub struct PickResult {
    pub x: u32,
    pub y: u32,
    pub layer: u8,
}
