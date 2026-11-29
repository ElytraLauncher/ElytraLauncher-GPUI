use crate::app::*;

impl Shell {
    /// 收起对话框：先播放收起动画，160ms 后清理打开状态。
    pub(crate) fn close_dialog(&mut self, id: &'static str, cx: &mut Context<Self>) {
        if self.dialog_closing.is_some() {
            return;
        }
        let open = match id {
            "rename" => self.rename_open,
            "add" => self.add_open,
            "version-rename" => self.version_rename_open,
            "version-delete" => self.version_delete_target.is_some(),
            "instance-delete" => self.instance_batch_delete.is_some(),
            "delete" => self.pending_delete.is_some(),
            "theme-delete" => self.theme_delete_target.is_some(),
            "relay" => self.accounts.relay_confirm_open,
            "quit" => self.close_confirm_open,
            _ => false,
        };
        if !open {
            return;
        }
        self.dialog_closing = Some(id);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.dialog_closing == Some(id) {
                    match id {
                        "rename" => this.rename_open = false,
                        "add" => this.add_open = false,
                        "version-rename" => this.version_rename_open = false,
                        "version-delete" => this.version_delete_target = None,
                        "instance-delete" => this.instance_batch_delete = None,
                        "delete" => this.pending_delete = None,
                        "theme-delete" => this.theme_delete_target = None,
                        "relay" => this.accounts.relay_confirm_open = false,
                        "quit" => this.close_confirm_open = false,
                        _ => {}
                    }
                    this.dialog_closing = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起实例列表与下载细分面板（带收起动画，160ms 后移除）。
    pub(crate) fn close_instance_list(&mut self, cx: &mut Context<Self>) {
        if !self.instance_expanded {
            return;
        }
        self.instance_expanded = false;
        self.instance_closing = true;
        self.popup_closed(PopupId::InstanceList);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.instance_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起下载设置的细分面板（带收起动画）。
    pub(crate) fn close_dl_detail(&mut self, cx: &mut Context<Self>) {
        if !self.dl_detail_open {
            return;
        }
        self.dl_detail_open = false;
        self.dl_detail_closing = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.dl_detail_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起目录菜单（带收起动画，160ms 后移除）。
    pub(crate) fn close_dir_menu(&mut self, cx: &mut Context<Self>) {
        if !self.dir_menu_open {
            return;
        }
        self.dir_menu_open = false;
        self.dir_menu_closing = true;
        self.popup_closed(PopupId::DirMenu);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.dir_menu_closing = false;
                if !this.dir_menu_open {
                    this.dir_menu_target = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起离线账号弹层（带收起动画，160ms 后移除）。
    pub(crate) fn close_offline(&mut self, cx: &mut Context<Self>) {
        if !self.accounts.offline_open {
            return;
        }
        self.accounts.offline_open = false;
        self.accounts.offline_closing = true;
        self.popup_closed(PopupId::OfflineAccount);
        self.chevron_key += 1;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.accounts.offline_closing = false;
                this.accounts.offline_focused = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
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

    /// 收起物品搜索浮层（带收起动画）。
    pub(crate) fn close_give_items(&mut self, cx: &mut Context<Self>) {
        if !self.tools.give_item_open {
            return;
        }
        self.tools.give_item_open = false;
        self.tools.give_item_closing = true;
        self.popup_closed(PopupId::GiveItemPicker);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.tools.give_item_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起实体搜索浮层（带收起动画）。
    pub(crate) fn close_entity_list(&mut self, cx: &mut Context<Self>) {
        if !self.tools.entity_open {
            return;
        }
        self.tools.entity_open = false;
        self.tools.entity_closing = true;
        self.popup_closed(PopupId::EntityPicker);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                this.tools.entity_closing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 收起下拉：先标记 closing 播放收起动画，160ms 后真正移除。
    pub(crate) fn close_select(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.open_select.take() else {
            return;
        };
        self.select_closing = Some(id.clone());
        self.open_select = None;
        self.popup_closed(PopupId::Select(id.clone()));
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.select_closing.as_ref() == Some(&id) {
                    this.select_closing = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 点击触发器：已展开则收起，否则打开。
    pub(crate) fn toggle_select(&mut self, id: SharedString, cx: &mut Context<Self>) {
        if self.open_select.as_ref() == Some(&id) {
            self.close_select(cx);
            return;
        }
        if !self.open_popup(PopupId::Select(id.clone()), cx) {
            return;
        }
        self.select_closing = None;
        self.open_select = Some(id);
        cx.notify();
    }

    /// 收起自动任务添加菜单（同收起动画）。
    pub(crate) fn close_auto_menu(&mut self, cx: &mut Context<Self>) {
        let Some(phase) = self.auto_add_menu.take() else {
            return;
        };
        self.auto_menu_closing = Some(phase);
        self.popup_closed(PopupId::AutoMenu);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.auto_menu_closing == Some(phase) {
                    this.auto_menu_closing = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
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
