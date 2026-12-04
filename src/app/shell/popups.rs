//! 临时浮层的统一所有权：同一窗口、同一页面最多一个。
//!
//! Modal 对话框不在此层；页面折叠区、tab、tooltip 也不参与互斥。

use crate::app::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PopupId {
    ColorPicker(AuxColorTarget),
    SkinPalette,
    InstanceList,
}

#[derive(Default)]
pub(crate) struct PopupState {
    pub(crate) active: Option<PopupId>,
    pub(crate) closing: Option<PopupId>,
    pub(crate) generation: u64,
}

/// 锚点浮层的四向定位：优先右/下，空间不足时翻转并限制在容器内。
pub(crate) fn place_popup(
    anchor: Bounds<Pixels>,
    container: Bounds<Pixels>,
    popup: Size<Pixels>,
    margin: f32,
) -> Point<Pixels> {
    let win_w = f32::from(container.size.width);
    let win_h = f32::from(container.size.height);
    let popup_w = f32::from(popup.width);
    let popup_h = f32::from(popup.height);
    let anchor_left = f32::from(anchor.origin.x) - f32::from(container.origin.x);
    let anchor_top = f32::from(anchor.origin.y) - f32::from(container.origin.y);
    let anchor_right = anchor_left + f32::from(anchor.size.width);
    let anchor_bottom = anchor_top + f32::from(anchor.size.height);
    let left_space = anchor_left;
    let right_space = win_w - anchor_right;
    let top_space = anchor_top;
    let bottom_space = win_h - anchor_bottom;
    let open_right = right_space >= popup_w || right_space >= left_space;
    let open_down = bottom_space >= popup_h || bottom_space >= top_space;
    let mut x = if open_right {
        anchor_left
    } else {
        anchor_right - popup_w
    };
    let mut y = if open_down {
        anchor_bottom + 6.0
    } else {
        anchor_top - popup_h - 6.0
    };
    if win_w > popup_w + margin * 2.0 {
        x = x.clamp(margin, win_w - popup_w - margin);
    }
    if win_h > popup_h + margin * 2.0 {
        y = y.clamp(margin, win_h - popup_h - margin);
    }
    point(px(x), px(y))
}

impl Shell {
    pub(crate) fn popup_is_open(&self, id: &PopupId) -> bool {
        self.popup.active.as_ref() == Some(id)
    }

    fn popup_modal_active(&self) -> bool {
        self.instance.rename_open
            || self.instance.add_open
            || self.instance.version_rename_open
            || self.instance.version_delete_target.is_some()
            || self.instance.batch_delete.is_some()
            || self.instance.pending_delete.is_some()
            || self.accounts.relay_confirm_open
            || self.install.loader_open
            || self.community.download.is_some()
            || self.update.download.open
            || self.modpack_choice.is_some()
            || self.window.dialog_closing.is_some()
    }

    /// 打开临时浮层；已有其它浮层会先走各自的收起动画。
    pub(crate) fn open_popup(&mut self, id: PopupId, cx: &mut Context<Self>) -> bool {
        if self.popup_modal_active() || self.popup.active.as_ref() == Some(&id) {
            return false;
        }
        self.close_all_transient_popups(cx);
        self.popup.generation = self.popup.generation.wrapping_add(1);
        self.popup.active = Some(id);
        cx.notify();
        true
    }

    /// 某个具体浮层关闭时调用；只有当前 active 匹配才释放所有权。
    pub(crate) fn popup_closed(&mut self, id: PopupId) {
        if self.popup.active.as_ref() == Some(&id) {
            self.popup.active = None;
            self.popup.closing = Some(id);
            self.popup.generation = self.popup.generation.wrapping_add(1);
        }
    }

    /// 关闭所有临时浮层；Modal、页面折叠区、tab 不在此列。
    pub(crate) fn close_all_transient_popups(&mut self, cx: &mut Context<Self>) {
        self.close_other_transient_popups(cx);
        self.close_dir_menu(cx);
    }

    /// 关闭目录菜单之外的临时浮层，供菜单自身打开时使用，避免自关闭。
    pub(crate) fn close_other_transient_popups(&mut self, cx: &mut Context<Self>) {
        self.popup.active = None;
        self.close_aux_color_picker(cx);
        self.close_skin_palette(cx);
        self.close_offline(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::place_popup;
    use gpui_kit::{Bounds, Pixels, point, px, size};

    fn bounds(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(w), px(h)),
        }
    }

    #[test]
    fn popup_prefers_right_and_down() {
        let p = place_popup(
            bounds(100.0, 100.0, 40.0, 20.0),
            bounds(0.0, 0.0, 1000.0, 800.0),
            size(px(252.0), px(320.0)),
            8.0,
        );
        assert_eq!(f32::from(p.x), 100.0);
        assert_eq!(f32::from(p.y), 126.0);
    }

    #[test]
    fn popup_flips_left_and_up() {
        let p = place_popup(
            bounds(900.0, 700.0, 40.0, 20.0),
            bounds(0.0, 0.0, 1000.0, 800.0),
            size(px(252.0), px(320.0)),
            8.0,
        );
        assert_eq!(f32::from(p.x), 688.0);
        assert_eq!(f32::from(p.y), 374.0);
    }

    #[test]
    fn popup_is_clamped_inside_container() {
        let p = place_popup(
            bounds(1.0, 1.0, 10.0, 10.0),
            bounds(0.0, 0.0, 300.0, 400.0),
            size(px(252.0), px(320.0)),
            8.0,
        );
        assert_eq!(f32::from(p.x), 8.0);
        assert_eq!(f32::from(p.y), 17.0);
    }
}
