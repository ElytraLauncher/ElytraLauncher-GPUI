use super::*;

impl Shell {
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
                    let base = self.theme.palette.canvas_checker;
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
        if self.skin.paint_preview_at.elapsed().as_millis() >= 16 {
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
                skin3d::Pose {
                    animation: self.skin.animation,
                    phase: self.skin.animation_phase,
                    hidden: self.skin.paint_hidden_parts,
                },
                unit,
            );
        }
        cx.notify();
    }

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
            self.rerender_paint3d();
            self.skin.stroke_started = false;
        }
    }
}
