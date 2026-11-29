use crate::app::*;
use crate::ui::theme::kit as kit_theme;

impl Shell {
    /// 后退（鼠标侧键 / 返回入口）：按层级逐级退出。
    pub(crate) fn navigate_back(&mut self, cx: &mut Context<Self>) {
        let now = std::time::Instant::now();
        if self
            .last_back
            .is_some_and(|last| now.duration_since(last).as_millis() < 120)
        {
            return;
        }
        self.last_back = Some(now);
        if self
            .theme_editor
            .as_ref()
            .is_some_and(|editor| editor.picker_open)
        {
            self.theme_editor_close_picker(cx);
            return;
        }
        if self.theme_editor.is_some() {
            self.close_theme_editor(cx);
            return;
        }
        if self.theme_delete_target.is_some() {
            self.close_dialog("theme-delete", cx);
            return;
        }
        if self.install.loader_open {
            self.install.loader_open = false;
            self.install.loader_error = None;
            cx.notify();
            return;
        }
        if self.launch.alert.is_some() {
            self.close_launch_alert(cx);
            return;
        }
        if self.community_download.is_some() {
            self.close_community_download(cx);
            return;
        }
        if self.skin.studio.model_dialog_open {
            self.skin.studio.model_dialog_open = false;
            cx.notify();
            return;
        }
        if self.open_select.is_some()
            || self.auto_add_menu.is_some()
            || self.dir_menu_open
            || self.accounts.offline_open
        {
            self.close_all_menus(cx);
            return;
        }
        if self.modpack_choice.is_some() {
            self.cancel_modpack_choice(cx);
            return;
        }
        if self.active == Nav::Download && self.community_detail.is_some() {
            self.community_detail_back(cx);
            return;
        }
        let modal = if self.rename_open {
            Some("rename")
        } else if self.add_open {
            Some("add")
        } else if self.version_rename_open {
            Some("version-rename")
        } else if self.version_delete_target.is_some() {
            Some("version-delete")
        } else if self.instance_batch_delete.is_some() {
            Some("instance-delete")
        } else if self.pending_delete.is_some() {
            Some("delete")
        } else if self.accounts.relay_confirm_open {
            Some("relay")
        } else {
            None
        };
        if let Some(id) = modal {
            self.close_dialog(id, cx);
            return;
        }
        if self.active == Nav::InstanceManage && self.instance_detail {
            self.instance_detail = false;
            self.active = Nav::Launch;
            self.hover_states.clear();
            self.refresh_launch_items_with_details(cx);
            cx.notify();
            return;
        }
        if self.active == Nav::Launch && self.instance_detail {
            self.instance_detail = false;
            self.refresh_launch_items_with_details(cx);
            cx.notify();
            return;
        }
        if self.active != Nav::Launch {
            self.close_all_transient_popups(cx);
            self.active = Nav::Launch;
            cx.notify();
        }
    }

    /// 关闭全部弹出层（点击页面其他位置时调用）。
    pub(crate) fn apply_theme(&mut self, kind: ThemeKind, cx: &mut Context<Self>) {
        self.custom_theme_id = None;
        self.theme_kind = kind;
        self.settings.set_theme(kind);
        self.settings.save();
        let to = *kind.palette(self.effective_theme_mode());
        self.transition_palette(to, cx);
    }

    pub(crate) fn apply_custom_theme(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(theme) = self.settings.custom_theme(id).cloned() else {
            return;
        };
        self.custom_theme_id = Some(id.to_string());
        self.theme_kind = theme.kind();
        self.settings.set_custom_theme(id);
        self.settings.save();
        let to = theme.palette(self.effective_theme_mode());
        self.transition_palette(to, cx);
    }

    pub(crate) fn active_palette(&self, mode: ThemeMode) -> Palette {
        self.settings.theme_palette(mode)
    }

    pub(crate) fn apply_theme_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        self.theme_mode = mode;
        self.settings.set_theme_mode(mode);
        self.settings.save();
        let to = self.active_palette(self.effective_theme_mode());
        self.transition_palette(to, cx);
    }

    fn transition_palette(&mut self, to: Palette, cx: &mut Context<Self>) {
        self.theme_anim = self.theme_anim.wrapping_add(1);
        let generation = self.theme_anim;
        let from = self.palette;

        // 动画开始前先让库控件与当前自绘色一致，避免第一帧跳变。
        kit_theme::sync(&from, self.effective_theme_mode(), cx);

        let mut highlight = (*gpui_kit::component::Theme::global(cx).highlight_theme).clone();
        highlight.style.editor_background = Some(rgba(to.surface_card).into());
        gpui_kit::component::Theme::update(cx, |theme| {
            theme.highlight_theme = std::sync::Arc::new(highlight);
        });

        cx.spawn(async move |this, cx| {
            let start = std::time::Instant::now();
            let duration = motion::SLOW.as_secs_f32();
            loop {
                let progress = (start.elapsed().as_secs_f32() / duration).min(1.0);
                let eased = motion::ease(progress);
                let alive = this.update(cx, |this, cx| {
                    // 快速连点时，旧动画在下一次 tick 自动退出，不覆盖新主题。
                    if this.theme_anim != generation {
                        return false;
                    }
                    this.palette = if progress >= 1.0 {
                        to
                    } else {
                        lerp_palette(&from, &to, eased)
                    };
                    kit_theme::sync(&this.palette, this.effective_theme_mode(), cx);
                    cx.notify();
                    true
                });
                if !matches!(alive, Ok(true)) || progress >= 1.0 {
                    break;
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(16))
                    .await;
            }
        })
        .detach();
    }
}
