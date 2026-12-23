//! UI 根入口：窗口内容、页面切换与顶层对话框挂载。
//!
//! 应用状态定义在 `crate::app::shell`；页面实现在 `crate::ui::pages`。

use gpui_kit::*;

use crate::app::{Escape, Nav, NavigateBack, Shell};
use crate::platform::window_state::window_corner_radii;
use crate::ui::components::toast::toast_stack;
use crate::ui::ds::transition;
use crate::ui::theme::*;

impl Shell {
    pub(crate) fn content(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        for image in self
            .maps
            .release_hidden(self.active, self.tools.tab, self.tools.prev)
        {
            cx.drop_image(image, None);
        }
        let page = match self.active {
            Nav::Launch => self.launch_page(window, cx),
            Nav::Download => self.download_page(window, cx),
            Nav::Tasks => self.tasks_page(cx),
            Nav::Settings if self.theme.editor.is_some() => self.custom_theme_page(cx),
            Nav::Settings => self.settings_page(cx),
            Nav::Tools => self.tools_page(cx),
            Nav::InstanceManage => self.instance_page(window, cx),
            Nav::Skins => self.skins_page(cx),
        };
        // 详情页/子页与列表页共用同一个 Nav，用视图层级补进动画 key，
        // 让进入和退出详情同样播放切换过渡。
        let view = if self.theme.editor.is_some() {
            3
        } else if self.community.detail.is_some() {
            1
        } else if self.instance.detail {
            2
        } else {
            0
        };
        let page = transition::switch_in(
            SharedString::from(format!("page-{}-{view}", self.active as u8)),
            div()
                .flex()
                .flex_1()
                .w_full()
                .min_w(px(0.))
                .min_h_0()
                .child(page),
        );
        div()
            .relative()
            .flex()
            .flex_1()
            .w_full()
            .min_w(px(0.))
            .min_h_0()
            .child(page)
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.theme.window_corners = window_corner_radii(window, px(radius::LG));
        self.viewport_width = f32::from(window.viewport_size().width);
        let weak = cx.entity().downgrade();
        let back_listener = canvas(
            |_, _, _| {},
            move |_, _, window, _cx| {
                let weak_mouse = weak.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, _window, cx| {
                    if phase == DispatchPhase::Capture
                        && event.button == MouseButton::Navigate(NavigationDirection::Back)
                    {
                        let _ = weak_mouse.update(cx, |this, cx| this.navigate_back(cx));
                    }
                });
                let weak_action = weak.clone();
                window.on_action(
                    std::any::TypeId::of::<Escape>(),
                    move |_action, phase, _window, cx| {
                        if phase == DispatchPhase::Bubble {
                            let _ = weak_action.update(cx, |this, cx| this.navigate_back(cx));
                        }
                    },
                );
                // 兼容鼠标驱动把侧键映射为快捷键（Alt+Left）的情况。
                let weak_action = weak.clone();
                window.on_action(
                    std::any::TypeId::of::<NavigateBack>(),
                    move |_action, phase, _window, cx| {
                        if phase == DispatchPhase::Bubble {
                            let _ = weak_action.update(cx, |this, cx| this.navigate_back(cx));
                        }
                    },
                );
            },
        );
        div()
            .flex()
            .flex_col()
            .size_full()
            .track_focus(&self.window.focus_handle)
            .font_family(ui_font_family())
            .bg(rgba(self.theme.palette.surface_page))
            .rounded_tl(self.theme.window_corners.top_left)
            .rounded_tr(self.theme.window_corners.top_right)
            .rounded_bl(self.theme.window_corners.bottom_left)
            .rounded_br(self.theme.window_corners.bottom_right)
            .overflow_hidden()
            .text_color(rgba(self.theme.palette.text_secondary))
            .capture_any_mouse_down(|_, window, cx| {
                window.blur(cx);
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .child(back_listener.size_full()),
            )
            .child(self.titlebar(window, cx))
            .child(self.content(window, cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.start_online_close(cx);
                }),
            )
            .capture_any_mouse_down(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                if event.button == MouseButton::Navigate(NavigationDirection::Back) {
                    this.navigate_back(cx);
                }
            }))
            .child(if self.instance.rename_open {
                self.rename_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.instance.add_open {
                self.add_dir_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.instance.version_rename_open {
                self.version_rename_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.instance.version_delete_target.is_some() {
                self.version_delete_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.instance.batch_delete.is_some() {
                self.instance_delete_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.instance.pending_delete.is_some() {
                self.delete_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.window.close_confirm_open {
                self.quit_confirm_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.accounts.relay_confirm_open {
                self.relay_confirm_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.install.loader_open {
                self.install_loader_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(self.modpack_choice_dialog(window, cx))
            .child(if self.launch.alert.is_some() {
                self.launch_alert_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(if self.skin.studio.model_dialog_open {
                self.studio_model_dialog(window, cx)
            } else {
                div().into_any_element()
            })
            .child(self.community_download_dialog(cx))
            .child(self.update_download_dialog(window, cx))
            .child(self.theme_delete_dialog(window, cx))
            .child(toast_stack(self, cx))
    }
}
