use super::*;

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
    pub(crate) edit_mode: SkinEditMode,
    pub(crate) redo: Vec<Vec<u8>>,
    pub(crate) painting: bool,
    pub(crate) last_render: std::time::Instant,
    pub(crate) paint_preview: Option<Arc<RenderImage>>,
    pub(crate) paint_preview_at: std::time::Instant,
    pub(crate) model_pixels: Vec<u8>,
    pub(crate) model_image: Option<Arc<RenderImage>>,
    pub(crate) tab: usize,
    pub(crate) animation: usize,
    pub(crate) items: Vec<crate::core::skin::skins::SkinItem>,
    pub(crate) selected: Option<usize>,
    pub(crate) thumbnails: Vec<Arc<RenderImage>>,
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
    pub(crate) preview_drag: Option<(f32, f32)>,
    pub(crate) slim: bool,
    pub(crate) layer: usize,
    pub(crate) alpha: u8,
    pub(crate) show_grid: bool,
    pub(crate) alpha_slider: Entity<SliderState>,
    pub(crate) paint_bounds: Rc<std::cell::Cell<Bounds<Pixels>>>,
    pub(crate) paint_yaw: f32,
    pub(crate) paint_pitch: f32,
}

impl SkinState {
    pub(crate) fn new(cx: &mut Context<Shell>) -> Self {
        let pixels = vec![0u8; 64 * 64 * 4];
        let paint_preview = render_skin3d(&pixels, 0.52, 0.26, false);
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
        let items = crate::core::skin::skins::load_skins();
        let thumbnails: Vec<Arc<RenderImage>> = items
            .iter()
            .map(|item| render_skin_sheet(&crate::core::skin::skins::skin_pixels(&item.path)))
            .collect();
        let selected = (!items.is_empty()).then_some(0);
        let model_pixels = selected
            .and_then(|index| items.get(index))
            .map(|item| crate::core::skin::skins::skin_pixels(&item.path))
            .unwrap_or_else(crate::core::skin::skins::default_pixels);
        let model_image = render_skin3d(&model_pixels, 0.52, 0.26, false);
        Self {
            pixels,
            color: 0x2F8F4EFF,
            undo: Vec::new(),
            image,
            bounds,
            tool: SkinTool::Brush,
            brush_size: 1,
            canvas_scale: 5.0,
            edit_mode: SkinEditMode::Flat,
            redo: Vec::new(),
            painting: false,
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
            alpha_slider,
            paint_bounds: Rc::new(std::cell::Cell::new(Bounds::default())),
            paint_yaw: 0.52,
            paint_pitch: 0.26,
        }
    }
}

impl Shell {
    /// 重建展开图（按当前缩放；透明像素垫棋盘）。
    pub(crate) fn rebuild_flat_image(&mut self) {
        let scale = self.skin.canvas_scale.max(2.0).min(32.0) as u32;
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
                    let checker = ((x / (scale * 4)) + (y / (scale * 4))) % 2 == 0;
                    let tint = if checker { 232u8 } else { 210u8 };
                    rgba[dst] = tint;
                    rgba[dst + 1] = tint;
                    rgba[dst + 2] = tint;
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
                self.begin_skin_stroke();
                let mut stack = vec![(x as usize, y as usize)];
                while let Some((px, py)) = stack.pop() {
                    let offset = ((py * 64 + px) * 4) as usize;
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
        self.rebuild_flat_image();
        self.rerender_skin();
        if self.skin.paint_preview_at.elapsed().as_millis() >= 120 {
            self.skin.paint_preview_at = std::time::Instant::now();
            self.skin.paint_preview = render_skin3d(&self.skin.pixels, 0.0, 0.0, self.skin.slim);
        }
        cx.notify();
    }

    /// 笔画开始：记录撤销快照并清空重做栈。
    pub(crate) fn begin_skin_stroke(&mut self) {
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
        }
    }

    pub(crate) fn redo_skin(&mut self) {
        if let Some(next) = self.skin.redo.pop() {
            self.skin
                .undo
                .push(std::mem::replace(&mut self.skin.pixels, next));
            self.rebuild_flat_image();
            self.rerender_skin();
        }
    }

    pub(crate) fn zoom_flat(&mut self, factor: f32) {
        self.skin.canvas_scale = (self.skin.canvas_scale * factor).clamp(2.0, 32.0);
        self.rebuild_flat_image();
    }

    pub(crate) fn import_skin_editor(&mut self, cx: &mut Context<Self>) {
        let Some(path) = crate::core::platform::dialogs::pick_file() else {
            return;
        };
        self.skin.pixels = crate::core::skin::skins::skin_pixels(&path);
        self.skin.undo.clear();
        self.skin.redo.clear();
        self.rebuild_flat_image();
        self.rerender_skin();
        self.push_sys_log(t!("tools.skinpainter.imported").to_string());
        cx.notify();
    }

    pub(crate) fn export_skin_editor(&mut self, cx: &mut Context<Self>) {
        let Some(path) = crate::core::platform::dialogs::save_file("custom-skin.png") else {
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
        self.skin.items = crate::core::skin::skins::load_skins();
        let mut thumbnails = Vec::new();
        for item in &self.skin.items {
            let pixels = crate::core::skin::skins::skin_pixels(&item.path);
            thumbnails.push(render_skin_sheet(&pixels));
        }
        self.skin.thumbnails = thumbnails;
        if let Some(index) = self
            .skin
            .selected
            .filter(|index| *index < self.skin.items.len())
        {
            let path = self.skin.items[index].path.clone();
            self.skin.model_pixels = crate::core::skin::skins::skin_pixels(&path);
        } else if let Some(first) = self.skin.items.first() {
            self.skin.selected = Some(0);
            self.skin.model_pixels = crate::core::skin::skins::skin_pixels(&first.path);
        } else {
            self.skin.selected = None;
            self.skin.model_pixels = crate::core::skin::skins::default_pixels();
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
        );
    }

    pub(crate) fn select_skin(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(item) = self.skin.items.get(index) {
            self.skin.selected = Some(index);
            self.skin.model_pixels = crate::core::skin::skins::skin_pixels(&item.path);
            self.rerender_skin();
            cx.notify();
        }
    }

    pub(crate) fn import_skin(&mut self, cx: &mut Context<Self>) {
        let picked = crate::core::skin::skins::import_skin();
        let Some(item) = picked else {
            return;
        };
        self.skin.items = crate::core::skin::skins::load_skins();
        self.skin.thumbnails = self
            .skin
            .items
            .iter()
            .map(|item| render_skin_sheet(&crate::core::skin::skins::skin_pixels(&item.path)))
            .collect();
        if let Some(index) = self
            .skin
            .items
            .iter()
            .position(|entry| entry.path == item.path)
        {
            self.skin.selected = Some(index);
            self.skin.model_pixels = crate::core::skin::skins::skin_pixels(&item.path);
            self.rerender_skin();
        }
        self.push_sys_log(t!("skin.imported", name = item.name).to_string());
        cx.notify();
    }

    pub(crate) fn delete_skin(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(item) = self.skin.items.get(index).cloned() else {
            return;
        };
        crate::core::skin::skins::delete_skin(&item);
        self.skin.items = crate::core::skin::skins::load_skins();
        self.skin.thumbnails = self
            .skin
            .items
            .iter()
            .map(|entry| render_skin_sheet(&crate::core::skin::skins::skin_pixels(&entry.path)))
            .collect();
        if self.skin.items.is_empty() {
            self.skin.selected = None;
            self.skin.model_pixels = crate::core::skin::skins::default_pixels();
        } else {
            let index = self
                .skin
                .selected
                .unwrap_or(0)
                .min(self.skin.items.len() - 1);
            self.skin.selected = Some(index);
            self.skin.model_pixels =
                crate::core::skin::skins::skin_pixels(&self.skin.items[index].path);
        }
        self.rerender_skin();
        cx.notify();
    }

    /// 3D 模式重渲染（旋转/模型切换后）。
    pub(crate) fn rerender_paint3d(&mut self) {
        self.skin.paint_preview = render_skin3d(
            &self.skin.pixels,
            self.skin.yaw,
            self.skin.pitch,
            self.skin.slim,
        );
    }

    /// 3D 直绘拾取：屏幕坐标 → 皮肤像素（按所选图层过滤）。
    pub(crate) fn pick_paint3d(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let bounds = self.skin.paint_bounds.get();
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        // 渲染分辨率 160x288（20x36 体素 × unit 8），按 contain 居中换算。
        let scale = (width / 160.0).min(height / 288.0);
        let origin_x = f32::from(bounds.origin.x) + (width - 160.0 * scale) / 2.0;
        let origin_y = f32::from(bounds.origin.y) + (height - 288.0 * scale) / 2.0;
        let local_x = (f32::from(position.x) - origin_x) / scale;
        let local_y = (f32::from(position.y) - origin_y) / scale;
        if local_x < 0.0 || local_y < 0.0 || local_x >= 160.0 || local_y >= 288.0 {
            return;
        }
        let Some(pick) = crate::core::skin::skin3d::pick_skin(
            &self.skin.pixels,
            self.skin.paint_yaw,
            self.skin.paint_pitch,
            8.0,
            self.skin.slim,
            local_x,
            local_y,
        ) else {
            return;
        };
        if pick.layer as usize != self.skin.layer {
            return;
        }
        self.skin_edit_at(pick.x as i32, pick.y as i32, cx);
    }
}
