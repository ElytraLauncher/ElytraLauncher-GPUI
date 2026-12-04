use elytra_domain::game::modpack::{ModpackRequest, ModpackTarget, PackInspection};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::ui::components::dialog;
use crate::ui::ds::button::{ButtonTone, button as ui_button};
use crate::ui::theme::*;

/// 本地整合包与既有实例匹配的原因。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModpackMatchKind {
    Source,
    Name,
    Identity,
}

/// 等待用户选择“更新现有实例”还是“新建实例”。
pub(crate) struct ModpackChoice {
    pub request: ModpackRequest,
    pub title: String,
    pub inspection: PackInspection,
    pub existing: String,
    pub matched: ModpackMatchKind,
}

/// 导入本地整合包到指定游戏目录：异步文件对话框，避免阻塞 GPUI 主线程；取消不改变当前目录。
impl Shell {
    pub(crate) fn resolve_modpack_choice(&mut self, update: bool, cx: &mut Context<Self>) {
        if self.modpack_choice.is_none() || self.window.dialog_closing.is_some() {
            return;
        }
        self.window.dialog_closing = Some("modpack-choice");
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.window.dialog_closing != Some("modpack-choice") {
                    return;
                }
                this.window.dialog_closing = None;
                let Some(mut choice) = this.modpack_choice.take() else {
                    cx.notify();
                    return;
                };
                let (target, scope) = if update {
                    if choice.matched == ModpackMatchKind::Source {
                        // 同源复用走 Auto，让领域按标记把实例名更新到新包名。
                        (ModpackTarget::Auto, choice.inspection.display_name.clone())
                    } else {
                        (
                            ModpackTarget::Existing {
                                dir_name: choice.existing.clone(),
                            },
                            choice.existing.clone(),
                        )
                    }
                } else {
                    (ModpackTarget::New, choice.inspection.display_name.clone())
                };
                choice.request.target = target;
                this.launch_modpack_install(choice.request, choice.title, Some(scope), cx);
            })
            .ok();
        })
        .detach();
    }

    /// 取消选择：同样先播放收起动画。
    pub(crate) fn cancel_modpack_choice(&mut self, cx: &mut Context<Self>) {
        if self.modpack_choice.is_none() || self.window.dialog_closing.is_some() {
            return;
        }
        self.window.dialog_closing = Some("modpack-choice");
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(160))
                .await;
            this.update(cx, |this, cx| {
                if this.window.dialog_closing == Some("modpack-choice") {
                    this.window.dialog_closing = None;
                    this.modpack_choice = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// 已存在匹配实例时让用户选择更新或新建。
    pub(crate) fn modpack_choice_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(choice) = self.modpack_choice.as_ref() else {
            return div().into_any_element();
        };
        let palette = &self.theme.palette;
        let loader = choice
            .inspection
            .loader
            .as_ref()
            .map(|loader| format!("{} {}", loader.kind.display_name(), loader.version))
            .or_else(|| choice.inspection.optifine.clone())
            .unwrap_or_else(|| "Vanilla".to_string());
        let reason = match choice.matched {
            ModpackMatchKind::Source => t!("download.modpackChoice.reasonSource").to_string(),
            ModpackMatchKind::Name => t!("download.modpackChoice.reasonName").to_string(),
            ModpackMatchKind::Identity => t!("download.modpackChoice.reasonIdentity").to_string(),
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(
                div()
                    .text_size(px(font::SM))
                    .line_height(relative(1.5))
                    .text_color(rgba(palette.text_primary))
                    .child(
                        t!(
                            "download.modpackChoice.summary",
                            pack = choice.inspection.display_name.clone(),
                            mc = choice.inspection.mc_version.clone(),
                            loader = loader,
                            existing = choice.existing.clone()
                        )
                        .to_string(),
                    ),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .line_height(relative(1.5))
                    .text_color(rgba(palette.text_tertiary))
                    .child(reason),
            )
            .child(
                div()
                    .text_size(px(font::XS))
                    .line_height(relative(1.5))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("download.modpackChoice.hint").to_string()),
            )
            .into_any_element();
        let footer = vec![
            dialog::cancel_button(
                t!("download.modpackChoice.cancel").to_string(),
                palette,
                cx.listener(|this, _, _, cx| {
                    this.cancel_modpack_choice(cx);
                }),
            ),
            ui_button("modpack-choice-new", ButtonTone::Secondary, false, cx)
                .child(t!("download.modpackChoice.new").to_string())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.resolve_modpack_choice(false, cx);
                }))
                .into_any_element(),
            dialog::confirm_button(
                t!("download.modpackChoice.update").to_string(),
                palette,
                cx.listener(|this, _, _, cx| {
                    this.resolve_modpack_choice(true, cx);
                }),
            ),
        ];
        dialog::overlay(
            "modpack-choice",
            self.window.dialog_closing == Some("modpack-choice"),
            dialog::DialogSpec {
                title: t!("download.modpackChoice.title").to_string().into(),
                body,
                footer,
            },
            window,
            palette,
            cx.listener(|this, _, _, cx| {
                this.cancel_modpack_choice(cx);
            }),
        )
    }
}
