use crate::app::*;

impl Shell {
    /// 收起对话框：先播放收起动画，160ms 后清理打开状态。
    pub(crate) fn close_dialog(&mut self, id: &'static str, cx: &mut Context<Self>) {
        if self.window.dialog_closing.is_some() {
            return;
        }
        let open = match id {
            "rename" => self.instance.rename_open,
            "add" => self.instance.add_open,
            "version-rename" => self.instance.version_rename_open,
            "version-delete" => self.instance.version_delete_target.is_some(),
            "instance-delete" => self.instance.batch_delete.is_some(),
            "delete" => self.instance.pending_delete.is_some(),
            "theme-delete" => self.theme.delete_target.is_some(),
            "relay" => self.accounts.relay_confirm_open,
            "quit" => self.window.close_confirm_open,
            _ => false,
        };
        if !open {
            return;
        }
        self.window.dialog_closing = Some(id);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.window.dialog_closing == Some(id) {
                    match id {
                        "rename" => this.instance.rename_open = false,
                        "add" => this.instance.add_open = false,
                        "version-rename" => this.instance.version_rename_open = false,
                        "version-delete" => this.instance.version_delete_target = None,
                        "instance-delete" => this.instance.batch_delete = None,
                        "delete" => this.instance.pending_delete = None,
                        "theme-delete" => this.theme.delete_target = None,
                        "relay" => this.accounts.relay_confirm_open = false,
                        "quit" => this.window.close_confirm_open = false,
                        _ => {}
                    }
                    this.window.dialog_closing = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起实例列表与下载细分面板（带收起动画，160ms 后移除）。
    pub(crate) fn close_instance_list(&mut self, cx: &mut Context<Self>) {
        if !self.instance.expanded {
            return;
        }
        self.instance.expanded = false;
        self.instance.closing = true;
        self.popup_closed(PopupId::InstanceList);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.instance.closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起下载设置的细分面板（带收起动画）。
    pub(crate) fn close_dl_detail(&mut self, cx: &mut Context<Self>) {
        if !self.download.detail_open {
            return;
        }
        self.download.detail_open = false;
        self.download.detail_closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.download.detail_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起目录菜单。
    pub(crate) fn close_dir_menu(&mut self, cx: &mut Context<Self>) {
        if !self.instance.dir_menu_open {
            return;
        }
        self.instance.dir_menu_open = false;
        self.instance.dir_menu_target = None;
        cx.notify();
    }

    /// 收起离线账号弹层。
    pub(crate) fn close_offline(&mut self, cx: &mut Context<Self>) {
        if !self.accounts.offline_open {
            return;
        }
        self.accounts.offline_open = false;
        self.theme.chevron_key += 1;
        self.accounts.offline_focused = false;
        cx.notify();
    }

    /// 收起皮肤绘画器的 HSV 色板。
    pub(crate) fn close_skin_palette(&mut self, cx: &mut Context<Self>) {
        let was_open = self.tools.paint_palette_open || self.skin.paint_picker_drag.is_some();
        self.tools.paint_palette_open = false;
        self.skin.paint_picker_drag = None;
        self.popup_closed(PopupId::SkinPalette);
        if was_open {
            cx.notify();
        }
    }

    /// 启动当前实例（离线账号 + 本地已装配版本）。
    pub(crate) fn close_all_menus(&mut self, cx: &mut Context<Self>) {
        self.close_all_transient_popups(cx);
        self.close_account_menus(cx);
    }

    pub(crate) fn start_online_close(&mut self, cx: &mut Context<Self>) {
        if !self.accounts.online_expanded || self.accounts.online_closing {
            return;
        }
        self.accounts.online_closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.accounts.online_expanded = false;
                this.accounts.online_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
