use super::*;
use crate::core::platform::dialogs;
use crate::core::skin::{skin3d, skins};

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
    pub(crate) model_pixels: Vec<u8>,
    pub(crate) model_image: Option<Arc<RenderImage>>,
    pub(crate) tab: usize,
    pub(crate) animation: usize,
    pub(crate) items: Vec<skins::SkinItem>,
    pub(crate) selected: Option<usize>,
    pub(crate) thumbnails: Vec<Arc<RenderImage>>,
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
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
    /// 3D 动画相位（弧度）与任务代号；代号变化时旧循环自动退出。
    pub(crate) animation_phase: f32,
    pub(crate) animation_generation: u64,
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
        let paint_preview = render_skin3d(&pixels, 0.52, 0.26, false, 0, 0.0, 12.0);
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
        let items = skins::load_skins();
        let thumbnails: Vec<Arc<RenderImage>> = items
            .iter()
            .map(|item| render_skin_sheet(&skins::skin_pixels(&item.path)))
            .collect();
        let selected = (!items.is_empty()).then_some(0);
        let model_pixels = selected
            .and_then(|index| items.get(index))
            .map(|item| skins::skin_pixels(&item.path))
            .unwrap_or_else(skins::default_pixels);
        let model_image = render_skin3d(&model_pixels, 0.52, 0.26, false, 0, 0.0, 8.0);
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
            model_pixels,
            model_image,
            tab: 0,
            animation: 0,
            items,
            selected,
            thumbnails,
            yaw: 0.52,
            pitch: 0.26,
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
            animation_phase: 0.0,
            animation_generation: 0,
        }
    }
}

impl Shell {
    /// 重建展开图（按当前缩放；透明像素垫棋盘）。
    pub(crate) fn rebuild_flat_image(&mut self) {
        let scale = self.skin.canvas_scale.clamp(2.0, 32.0) as u32;
        let size = 64 * scale;
        let mut rgba = vec![0u8; (size * size * 4) as usize];
        for y in 0..size {
            for x in 0..size {
                let source_x = x / scale;
                let source_y = y / scale;
                let source = ((source_y * 64 + source_x) * 4) as usize;
                let dst = ((y * size + x) * 4) as usize;
                let alpha = self.skin.pixels[source + 3];
                if alpha == 0 {
                    let checker = ((x / (scale * 4)) + (y / (scale * 4))).is_multiple_of(2);
                    // 棋盘跟随主题底色：深色主题用暗灰，浅色主题用浅灰。
                    let base = self.palette.canvas_checker;
                    let base_r = ((base >> 24) & 0xFF) as u8;
                    let base_g = ((base >> 16) & 0xFF) as u8;
                    let base_b = ((base >> 8) & 0xFF) as u8;
                    let delta = if checker { 14u8 } else { 0 };
                    rgba[dst] = base_r.saturating_add(delta);
                    rgba[dst + 1] = base_g.saturating_add(delta);
                    rgba[dst + 2] = base_b.saturating_add(delta);
                    rgba[dst + 3] = 255;
                } else {
                    rgba[dst] = self.skin.pixels[source + 2];
                    rgba[dst + 1] = self.skin.pixels[source + 1];
                    rgba[dst + 2] = self.skin.pixels[source];
                    rgba[dst + 3] = alpha;
                }
            }
        }
        // 网格：每 8 皮肤像素一条、1 图像像素宽、50% 灰蓝（对齐 Tauri 画布网格）。
        if self.skin.show_grid {
            let blend = |value: u8, target: u8| ((value as u32 + target as u32) / 2) as u8;
            for line in (8..64).step_by(8) {
                let coordinate = line * scale;
                for offset in 0..size {
                    let horizontal = ((coordinate * size + offset) * 4) as usize;
                    let vertical = ((offset * size + coordinate) * 4) as usize;
                    for pixel in [horizontal, vertical] {
                        rgba[pixel] = blend(rgba[pixel], 128);
                        rgba[pixel + 1] = blend(rgba[pixel + 1], 138);
                        rgba[pixel + 2] = blend(rgba[pixel + 2], 152);
                    }
                }
            }
        }
        if let Some(buffer) = image::RgbaImage::from_raw(size, size, rgba) {
            self.skin.image = Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])));
        }
    }

    /// 落笔：按工具处理一个皮肤像素坐标。
    pub(crate) fn skin_edit_at(&mut self, x: i32, y: i32, cx: &mut Context<Self>) {
        if x < 0 || y < 0 || x >= 64 || y >= 64 {
            return;
        }
        match self.skin.tool {
            SkinTool::Picker => {
                let offset = ((y * 64 + x) * 4) as usize;
                let pixel = &self.skin.pixels[offset..offset + 4];
                if pixel[3] > 0 {
                    self.skin.color = u32::from_be_bytes([pixel[0], pixel[1], pixel[2], pixel[3]]);
                }
            }
            SkinTool::Fill => {
                let offset = ((y * 64 + x) * 4) as usize;
                let target = [
                    self.skin.pixels[offset],
                    self.skin.pixels[offset + 1],
                    self.skin.pixels[offset + 2],
                    self.skin.pixels[offset + 3],
                ];
                let color = to_rgba_parts(self.skin.color);
                if target == color {
                    return;
                }
                let mut stack = vec![(x as usize, y as usize)];
                while let Some((px, py)) = stack.pop() {
                    let offset = (py * 64 + px) * 4;
                    let current = [
                        self.skin.pixels[offset],
                        self.skin.pixels[offset + 1],
                        self.skin.pixels[offset + 2],
                        self.skin.pixels[offset + 3],
                    ];
                    if current != target {
                        continue;
                    }
                    self.skin.pixels[offset..offset + 4].copy_from_slice(&color);
                    if px > 0 {
                        stack.push((px - 1, py));
                    }
                    if px + 1 < 64 {
                        stack.push((px + 1, py));
                    }
                    if py > 0 {
                        stack.push((px, py - 1));
                    }
                    if py + 1 < 64 {
                        stack.push((px, py + 1));
                    }
                }
            }
            SkinTool::Brush | SkinTool::Eraser => {
                let color = if self.skin.tool == SkinTool::Eraser {
                    [0u8, 0, 0, 0]
                } else {
                    let mut color = to_rgba_parts(self.skin.color);
                    color[3] = self.skin.alpha;
                    color
                };
                let size = self.skin.brush_size as i32;
                let start_x = x - size / 2;
                let start_y = y - size / 2;
                for dy in 0..size {
                    for dx in 0..size {
                        let px = start_x + dx;
                        let py = start_y + dy;
                        if px < 0 || py < 0 || px >= 64 || py >= 64 {
                            continue;
                        }
                        let offset = ((py * 64 + px) * 4) as usize;
                        self.skin.pixels[offset..offset + 4].copy_from_slice(&color);
                    }
                }
            }
            SkinTool::Hand => {}
        }
        // 3D 直绘时不必每次重建展开图；切回 2D 时再补。
        if self.skin.edit_mode == SkinEditMode::Flat {
            self.rebuild_flat_image();
        }
        if self.skin.paint_preview_at.elapsed().as_millis() >= 33 {
            self.skin.paint_preview_at = std::time::Instant::now();
            let unit = if self.skin.edit_mode == SkinEditMode::Flat {
                12.0
            } else {
                8.0
            };
            self.skin.paint_preview = render_skin3d(
                &self.skin.pixels,
                self.skin.paint_yaw,
                self.skin.paint_pitch,
                self.skin.slim,
                self.skin.animation,
                self.skin.animation_phase,
                unit,
            );
        }
        cx.notify();
    }

    /// 笔画结束：强制补一次 3D 预览，避免最后一帧被节流丢掉。
    pub(crate) fn finish_skin_painting(&mut self, cx: &mut Context<Self>) {
        if !self.skin.painting {
            return;
        }
        self.skin.painting = false;
        self.skin.stroke_started = false;
        if self.skin.edit_mode == SkinEditMode::Flat {
            self.rebuild_flat_image();
        }
        self.rerender_paint3d();
        cx.notify();
    }

    /// 笔画开始：记录撤销快照并清空重做栈。
    pub(crate) fn begin_skin_stroke(&mut self) {
        if self.skin.stroke_started {
            return;
        }
        self.skin.stroke_started = true;
        self.skin.undo.push(self.skin.pixels.clone());
        if self.skin.undo.len() > 64 {
            self.skin.undo.remove(0);
        }
        self.skin.redo.clear();
    }

    pub(crate) fn undo_skin(&mut self) {
        if let Some(previous) = self.skin.undo.pop() {
            self.skin
                .redo
                .push(std::mem::replace(&mut self.skin.pixels, previous));
            self.rebuild_flat_image();
            self.rerender_skin();
            self.rerender_paint3d();
            self.skin.stroke_started = false;
        }
    }

    pub(crate) fn redo_skin(&mut self) {
        if let Some(next) = self.skin.redo.pop() {
            self.skin
                .undo
                .push(std::mem::replace(&mut self.skin.pixels, next));
            self.rebuild_flat_image();
            self.rerender_skin();
            self.rerender_paint3d();
            self.skin.stroke_started = false;
        }
    }

    pub(crate) fn import_skin_editor(&mut self, cx: &mut Context<Self>) {
        let Some(path) = dialogs::pick_file() else {
            return;
        };
        self.skin.pixels = skins::skin_pixels(&path);
        self.skin.undo.clear();
        self.skin.redo.clear();
        self.skin.stroke_started = false;
        self.rebuild_flat_image();
        self.rerender_skin();
        self.rerender_paint3d();
        self.push_sys_log(t!("tools.skinpainter.imported").to_string());
        cx.notify();
    }

    pub(crate) fn export_skin_editor(&mut self, cx: &mut Context<Self>) {
        let Some(path) = dialogs::save_file("custom-skin.png") else {
            return;
        };
        let Some(buffer) = image::RgbaImage::from_raw(64, 64, self.skin.pixels.clone()) else {
            return;
        };
        match buffer.save(&path) {
            Ok(()) => {
                self.push_sys_log(
                    t!(
                        "tools.skinpainter.exported",
                        path = path.display().to_string()
                    )
                    .to_string(),
                );
            }
            Err(error) => {
                self.push_sys_log(
                    t!("tools.skinpainter.exportFailed", error = error.to_string()).to_string(),
                );
            }
        }
        cx.notify();
    }

    /// 打开皮肤衣柜：加载本地皮肤并渲染首帧。
    pub(crate) fn open_skins(&mut self, cx: &mut Context<Self>) {
        self.active = Nav::Skins;
        self.skin.items = skins::load_skins();
        let mut thumbnails = Vec::new();
        for item in &self.skin.items {
            let pixels = skins::skin_pixels(&item.path);
            thumbnails.push(render_skin_sheet(&pixels));
        }
        self.skin.thumbnails = thumbnails;
        if let Some(index) = self
            .skin
            .selected
            .filter(|index| *index < self.skin.items.len())
        {
            let path = self.skin.items[index].path.clone();
            self.skin.model_pixels = skins::skin_pixels(&path);
        } else if let Some(first) = self.skin.items.first() {
            self.skin.selected = Some(0);
            self.skin.model_pixels = skins::skin_pixels(&first.path);
        } else {
            self.skin.selected = None;
            self.skin.model_pixels = skins::default_pixels();
        }
        self.rerender_skin();
        cx.notify();
    }

    /// 重新渲染 3D 预览（旋转/换皮肤后调用）。
    pub(crate) fn rerender_skin(&mut self) {
        self.skin.model_image = render_skin3d(
            &self.skin.model_pixels,
            self.skin.yaw,
            self.skin.pitch,
            false,
            0,
            0.0,
            8.0,
        );
    }

    pub(crate) fn select_skin(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(item) = self.skin.items.get(index) {
            self.skin.selected = Some(index);
            self.skin.model_pixels = skins::skin_pixels(&item.path);
            self.rerender_skin();
            cx.notify();
        }
    }

    pub(crate) fn import_skin(&mut self, cx: &mut Context<Self>) {
        let picked = skins::import_skin();
        let Some(item) = picked else {
            return;
        };
        self.skin.items = skins::load_skins();
        self.skin.thumbnails = self
            .skin
            .items
            .iter()
            .map(|item| render_skin_sheet(&skins::skin_pixels(&item.path)))
            .collect();
        if let Some(index) = self
            .skin
            .items
            .iter()
            .position(|entry| entry.path == item.path)
        {
            self.skin.selected = Some(index);
            self.skin.model_pixels = skins::skin_pixels(&item.path);
            self.rerender_skin();
        }
        self.push_sys_log(t!("skin.imported", name = item.name).to_string());
        cx.notify();
    }

    pub(crate) fn delete_skin(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(item) = self.skin.items.get(index).cloned() else {
            return;
        };
        skins::delete_skin(&item);
        self.skin.items = skins::load_skins();
        self.skin.thumbnails = self
            .skin
            .items
            .iter()
            .map(|entry| render_skin_sheet(&skins::skin_pixels(&entry.path)))
            .collect();
        if self.skin.items.is_empty() {
            self.skin.selected = None;
            self.skin.model_pixels = skins::default_pixels();
        } else {
            let index = self
                .skin
                .selected
                .unwrap_or(0)
                .min(self.skin.items.len() - 1);
            self.skin.selected = Some(index);
            self.skin.model_pixels = skins::skin_pixels(&self.skin.items[index].path);
        }
        self.rerender_skin();
        cx.notify();
    }

    /// 切换 3D 动画并启动帧循环；animation 0 表示停止。
    pub(crate) fn set_skin_animation(&mut self, animation: usize, cx: &mut Context<Self>) {
        self.skin.animation = animation;
        self.skin.animation_generation = self.skin.animation_generation.wrapping_add(1);
        let generation = self.skin.animation_generation;
        self.rerender_paint3d();
        cx.notify();
        if animation == 0 {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(33))
                    .await;
                let alive = this.update(cx, |this, cx| {
                    if this.skin.animation_generation != generation || this.skin.animation == 0 {
                        return false;
                    }
                    this.skin.animation_phase =
                        (this.skin.animation_phase + 0.3) % std::f32::consts::TAU;
                    this.rerender_paint3d();
                    cx.notify();
                    true
                });
                if !matches!(alive, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// 3D 模式重渲染（旋转/模型切换后）。
    pub(crate) fn rerender_paint3d(&mut self) {
        // 拖动/绘制期间降采样，松手后再用完整分辨率补一帧。
        // 动画时用 8× 保证流畅；旋转/平移与静止保持 12× 清晰。
        let unit = if self.skin.animation != 0 { 8.0 } else { 12.0 };
        self.skin.paint_preview = render_skin3d(
            &self.skin.pixels,
            self.skin.paint_yaw,
            self.skin.paint_pitch,
            self.skin.slim,
            self.skin.animation,
            self.skin.animation_phase,
            unit,
        );
    }

    /// 打开调色器前从当前颜色同步 HSV，避免外部取色后手柄跳回旧位置。
    pub(crate) fn sync_paint_hsv(&mut self) {
        let color = self.skin.color;
        self.skin.paint_hsv = rgb_to_hsv(
            ((color >> 24) & 0xFF) as u8,
            ((color >> 16) & 0xFF) as u8,
            ((color >> 8) & 0xFF) as u8,
        );
    }

    /// 调色器拖动：按区域把屏幕坐标写回 HSV / alpha。
    pub(crate) fn paint_picker_apply(
        &mut self,
        part: PaintPickerPart,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let normalized = |bounds: Bounds<Pixels>| -> Option<(f32, f32)> {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            if width <= 0.0 || height <= 0.0 {
                // 弹层刚挂载时 bounds 可能还是零；此时绝不能把颜色钳到左上角。
                return None;
            }
            let origin_x = f32::from(bounds.origin.x);
            let origin_y = f32::from(bounds.origin.y);
            let x = f32::from(position.x);
            let y = f32::from(position.y);
            // 兼容三种坐标来源：窗口逻辑坐标、高 DPI 下的物理 bounds、以及部分
            // 平台把事件位置转成元素局部坐标的情况。命中哪一种就用哪一种。
            let scale = window.scale_factor();
            let candidates = [
                (origin_x, origin_y, width, height),
                (
                    origin_x / scale,
                    origin_y / scale,
                    width / scale,
                    height / scale,
                ),
                (0.0, 0.0, width, height),
            ];
            let (ox, oy, w, h) = candidates
                .iter()
                .copied()
                .find(|(ox, oy, w, h)| x >= *ox && x <= *ox + *w && y >= *oy && y <= *oy + *h)
                .unwrap_or(candidates[0]);
            Some((
                ((x - ox) / w).clamp(0.0, 1.0),
                ((y - oy) / h).clamp(0.0, 1.0),
            ))
        };
        match part {
            PaintPickerPart::Sv => {
                let Some((x, y)) = normalized(self.skin.paint_sv_bounds.get()) else {
                    return;
                };
                self.skin.paint_hsv.1 = x;
                self.skin.paint_hsv.2 = 1.0 - y;
            }
            PaintPickerPart::Hue => {
                let Some((x, _)) = normalized(self.skin.paint_hue_bounds.get()) else {
                    return;
                };
                self.skin.paint_hsv.0 = x;
            }
            PaintPickerPart::Alpha => {
                let Some((x, _)) = normalized(self.skin.paint_alpha_bounds.get()) else {
                    return;
                };
                self.skin.alpha = (x * 255.0).round().clamp(0.0, 255.0) as u8;
                let alpha = self.skin.alpha;
                self.skin
                    .alpha_slider
                    .update(cx, |state, cx| state.set_value(alpha as f32, window, cx));
            }
        }
        let (r, g, b) = hsv_to_rgb(
            self.skin.paint_hsv.0,
            self.skin.paint_hsv.1,
            self.skin.paint_hsv.2,
        );
        self.skin.color = (u32::from(r) << 24) | (u32::from(g) << 16) | (u32::from(b) << 8) | 0xFF;
        cx.notify();
    }

    /// 3D 直绘拾取：屏幕坐标 → 皮肤像素（按所选图层过滤）。
    pub(crate) fn pick_paint3d(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let bounds = self.skin.paint_bounds.get();
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        if width <= 0.0 || height <= 0.0 {
            return false;
        }
        // 渲染分辨率 160x288（20x36 体素 × unit 8），按 contain + 预览缩放换算。
        let zoom = self.skin.paint_zoom.max(0.1);
        let display_w = 160.0 * (width / 160.0).min(height / 288.0) * zoom;
        let display_h = 288.0 * (width / 160.0).min(height / 288.0) * zoom;
        let origin_x = f32::from(bounds.origin.x) + (width - display_w) / 2.0;
        let origin_y = f32::from(bounds.origin.y) + (height - display_h) / 2.0;
        let x = f32::from(position.x);
        let y = f32::from(position.y);
        let scale = window.scale_factor();
        let candidates = [
            (origin_x, origin_y, display_w, display_h),
            (
                origin_x / scale,
                origin_y / scale,
                display_w / scale,
                display_h / scale,
            ),
            (
                (width - display_w) / 2.0,
                (height - display_h) / 2.0,
                display_w,
                display_h,
            ),
        ];
        let Some((ox, oy, dw, _dh)) = candidates
            .iter()
            .copied()
            .find(|(ox, oy, dw, dh)| x >= *ox && x <= *ox + *dw && y >= *oy && y <= *oy + *dh)
        else {
            return false;
        };
        let unit = dw / 160.0;
        let local_x = (x - ox) / unit;
        let local_y = (y - oy) / unit;
        if local_x < 0.0 || local_y < 0.0 || local_x >= 160.0 || local_y >= 288.0 {
            return false;
        }
        let Some(pick) = skin3d::pick_skin(
            &self.skin.pixels,
            self.skin.paint_yaw,
            self.skin.paint_pitch,
            8.0,
            self.skin.slim,
            skin3d::PickSpec {
                screen: (local_x, local_y),
                layer: self.skin.layer as u8,
                pose: skin3d::Pose {
                    animation: self.skin.animation,
                    phase: self.skin.animation_phase,
                },
            },
        ) else {
            return false;
        };
        if pick.layer as usize != self.skin.layer {
            return false;
        }
        if !self.skin.painting {
            self.begin_skin_stroke();
            self.skin.painting = true;
        }
        self.skin_edit_at(pick.x as i32, pick.y as i32, cx);
        true
    }
}
