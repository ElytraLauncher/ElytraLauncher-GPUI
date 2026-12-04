use super::*;

impl Shell {
    pub(crate) fn import_skin_editor(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            this.update(cx, |this, cx| this.apply_skin_import(path, cx))
                .ok();
        })
        .detach();
    }

    fn apply_skin_import(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.skin.pixels = skins::skin_pixels(&path);
        self.skin.undo.clear();
        self.skin.redo.clear();
        self.skin.stroke_started = false;
        self.rebuild_flat_image();
        self.rerender_paint3d();
        let message = t!("tools.skinpainter.imported").to_string();
        self.push_sys_log(message.clone());
        self.show_toast(message, cx);
        cx.notify();
    }

    pub(crate) fn export_skin_editor(&mut self, cx: &mut Context<Self>) {
        let directory = export_directory();
        let rx = cx.prompt_for_new_path(&directory, Some("custom-skin.png"));
        let pixels = self.skin.pixels.clone();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                this.save_skin_export(png_export_path(path), pixels, cx)
            })
            .ok();
        })
        .detach();
    }

    fn save_skin_export(&mut self, path: PathBuf, pixels: Vec<u8>, cx: &mut Context<Self>) {
        let Some(buffer) = image::RgbaImage::from_raw(64, 64, pixels) else {
            return;
        };
        match buffer.save(&path) {
            Ok(()) => {
                let message = t!(
                    "tools.skinpainter.exported",
                    path = path.display().to_string()
                )
                .to_string();
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
            Err(error) => {
                let message =
                    t!("tools.skinpainter.exportFailed", error = error.to_string()).to_string();
                self.push_sys_log(message.clone());
                self.show_toast(message, cx);
            }
        }
        cx.notify();
    }
}
