use super::*;
use crate::ui::skin::image::{build_skin_image, render_skin3d};
use crate::ui::skin::{skin3d, skins};
use crate::ui::texture::to_rgba_parts;

pub(crate) mod io;
pub(crate) mod paint;
pub(crate) mod picker;
pub(crate) mod preview3d;
pub(crate) mod studio;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SkinTool {
    Brush,
    Eraser,
    Fill,
    Picker,
    Hand,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SkinEditMode {
    Flat,
    Model,
}

/// 自绘调色器的拖动区域。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaintPickerPart {
    Sv,
    Hue,
    Alpha,
}

/// 皮肤编辑器与 3D 预览状态。
pub(crate) struct SkinState {
    pub(crate) pixels: Vec<u8>,
    pub(crate) color: u32,
    pub(crate) undo: Vec<Vec<u8>>,
    pub(crate) image: Option<Arc<RenderImage>>,
    pub(crate) bounds: Rc<std::cell::Cell<Bounds<Pixels>>>,
    pub(crate) tool: SkinTool,
    pub(crate) brush_size: usize,
    pub(crate) canvas_scale: f32,
    /// 初次进入/点“适应窗口”后按画布实际尺寸自动取整缩放。
    pub(crate) auto_fit: bool,
    pub(crate) edit_mode: SkinEditMode,
    pub(crate) redo: Vec<Vec<u8>>,
    pub(crate) painting: bool,
    pub(crate) stroke_started: bool,
    pub(crate) last_render: std::time::Instant,
    pub(crate) paint_preview: Option<Arc<RenderImage>>,
    pub(crate) paint_preview_at: std::time::Instant,
    pub(crate) animation: usize,
    pub(crate) preview_drag: Option<(f32, f32)>,
    pub(crate) slim: bool,
    pub(crate) layer: usize,
    pub(crate) alpha: u8,
    pub(crate) show_grid: bool,
    pub(crate) show_regions: bool,
    pub(crate) alpha_slider: Entity<SliderState>,
    pub(crate) paint_bounds: Rc<std::cell::Cell<Bounds<Pixels>>>,
    pub(crate) paint_yaw: f32,
    pub(crate) paint_pitch: f32,
    /// 3D 预览平移量（逻辑像素，作用在预览图层上）。
    pub(crate) paint_pan: (f32, f32),
    pub(crate) paint_zoom: f32,
    pub(crate) paint_pan_drag: Option<(f32, f32)>,
    /// 自绘调色器：HSV 主状态、三个区域的屏幕 bounds 与当前拖动区域。
    pub(crate) paint_hsv: (f32, f32, f32),
    pub(crate) paint_sv_bounds: Rc<std::cell::Cell<Bounds<Pixels>>>,
    pub(crate) paint_hue_bounds: Rc<std::cell::Cell<Bounds<Pixels>>>,
    pub(crate) paint_alpha_bounds: Rc<std::cell::Cell<Bounds<Pixels>>>,
    pub(crate) paint_picker_drag: Option<PaintPickerPart>,
    /// 空格临时抓手前使用的工具。
    pub(crate) paint_tool_before_space: Option<SkinTool>,
    /// 3D 预览隐藏的身体部位位掩码。
    pub(crate) paint_hidden_parts: u8,
    /// 3D 动画相位（弧度）与任务代号；代号变化时旧循环自动退出。
    pub(crate) animation_phase: f32,
    pub(crate) animation_generation: u64,
    /// 衣柜（皮肤/披风）页面状态。
    pub(crate) studio: studio::StudioState,
}

/// RGB(0..255) → HSV(0..1)。
fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= f32::EPSILON {
        0.0
    } else if max == r {
        (((g - b) / delta).rem_euclid(6.0)) / 6.0
    } else if max == g {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    let saturation = if max <= f32::EPSILON {
        0.0
    } else {
        delta / max
    };
    (hue.clamp(0.0, 1.0), saturation, max)
}

/// HSV(0..1) → RGB(0..255)。
fn hsv_to_rgb(hue: f32, saturation: f32, value: f32) -> (u8, u8, u8) {
    let hue = hue.rem_euclid(1.0) * 6.0;
    let sector = hue.floor() as i32;
    let fraction = hue - hue.floor();
    let p = value * (1.0 - saturation);
    let q = value * (1.0 - saturation * fraction);
    let t = value * (1.0 - saturation * (1.0 - fraction));
    let (r, g, b) = match sector {
        0 => (value, t, p),
        1 => (q, value, p),
        2 => (p, value, t),
        3 => (p, q, value),
        4 => (t, p, value),
        _ => (value, p, q),
    };
    (
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    )
}

impl SkinState {
    pub(crate) fn new(cx: &mut Context<Shell>) -> Self {
        let pixels = vec![0u8; 64 * 64 * 4];
        let color = 0x2F8F4EFF;
        let paint_hsv = rgb_to_hsv(
            ((color >> 24) & 0xFF) as u8,
            ((color >> 16) & 0xFF) as u8,
            ((color >> 8) & 0xFF) as u8,
        );
        let paint_preview =
            render_skin3d(&pixels, 0.52, 0.26, false, skin3d::Pose::default(), 12.0);
        let image = build_skin_image(&pixels);
        let bounds = Rc::new(std::cell::Cell::new(Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(0.), px(0.)),
        }));
        let alpha_slider = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(255.)
                .step(1.)
                .default_value(255.)
        });
        Self {
            pixels,
            color,
            undo: Vec::new(),
            image,
            bounds,
            tool: SkinTool::Brush,
            brush_size: 1,
            canvas_scale: 6.0,
            auto_fit: true,
            edit_mode: SkinEditMode::Flat,
            redo: Vec::new(),
            painting: false,
            stroke_started: false,
            last_render: std::time::Instant::now(),
            paint_preview,
            paint_preview_at: std::time::Instant::now(),
            animation: 0,
            preview_drag: None,
            slim: false,
            layer: 0,
            alpha: 255,
            show_grid: true,
            show_regions: true,
            alpha_slider,
            paint_bounds: Rc::new(std::cell::Cell::new(Bounds::default())),
            paint_yaw: 0.52,
            paint_pitch: 0.26,
            paint_pan: (0.0, 0.0),
            paint_zoom: 1.0,
            paint_pan_drag: None,
            paint_hsv,
            paint_sv_bounds: Rc::new(std::cell::Cell::new(Bounds::default())),
            paint_hue_bounds: Rc::new(std::cell::Cell::new(Bounds::default())),
            paint_alpha_bounds: Rc::new(std::cell::Cell::new(Bounds::default())),
            paint_picker_drag: None,
            paint_tool_before_space: None,
            paint_hidden_parts: 0,
            animation_phase: 0.0,
            animation_generation: 0,
            studio: studio::StudioState::new(),
        }
    }
}

/// 导出对话框起始目录：优先用户主目录，避免从无写权限的程序目录开始。
fn export_directory() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default()
}

/// 新保存对话框不会自动补扩展名；皮肤导出必须带 `.png`。
fn png_export_path(path: PathBuf) -> PathBuf {
    let is_png = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("png"));
    if is_png {
        path
    } else {
        path.with_extension("png")
    }
}
