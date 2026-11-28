use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use rust_i18n::t;
use std::time::Duration;

use crate::app::Shell;
use crate::app::launch::{LaunchPhase, StepStatus};
use crate::ui::components::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::components::dialog::{self, DialogSpec};
use crate::ui::motion::HoverConfig;
use crate::ui::theme::*;

mod account;

impl Shell {
    pub(crate) fn launch_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let progress = self.launch.phase != LaunchPhase::Idle;
        let left_body: AnyElement = if progress {
            self.launch_progress(cx).into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(spacing::N16))
                .flex_1()
                .child(self.account_card(cx))
                .child(self.launch_area(cx))
                .into_any_element()
        };
        let transition_key = if progress {
            "launch-left-progress"
        } else {
            "launch-left-idle"
        };
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("launch-sidebar")
                    .w(px(size::WINDOW_W * size::LAUNCH_SIDEBAR_RATIO))
                    .min_w(px(size::LAUNCH_SIDEBAR_MIN_W))
                    .max_w(px(size::LAUNCH_SIDEBAR_MAX_W))
                    .h_full()
                    .flex()
                    .flex_col()
                    .overflow_y_scrollbar()
                    .bg(rgba(self.palette.surface_card))
                    .rounded_bl(self.window_corners.bottom_left)
                    .border_r_1()
                    .border_color(rgba(self.palette.border_default))
                    .px(px(spacing::N24))
                    .py(px(spacing::N20))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            if this.accounts.offline_open {
                                this.close_offline(cx);
                            }
                            window.blur(cx);
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .child(left_body)
                            .with_animation(
                                SharedString::from(transition_key),
                                Animation::new(motion::NORMAL).with_easing(motion::ease),
                                |el, delta| el.opacity(delta),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .bg(rgba(self.palette.surface_page))
                    .rounded_br(self.window_corners.bottom_right)
                    .p(px(spacing::N16))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            if this.accounts.offline_open {
                                this.close_offline(cx);
                            }
                            window.blur(cx);
                            cx.notify();
                        }),
                    )
                    .child(self.version_detail_card(cx)),
            )
            .into_any_element()
    }

    /// 启动进度面板：标题 + 火箭动画 + 四步状态 + 底部取消（窗口出现后停留片刻）。
    fn launch_progress(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let phase = self.launch.phase;
        let done = phase == LaunchPhase::Done;
        let version = self
            .launch
            .running_version
            .clone()
            .or_else(|| {
                self.selected
                    .and_then(|index| self.versions.get(index))
                    .map(|version| version.id.clone())
            })
            .unwrap_or_default();
        let steps: Vec<AnyElement> = self
            .launch
            .steps
            .iter()
            .enumerate()
            .map(|(index, step)| {
                let (color, weight) = match step.status {
                    StepStatus::Running => (self.palette.brand, FontWeight::MEDIUM),
                    StepStatus::Done => (self.palette.text_secondary, FontWeight::NORMAL),
                    StepStatus::Pending => (self.palette.text_tertiary, FontWeight::NORMAL),
                };
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N12))
                    .child(self.launch_step_dot(index, step.status))
                    .child(
                        div()
                            .text_size(px(font::BASE))
                            .font_weight(weight)
                            .text_color(rgba(color))
                            .child(t!(step.key).to_string()),
                    )
                    .into_any_element()
            })
            .collect();

        let mut main = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(22.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(font::XXL))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(self.palette.text_primary))
                            .child(t!("launch.progress.title").to_string()),
                    )
                    .child(
                        div()
                            .mt(px(spacing::N4))
                            .max_w_full()
                            .truncate()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_tertiary))
                            .child(version),
                    ),
            )
            .child(self.launch_hero(done))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N14))
                    .px(px(spacing::N20))
                    .children(steps),
            );
        if done {
            main = main.child(
                div()
                    .text_size(px(font::BASE))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgba(self.palette.success))
                    .child(t!("launch.progress.done").to_string()),
            );
        }

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .pt(px(spacing::N16))
            .px(px(spacing::N8))
            .child(main)
            .child(if phase == LaunchPhase::Running {
                self.hoverable(
                    "launch-cancel",
                    HoverConfig::new()
                        .bg(self.palette.surface_card, self.palette.danger_bg)
                        .border(self.palette.border_strong, self.palette.danger)
                        .fg(self.palette.text_secondary, self.palette.danger)
                        .radius(radius::MD),
                    cx,
                )
                .flex()
                .items_center()
                .justify_center()
                .gap(px(spacing::N6))
                .w_full()
                .py(px(spacing::N9))
                .mt(px(spacing::N12))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(self.palette.border_strong))
                .bg(rgba(self.palette.surface_card))
                .text_size(px(font::BASE))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.cancel_launch(cx)))
                .child(Icon::new(IconName::X).size(px(size::ICON_SM)))
                .child(t!("launch.progress.cancel").to_string())
                .into_any_element()
            } else {
                div().into_any_element()
            })
    }

    /// 火箭上浮 + 尾焰脉冲；窗口出现后停机。
    fn launch_hero(&self, done: bool) -> AnyElement {
        let rocket = div()
            .child(
                Icon::new(IconName::Rocket)
                    .size(px(34.0))
                    .rotate(radians(-std::f32::consts::FRAC_PI_4)),
            )
            .into_any_element();
        let rocket = if done {
            div()
                .mt(px(-6.0))
                .opacity(0.55)
                .child(rocket)
                .into_any_element()
        } else {
            div()
                .with_animation(
                    "launch-rocket-lift",
                    Animation::new(Duration::from_millis(1900))
                        .repeat()
                        .with_easing(motion::ease),
                    |el, delta| {
                        let up = 1.0 - (2.0 * delta - 1.0).abs();
                        el.mt(px(3.0 - 9.0 * up))
                    },
                )
                .child(rocket)
                .into_any_element()
        };
        let exhaust = if done {
            div().into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(spacing::N3))
                .child(self.exhaust_bar(0, 14.0, 0.0))
                .child(self.exhaust_bar(1, 11.0, 0.14 / 1.15))
                .child(self.exhaust_bar(2, 8.0, 0.28 / 1.15))
                .into_any_element()
        };
        div()
            .h(px(92.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(spacing::N7))
            .text_color(rgba(self.palette.brand))
            .child(rocket)
            .child(exhaust)
            .into_any_element()
    }

    fn exhaust_bar(&self, index: usize, width: f32, offset: f32) -> AnyElement {
        div()
            .h(px(3.0))
            .w(px(width))
            .rounded(px(2.0))
            .bg(rgba(self.palette.brand))
            .with_animation(
                SharedString::from(format!("launch-exhaust-{index}")),
                Animation::new(Duration::from_millis(1150)).repeat_synced(),
                move |bar, delta| {
                    let phase = (delta + offset).fract();
                    let (opacity, scale) = if phase < 0.45 {
                        let value = phase / 0.45;
                        (0.12 + 0.88 * value, 0.7 + 0.3 * value)
                    } else {
                        let value = (phase - 0.45) / 0.55;
                        (1.0 - 0.92 * value, 1.0 - 0.45 * value)
                    };
                    bar.opacity(opacity).w(px(width * scale))
                },
            )
            .into_any_element()
    }

    fn launch_step_dot(&self, index: usize, status: StepStatus) -> AnyElement {
        let container = div()
            .size(px(16.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center();
        match status {
            StepStatus::Done => container
                .text_color(rgba(self.palette.success))
                .child(Icon::new(IconName::Check).size(px(13.0)))
                .into_any_element(),
            StepStatus::Running => container
                .child(
                    div()
                        .size(px(6.0))
                        .rounded_full()
                        .bg(rgba(self.palette.brand))
                        .with_animation(
                            SharedString::from(format!("launch-step-pulse-{index}")),
                            Animation::new(Duration::from_millis(1400))
                                .repeat()
                                .with_easing(motion::ease),
                            |dot, delta| {
                                let wave = 1.0 - (2.0 * delta - 1.0).abs();
                                dot.opacity(1.0 - 0.55 * wave)
                            },
                        ),
                )
                .into_any_element(),
            StepStatus::Pending => container
                .child(
                    div()
                        .size(px(6.0))
                        .rounded_full()
                        .bg(rgba(self.palette.text_tertiary)),
                )
                .into_any_element(),
        }
    }

    /// 启动失败/崩溃弹窗：结论 + 可滚动细节 + 动作（复制、修复、打开目录等）。
    pub(crate) fn launch_alert_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(alert) = self.launch.alert.clone() else {
            return div().into_any_element();
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(
                div()
                    .text_size(px(font::BASE))
                    .line_height(relative(font::LH_NORMAL))
                    .text_color(rgba(self.palette.text_secondary))
                    .child(alert.summary.clone()),
            )
            .children((!alert.detail.is_empty()).then(|| {
                div()
                    .max_h(px(240.0))
                    .overflow_y_scrollbar()
                    .p(px(spacing::N10))
                    .rounded(px(radius::MD))
                    .bg(rgba(self.palette.surface_page))
                    .border_1()
                    .border_color(rgba(self.palette.border_default))
                    .text_size(px(font::XS))
                    .line_height(relative(font::LH_NORMAL))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(alert.detail.clone())
            }))
            .into_any_element();

        let mut footer: Vec<AnyElement> = Vec::new();
        footer.push(
            action_button(
                self,
                "launch-alert-close",
                None,
                t!("common.action.close").to_string(),
                ButtonTone::Secondary,
                ButtonSize::Sm,
                false,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.close_launch_alert(cx)))
            .into_any_element(),
        );
        if !alert.copy.is_empty() {
            let copy = alert.copy.clone();
            footer.push(
                action_button(
                    self,
                    "launch-alert-copy",
                    None,
                    t!("common.action.copy").to_string(),
                    ButtonTone::Secondary,
                    ButtonSize::Sm,
                    false,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(copy.clone()));
                    this.push_sys_log(t!("common.action.copied").to_string());
                    this.show_toast(t!("common.action.copied").to_string(), cx);
                    this.close_launch_alert(cx);
                    cx.notify();
                }))
                .into_any_element(),
            );
        }
        for (index, spec) in alert.actions.iter().enumerate() {
            let action = spec.action.clone();
            let listener = cx.listener(move |this, _, _, cx| {
                this.close_launch_alert(cx);
                this.run_launch_alert_action(action.clone(), cx);
            });
            footer.push(
                action_button(
                    self,
                    SharedString::from(format!("launch-alert-action-{index}")),
                    None,
                    spec.label.clone(),
                    if spec.primary {
                        ButtonTone::Primary
                    } else {
                        ButtonTone::Secondary
                    },
                    ButtonSize::Sm,
                    false,
                    cx,
                )
                .on_click(listener)
                .into_any_element(),
            );
        }

        dialog::overlay(
            "launch-alert",
            false,
            DialogSpec {
                title: alert.title.into(),
                body,
                footer,
            },
            window,
            &self.palette,
            cx.listener(|this, _, _, cx| this.close_launch_alert(cx)),
        )
    }
}
