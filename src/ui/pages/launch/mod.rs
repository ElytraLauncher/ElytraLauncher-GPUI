use crate::ui::ds::button::Button as DsButton;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::surface::{Surface, card_container, page_container};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use gpui_kit::*;
use rust_i18n::t;
use std::time::Duration;

use crate::app::Shell;
use crate::app::launch::{LaunchPhase, StepStatus};
use crate::ui::components::dialog::{self, DialogSpec};
use crate::ui::ds::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::theme::*;

mod account;

const EXHAUST_H: f32 = 3.0;
const EXHAUST_RADIUS: f32 = 2.0;
const ROCKET_MIN_H: f32 = 92.0;
const ALERT_DETAIL_MAX_H: f32 = 240.0;
const HERO_ICON_SIZE: f32 = 34.0;
const STEP_CHECK_SIZE: f32 = 13.0;
const STEP_DOT_SIZE: f32 = 6.0;
const ALERT_SECTION_GAP: f32 = 22.0;
const ROCKET_LANDED_OFFSET: f32 = -6.0;

impl Shell {
    pub(crate) fn launch_page(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let sidebar_w = (f32::from(window.viewport_size().width) * size::LAUNCH_SIDEBAR_RATIO)
            .clamp(size::LAUNCH_SIDEBAR_MIN_W, size::LAUNCH_SIDEBAR_MAX_W);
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
            .w_full()
            .min_w(px(0.))
            .min_h_0()
            .child(
                card_container("launch-sidebar", cx)
                    .w(px(sidebar_w))
                    .flex_none()
                    .h_full()
                    .flex()
                    .flex_col()
                    .overflow_y_scrollbar()
                    .rounded_bl(self.theme.window_corners.bottom_left)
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
                page_container("launch-right", cx)
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .rounded_br(self.theme.window_corners.bottom_right)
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
                let (tone, weight) = match step.status {
                    StepStatus::Running => (TextTone::Brand, FontWeight::MEDIUM),
                    StepStatus::Done => (TextTone::Secondary, FontWeight::NORMAL),
                    StepStatus::Pending => (TextTone::Tertiary, FontWeight::NORMAL),
                };
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N12))
                    .child(self.launch_step_dot(index, step.status, cx))
                    .child(
                        Text::new(t!(step.key).to_string())
                            .tone(tone)
                            .size(TextSize::Base)
                            .weight(weight),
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
            .gap(px(ALERT_SECTION_GAP))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        Text::new(t!("launch.progress.title").to_string())
                            .tone(TextTone::Primary)
                            .size(TextSize::Xxxl)
                            .weight(FontWeight::SEMIBOLD)
                            .text_size(px(font::XXL)),
                    )
                    .child(
                        Text::new(version)
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Sm)
                            .mt(px(spacing::N4))
                            .max_w_full()
                            .truncate(),
                    ),
            )
            .child(self.launch_hero(done, cx))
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
                Text::new(t!("launch.progress.done").to_string())
                    .tone(TextTone::Success)
                    .size(TextSize::Base)
                    .weight(FontWeight::MEDIUM),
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
                DsButton::new("launch-cancel")
                    .secondary()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(spacing::N6))
                    .w_full()
                    .h_auto()
                    .py(px(spacing::N9))
                    .mt(px(spacing::N12))
                    .rounded(px(radius::MD))
                    .text_size(px(font::BASE))
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_launch(cx)))
                    .child(Icon::new(IconName::X).size(px(size::ICON_SM)))
                    .child(t!("launch.progress.cancel").to_string())
                    .into_any_element()
            } else {
                div().into_any_element()
            })
    }

    /// 火箭上浮 + 尾焰脉冲；窗口出现后停机。
    fn launch_hero(&self, done: bool, cx: &App) -> AnyElement {
        let brand = Tone::Brand.color(cx);
        let rocket = div()
            .child(
                Icon::new(IconName::Rocket)
                    .size(px(HERO_ICON_SIZE))
                    .text_color(rgba(brand))
                    .rotate(radians(-std::f32::consts::FRAC_PI_4)),
            )
            .into_any_element();
        let rocket = if done {
            div()
                .mt(px(ROCKET_LANDED_OFFSET))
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
                .child(self.exhaust_bar(0, 14.0, 0.0, cx))
                .child(self.exhaust_bar(1, 11.0, 0.14 / 1.15, cx))
                .child(self.exhaust_bar(2, 8.0, 0.28 / 1.15, cx))
                .into_any_element()
        };
        div()
            .min_h(px(ROCKET_MIN_H))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(spacing::N7))
            .child(rocket)
            .child(exhaust)
            .into_any_element()
    }

    fn exhaust_bar(&self, index: usize, width: f32, offset: f32, cx: &App) -> AnyElement {
        div()
            .h(px(EXHAUST_H))
            .w(px(width))
            .rounded(px(EXHAUST_RADIUS))
            .bg(rgba(Tone::Brand.color(cx)))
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

    fn launch_step_dot(&self, index: usize, status: StepStatus, cx: &App) -> AnyElement {
        let container = div()
            .size(px(size::ICON_MD))
            .flex_none()
            .flex()
            .items_center()
            .justify_center();
        match status {
            StepStatus::Done => container
                .text_color(rgba(Tone::Success.color(cx)))
                .child(Icon::new(IconName::Check).size(px(STEP_CHECK_SIZE)))
                .into_any_element(),
            StepStatus::Running => container
                .child(
                    div()
                        .size(px(STEP_DOT_SIZE))
                        .rounded_full()
                        .bg(rgba(Tone::Brand.color(cx)))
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
                        .size(px(STEP_DOT_SIZE))
                        .rounded_full()
                        .bg(rgba(Tone::Neutral.color(cx))),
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
                Text::new(alert.summary.clone())
                    .tone(TextTone::Secondary)
                    .size(TextSize::Base)
                    .line_height(font::LH_NORMAL)
                    .w_full()
                    .min_w(px(0.))
                    .whitespace_normal(),
            )
            .children((!alert.detail.is_empty()).then(|| {
                div()
                    .max_h(px(ALERT_DETAIL_MAX_H))
                    .overflow_y_scrollbar()
                    .child(
                        Surface::page().w_full().p(px(spacing::N10)).child(
                            Text::new(alert.detail.clone())
                                .tone(TextTone::Tertiary)
                                .size(TextSize::Xs)
                                .line_height(font::LH_NORMAL)
                                .w_full()
                                .min_w(px(0.))
                                .whitespace_normal(),
                        ),
                    )
            }))
            .into_any_element();

        let mut footer: Vec<AnyElement> = Vec::new();
        footer.push(
            action_button(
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
            &self.theme.palette,
            cx.listener(|this, _, _, cx| this.close_launch_alert(cx)),
        )
    }
}
