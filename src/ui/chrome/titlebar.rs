use crate::app::settings::update::UpdateState;
use crate::app::{Nav, Shell};
use crate::ui::components::nav::nav_alert_dot;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::surface::Surface;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;
use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

/// 标题栏坐在品牌色背景上，前景固定为白色系，不随正文色在明暗主题间翻转。
const CHROME_FG: u32 = 0xFFFFFFFF;
const CHROME_FG_DIM: u32 = 0xFFFFFFB3;
const CHROME_HOVER: u32 = 0xFFFFFF24;
const CHROME_ACTIVE: u32 = 0xFFFFFF38;

impl Shell {
    pub(crate) fn titlebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let community_detail = self.active == Nav::Download && self.community_detail.is_some();
        let theme_page = self.active == Nav::Settings && self.theme_editor.is_some();
        let detail = self.active.is_detail() || community_detail || theme_page;
        let detail_title = if theme_page {
            let editing = self
                .theme_editor
                .as_ref()
                .is_some_and(|editor| editor.editing);
            if editing {
                t!("settings.appearance.editor.editTitle").to_string()
            } else {
                t!("settings.appearance.editor.newTitle").to_string()
            }
        } else if community_detail {
            self.community_detail_title()
                .unwrap_or_else(|| t!("nav.download").to_string())
        } else if self.active == Nav::InstanceManage && self.instance_detail {
            t!("launch.instanceSettings").to_string()
        } else {
            self.active.label()
        };
        let left: AnyElement = if detail {
            self.hoverable(
                "titlebar-back",
                HoverConfig::new()
                    .bg(color::TRANSPARENT, CHROME_HOVER)
                    .radius(radius::SM),
                cx,
            )
            .flex()
            .items_center()
            .gap(px(spacing::N6))
            .px(px(spacing::N10))
            .py(px(spacing::N4))
            .text_color(rgba(CHROME_FG_DIM))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| {
                if theme_page {
                    this.navigate_back(cx);
                } else if community_detail {
                    this.community_detail_back(cx);
                } else {
                    this.active = Nav::Launch;
                    this.instance_detail = false;
                    this.hover_states.clear();
                    this.refresh_launch_items();
                    cx.notify();
                }
            }))
            .child(Icon::new(IconName::ArrowLeft).size(px(size::ICON_XL)))
            .child(
                Text::new(detail_title)
                    .size(TextSize::Md)
                    .weight(FontWeight::MEDIUM)
                    .text_color(rgba(CHROME_FG_DIM))
                    .max_w(px(420.))
                    .truncate(),
            )
            .into_any_element()
        } else {
            Surface::card()
                .flex()
                .items_center()
                .px(px(spacing::N10))
                .h(px(size::LOGO_H))
                .rounded(px(radius::SM))
                .border_color(rgba(color::TRANSPARENT))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N6))
                        .child(
                            Icon::new(IconName::Feather)
                                .size(px(size::LOGO_ICON))
                                .text_color(rgba(Tone::Brand.color(cx))),
                        )
                        .child(
                            Text::new("Elytra")
                                .tone(TextTone::Brand)
                                .text_size(px(font::XXL))
                                .weight(FontWeight::BOLD),
                        ),
                )
                .into_any_element()
        };

        let dark = self.effective_theme_mode() == ThemeMode::Dark;
        let brand = Tone::Brand.color(cx);
        // 标题栏以品牌色为底，暗色主题向左压暗、亮色主题向右提亮，保留原有的渐变层次。
        let (titlebar_from, titlebar_to) = if dark {
            (lerp_color(brand, 0x000000FF, 0.20), brand)
        } else {
            (brand, lerp_color(brand, 0xFFFFFFFF, 0.28))
        };
        div()
            .flex()
            .items_center()
            .h(px(size::TITLEBAR))
            .px(px(spacing::N12))
            .gap(px(spacing::N16))
            .rounded_tl(self.window_corners.top_left)
            .rounded_tr(self.window_corners.top_right)
            .bg(linear_gradient(
                135.0,
                LinearColorStop {
                    color: rgba(titlebar_from).into(),
                    percentage: 0.0,
                },
                LinearColorStop {
                    color: rgba(titlebar_to).into(),
                    percentage: 1.0,
                },
            ))
            .shadow_sm()
            .opacity(if window.is_window_active() { 1.0 } else { 0.82 })
            .window_control_area(WindowControlArea::Drag)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            // 两侧等权占位，导航的视觉中心才是窗口中心，而不是“除去 logo 和按钮后的剩余空间”中心。
            .child(div().flex().flex_1().min_w(px(0.)).items_center().child(
                div().child(left).with_animation(
                    SharedString::from(if detail {
                        "titlebar-detail"
                    } else {
                        "titlebar-main"
                    }),
                    Animation::new(motion::NORMAL).with_easing(motion::ease),
                    |el, delta| el.opacity(delta),
                ),
            ))
            .child(if detail {
                div().flex_none().into_any_element()
            } else {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .gap(px(spacing::N4))
                    .children(Nav::all().map(|nav| self.nav_item(nav, self.active == nav, cx)))
                    .into_any_element()
            })
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.))
                    .items_center()
                    .justify_end()
                    .gap(px(spacing::N4))
                    .child(self.window_button(IconName::Minus, false, cx))
                    .child(self.maximize_button(window, cx))
                    .child(self.window_button(IconName::X, true, cx)),
            )
    }

    pub(crate) fn nav_item(&self, nav: Nav, active: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let active_tasks = if nav == Nav::Tasks {
            self.install
                .tasks
                .iter()
                .filter(|task| {
                    let done = task.done.load(std::sync::atomic::Ordering::Relaxed);
                    let paused = task.paused.load(std::sync::atomic::Ordering::Relaxed);
                    let canceled = task.cancel.load(std::sync::atomic::Ordering::Relaxed);
                    let failed = task.error.lock().ok().is_some_and(|error| error.is_some());
                    !done && !paused && !canceled && !failed
                })
                .count()
        } else {
            0
        };
        self.hoverable(
            SharedString::from(format!("nav-{}", nav as u8)),
            HoverConfig::new()
                .bg(
                    if active {
                        CHROME_ACTIVE
                    } else {
                        color::TRANSPARENT
                    },
                    CHROME_HOVER,
                )
                .fg(if active { CHROME_FG } else { CHROME_FG_DIM }, CHROME_FG)
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .justify_center()
        .gap(px(spacing::N6))
        .min_w(px(nav.min_width()))
        .px(px(spacing::N14))
        .py(px(spacing::N6))
        .rounded(px(radius::SM))
        .cursor_pointer()
        .text_size(px(font::BASE))
        .font_weight(FontWeight::MEDIUM)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _, _, cx| {
            this.close_all_transient_popups(cx);
            this.active = nav;
            // 顶部导航永远进入页面本身；实例设置只能从版本详情进入。
            if nav == Nav::InstanceManage || nav == Nav::Launch {
                this.instance_detail = false;
                this.hover_states.clear();
            }
            if nav == Nav::Download
                && this.install.vanilla_versions.is_empty()
                && !this.install.vanilla_loading
                && this.install.vanilla_error.is_none()
            {
                this.load_vanilla_list(cx);
            }
            cx.notify();
        }))
        .child(Icon::new(nav.icon()).size(px(size::ICON_MD)))
        .child({
            let mut label = div().relative().child(nav.label());
            if nav == Nav::Settings && self.update_state == UpdateState::Available {
                label = label.child(nav_alert_dot(self));
            }
            label
        })
        .child(if active_tasks > 0 {
            Surface::card()
                .flex()
                .items_center()
                .justify_center()
                .min_w(px(16.))
                .h(px(16.))
                .px(px(spacing::N4))
                .rounded(px(radius::MD))
                .border_color(rgba(color::TRANSPARENT))
                .child(
                    Text::new(active_tasks.to_string())
                        .tone(TextTone::Brand)
                        .size(TextSize::Xs)
                        .weight(FontWeight::BOLD),
                )
                .into_any_element()
        } else {
            div().into_any_element()
        })
    }

    pub(crate) fn window_button(
        &self,
        icon: IconName,
        close: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.hoverable(
            if close { "win-close" } else { "win-min" },
            HoverConfig::new()
                .bg(
                    color::TRANSPARENT,
                    if close { CHROME_ACTIVE } else { CHROME_HOVER },
                )
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .justify_center()
        .size(px(size::WINDOW_CONTROL))
        .rounded(px(radius::SM))
        .cursor_pointer()
        .text_size(px(font::BASE))
        .text_color(rgba(CHROME_FG_DIM))
        .tip(if close {
            t!("common.tooltip.close")
        } else {
            t!("common.tooltip.minimize")
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _, window, cx| {
            if close {
                this.request_close(window, cx);
            } else {
                window.minimize_window();
            }
        }))
        .child(Icon::new(icon).size(px(size::ICON_XS)))
    }

    fn maximize_button(&self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let icon = if window.is_maximized() {
            IconName::Copy
        } else {
            IconName::Square
        };
        self.hoverable(
            "win-max",
            HoverConfig::new()
                .bg(color::TRANSPARENT, CHROME_HOVER)
                .radius(radius::SM),
            cx,
        )
        .flex()
        .items_center()
        .justify_center()
        .size(px(size::WINDOW_CONTROL))
        .rounded(px(radius::SM))
        .cursor_pointer()
        .text_color(rgba(CHROME_FG_DIM))
        .tip(if window.is_maximized() {
            t!("common.tooltip.restore")
        } else {
            t!("common.tooltip.maximize")
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(|_, _, window, cx| {
            window.zoom_window();
            cx.notify();
        }))
        .child(Icon::new(icon).size(px(size::ICON_XS)))
    }
}
