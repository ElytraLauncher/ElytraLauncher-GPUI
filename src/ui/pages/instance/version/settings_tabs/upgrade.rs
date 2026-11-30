//! 游戏升级：目标 MC / Loader 选择、Mod 兼容性检查与备份/回滚/提交。

use crate::ui::ds::divider::Divider;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::surface::{Surface, selectable_card};
use crate::ui::ds::tag::{Tag, TagTone};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::model::versions::{VersionEntry, loader_title};
use crate::ui::components::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::components::controls;
use crate::ui::components::field::{FieldRow, field_row};
use crate::ui::components::setup_card::{SetupCardSpec, setup_card};
use crate::ui::pages::instance::{loader_icon_path, version_icon_source};
use crate::ui::theme::*;

use std::rc::Rc;

use elytra_domain::game::updates::{UpgradeModReport, UpgradeModStatus};

impl Shell {
    pub(crate) fn settings_upgrade_page(
        &self,
        version: &VersionEntry,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut page = super::page_container();
        if self.instance_upgrade_loading {
            return page
                .child(
                    Text::new(t!("common.status.loading"))
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Sm),
                )
                .into_any_element();
        }
        if let Some(error) = &self.instance_upgrade_error {
            page = page.child(
                Text::new(error.clone())
                    .tone(TextTone::Danger)
                    .size(TextSize::Sm),
            );
        }
        let Some(info) = self.instance_upgrade_info.clone() else {
            return page.into_any_element();
        };
        let pending = info.pending.clone();
        let busy = info.busy || self.instance_upgrade_running;
        let current_loader = if info.loader == "vanilla" {
            t!("settings.version.setup.upgrade.noLoader").to_string()
        } else {
            format!(
                "{} {}",
                loader_title(&info.loader),
                info.loader_version.clone().unwrap_or_default()
            )
        };
        let current_chips = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(spacing::N6))
            .child(info_chip(format!(
                "{} · {}",
                info.mc_version, current_loader
            )))
            .child(info_chip(
                t!(
                    "settings.version.setup.upgrade.modCountShort",
                    count = info.mod_count
                )
                .to_string(),
            ))
            .into_any_element();

        if let Some(pending) = pending.clone() {
            let commit_id = version.id.clone();
            let rollback_id = version.id.clone();
            let commit = action_button(
                self,
                "upgrade-commit",
                None,
                t!("settings.version.setup.upgrade.complete").to_string(),
                ButtonTone::Primary,
                ButtonSize::Sm,
                busy || !pending.install_done,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.commit_pending_upgrade(&commit_id, cx);
            }));
            let rollback = action_button(
                self,
                "upgrade-rollback",
                Some(IconName::RefreshCw),
                t!("settings.version.setup.upgrade.rollback").to_string(),
                ButtonTone::Secondary,
                ButtonSize::Sm,
                busy,
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.rollback_pending_upgrade(&rollback_id, cx);
            }));
            let status = if busy {
                t!("settings.version.setup.upgrade.pendingInProgress").to_string()
            } else if pending.install_done {
                t!("settings.version.setup.upgrade.pendingReady").to_string()
            } else {
                t!("settings.version.setup.upgrade.pendingRollbackOnly").to_string()
            };
            page = page.child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.upgrade.pendingTitle").to_string(),
                    desc: Some(
                        t!(
                            "settings.version.setup.upgrade.pendingTarget",
                            from = pending.from_version.clone(),
                            to = pending_to(&pending)
                        )
                        .to_string(),
                    ),
                    actions: Some(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(spacing::N8))
                            .child(commit)
                            .child(rollback)
                            .into_any_element(),
                    ),
                    flush: false,
                    fill: false,
                    body: Text::new(status)
                        .tone(if pending.install_done {
                            TextTone::Secondary
                        } else {
                            TextTone::Warning
                        })
                        .size(TextSize::Sm)
                        .into_any_element(),
                },
            ));
        }

        let target_mc = self.instance_upgrade_target_mc.clone();
        let target_loader = self.instance_upgrade_target_loader.clone();
        let loader_version = self.instance_upgrade_loader_version.clone();
        let target_meta = self
            .install
            .vanilla_versions
            .iter()
            .filter(|version| version.r#type == "release")
            .find(|version| version.id == target_mc)
            .cloned();
        let same_target = info.mc_version == target_mc
            && info.loader == target_loader
            && (target_loader == "vanilla"
                || info.loader_version.clone().unwrap_or_default() == loader_version);
        let loader_changed = info.loader != target_loader;
        let loader_downgrade = target_loader != "vanilla"
            && info.loader == target_loader
            && info
                .loader_version
                .as_deref()
                .is_some_and(|current| !current.is_empty())
            && !loader_version.is_empty()
            && !version_gte(
                &loader_version,
                info.loader_version.as_deref().unwrap_or(""),
            );
        let loader_supported = target_loader == "vanilla"
            || target_mc.is_empty()
            || loader_min_version(&target_loader).is_none_or(|min| version_gte(&target_mc, min));
        let target_incomplete = target_mc.is_empty()
            || (target_loader != "vanilla" && loader_version.is_empty())
            || self.instance_upgrade_loader_loading
            || target_meta.is_none();
        let report = self.instance_upgrade_report.clone();
        let can_check = !target_incomplete
            && !busy
            && pending.is_none()
            && !self.instance_upgrade_checking
            && loader_supported;
        let can_start = can_check
            && !same_target
            && !self.instance_upgrade_running
            && (info.mod_count == 0 || report.is_some());

        let mc_label = if target_mc.is_empty() {
            t!("settings.version.setup.upgrade.chooseMc").to_string()
        } else {
            target_mc.clone()
        };
        let mc_options: Vec<(String, String)> = self
            .install
            .vanilla_versions
            .iter()
            .filter(|version| version.r#type == "release")
            .map(|version| (version.id.clone(), version.id.clone()))
            .collect();
        let mc_select = controls::select_field(
            self,
            "upgrade-target-mc",
            mc_label,
            mc_options,
            Rc::new(|index, this, cx| {
                if let Some(version) = this.install.vanilla_versions.get(index) {
                    let mc = version.id.clone();
                    this.instance_upgrade_target_mc = mc.clone();
                    this.instance_upgrade_report = None;
                    let loader = this.instance_upgrade_target_loader.clone();
                    this.load_instance_upgrade_loader_versions(&loader, &mc, cx);
                }
                cx.notify();
            }),
            cx,
        );
        let mut loader_tiles = div().flex().items_center().gap(px(spacing::N6));
        for (value, label) in [
            (
                "vanilla",
                t!("settings.version.setup.upgrade.noLoader").to_string(),
            ),
            ("fabric", "Fabric".to_string()),
            ("forge", "Forge".to_string()),
            ("neoforge", "NeoForge".to_string()),
            ("quilt", "Quilt".to_string()),
        ] {
            let active = target_loader == value;
            let tile = selectable_card(format!("upgrade-loader-{value}"), active, cx)
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .px(px(spacing::N10))
                .py(px(spacing::N6))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.instance_upgrade_target_loader == value
                        || this.instance_upgrade_running
                        || this
                            .instance_upgrade_info
                            .as_ref()
                            .is_some_and(|info| info.busy || info.pending.is_some())
                    {
                        return;
                    }
                    this.instance_upgrade_target_loader = value.to_string();
                    this.instance_upgrade_report = None;
                    let mc = this.instance_upgrade_target_mc.clone();
                    this.load_instance_upgrade_loader_versions(value, &mc, cx);
                    cx.notify();
                }))
                .child(img(loader_icon_path(value)).size(px(size::ICON_SM)))
                .child(
                    Text::new(label)
                        .tone(if active {
                            TextTone::Brand
                        } else {
                            TextTone::Secondary
                        })
                        .size(TextSize::Sm),
                );
            loader_tiles = loader_tiles.child(tile);
        }
        let mut target_body = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .child(current_chips)
            .child(Divider::horizontal())
            .child(field_row(
                self,
                FieldRow::new(
                    t!("settings.version.setup.upgrade.targetMc").to_string(),
                    div().w(px(220.)).child(mc_select).into_any_element(),
                )
                .label_width(size::LABEL_W),
            ))
            .child(field_row(
                self,
                FieldRow::new(
                    t!("settings.version.setup.upgrade.targetLoader").to_string(),
                    loader_tiles.into_any_element(),
                )
                .label_width(size::LABEL_W),
            ));
        if target_loader != "vanilla" {
            let label = if self.instance_upgrade_loader_loading {
                t!("settings.loader.fetching").to_string()
            } else if loader_version.is_empty() {
                t!("settings.version.setup.upgrade.chooseLoaderVersion").to_string()
            } else {
                loader_version.clone()
            };
            let options: Vec<(String, String)> = self
                .instance_upgrade_loader_versions
                .iter()
                .enumerate()
                .map(|(index, version)| (index.to_string(), version.clone()))
                .collect();
            let select = controls::select_field(
                self,
                "upgrade-target-loader-version",
                label,
                options,
                Rc::new(|index, this, cx| {
                    if let Some(version) = this.instance_upgrade_loader_versions.get(index) {
                        this.instance_upgrade_loader_version = version.clone();
                        this.instance_upgrade_report = None;
                    }
                    cx.notify();
                }),
                cx,
            );
            target_body = target_body.child(field_row(
                self,
                FieldRow::new(
                    t!("settings.version.setup.upgrade.loaderVersion").to_string(),
                    div().w(px(220.)).child(select).into_any_element(),
                )
                .label_width(size::LABEL_W),
            ));
        }
        let mut status_warning = false;
        let status = if self.install.vanilla_loading {
            Some((
                t!("settings.version.setup.upgrade.manifestLoading").to_string(),
                false,
            ))
        } else if self.install.vanilla_error.is_some() && target_meta.is_none() {
            status_warning = true;
            Some((
                t!("settings.version.setup.upgrade.manifestFailed").to_string(),
                true,
            ))
        } else if self.instance_upgrade_loader_loading {
            Some((
                t!("settings.version.setup.upgrade.loaderLoading").to_string(),
                false,
            ))
        } else if target_loader != "vanilla"
            && !target_mc.is_empty()
            && self.instance_upgrade_loader_versions.is_empty()
        {
            status_warning = true;
            Some((
                t!("settings.version.setup.upgrade.loaderEmpty").to_string(),
                true,
            ))
        } else {
            None
        };
        if let Some((text, warning)) = status {
            target_body = target_body.child(if warning {
                warning_line(text, cx)
            } else {
                muted_line(text)
            });
        }
        if !status_warning {
            let warning = if !loader_supported {
                Some(t!("settings.version.setup.upgrade.loaderUnsupported").to_string())
            } else if same_target {
                Some(t!("settings.version.setup.upgrade.sameTarget").to_string())
            } else if target_meta.is_none() && !target_mc.is_empty() {
                Some(t!("settings.version.setup.upgrade.noTargetUrl").to_string())
            } else if loader_changed {
                Some(t!("settings.version.setup.upgrade.loaderChangedShort").to_string())
            } else if loader_downgrade {
                Some(t!("settings.version.setup.upgrade.loaderDowngradeShort").to_string())
            } else if !info.mc_version.is_empty() && target_mc != info.mc_version {
                Some(t!("settings.version.setup.upgrade.worldsShort").to_string())
            } else if info.loader == "optifine" {
                Some(t!("settings.version.setup.upgrade.optifineHintShort").to_string())
            } else {
                None
            };
            if let Some(warning) = warning {
                target_body = target_body.child(warning_line(warning, cx));
            }
        }
        let loader_summary = if target_loader == "vanilla" {
            t!("settings.version.setup.upgrade.noLoader").to_string()
        } else {
            format!("{} {}", loader_title(&target_loader), loader_version)
        };
        let summary = if target_mc.is_empty() {
            t!("settings.version.setup.upgrade.chooseMc").to_string()
        } else {
            format!("{target_mc} · {loader_summary}")
        };
        let need_check = info.mod_count > 0 && report.is_none();
        let start_id = version.id.clone();
        let start = action_button(
            self,
            "upgrade-start",
            Some(IconName::ArrowUp),
            if self.instance_upgrade_running {
                t!("settings.version.setup.upgrade.starting").to_string()
            } else {
                t!("settings.version.setup.upgrade.start").to_string()
            },
            ButtonTone::Primary,
            ButtonSize::Md,
            !can_start,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.start_instance_upgrade(&start_id, cx);
        }));
        target_body = target_body.child(Divider::horizontal());
        target_body = target_body.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(spacing::N12))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N2))
                        .child(
                            Text::new(summary)
                                .tone(TextTone::Primary)
                                .size(TextSize::Sm)
                                .weight(FontWeight::MEDIUM),
                        )
                        .children(need_check.then(|| {
                            Text::new(t!("settings.version.setup.upgrade.needCheckShort"))
                                .tone(TextTone::Warning)
                                .size(TextSize::Xs)
                        })),
                )
                .child(start),
        );
        let icon_source = version_icon_source(
            &self.game_dir.join("versions").join(&version.id),
            &version.loader,
        );
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(spacing::N16))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        Text::new(t!("settings.version.setup.upgrade.title"))
                            .tone(TextTone::Primary)
                            .size(TextSize::Md)
                            .weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        Text::new(t!("settings.version.setup.upgrade.subtitleShort"))
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Sm)
                            .line_height(font::LH_LOOSE),
                    ),
            )
            .child(
                img(icon_source)
                    .size(px(52.))
                    .flex_none()
                    .rounded(px(radius::MD))
                    .object_fit(ObjectFit::Contain),
            );
        page = page.child(
            Surface::card()
                .w_full()
                .min_w(px(0.))
                .px(px(spacing::N16))
                .py(px(spacing::N14))
                .flex()
                .flex_col()
                .gap(px(spacing::N12))
                .child(header)
                .child(target_body),
        );

        let check_id = version.id.clone();
        let check = action_button(
            self,
            "upgrade-check",
            Some(if report.is_some() {
                IconName::Check
            } else {
                IconName::RefreshCw
            }),
            if self.instance_upgrade_checking {
                t!("settings.version.setup.upgrade.checking").to_string()
            } else if report.is_some() {
                t!("settings.version.setup.upgrade.recheck").to_string()
            } else {
                t!("settings.version.setup.upgrade.check").to_string()
            },
            ButtonTone::Secondary,
            ButtonSize::Sm,
            !can_check,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.check_instance_upgrade_compat(&check_id, cx);
        }));
        let disable_incompatible = controls::check_toggle(
            self,
            SharedString::from("upgrade-disable-incompatible"),
            self.instance_upgrade_disable_incompatible,
            t!("settings.version.setup.upgrade.disableIncompatible").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.instance_upgrade_disable_incompatible =
                !this.instance_upgrade_disable_incompatible;
            cx.notify();
        }));
        let disable_unknown = controls::check_toggle(
            self,
            SharedString::from("upgrade-disable-unknown"),
            self.instance_upgrade_disable_unknown,
            t!("settings.version.setup.upgrade.disableUnknown").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.instance_upgrade_disable_unknown = !this.instance_upgrade_disable_unknown;
            cx.notify();
        }));
        if info.mod_count > 0 {
            let mut mods_body = div().flex().flex_col().gap(px(spacing::N12));
            if let Some(report) = &report {
                if report.network_error {
                    mods_body = mods_body.child(warning_line(
                        t!("settings.version.setup.upgrade.networkFallbackShort").to_string(),
                        cx,
                    ));
                }
                let stat = |label: String, count: u32, tone: TextTone| {
                    Text::new(format!("{count} {label}"))
                        .tone(tone)
                        .size(TextSize::Xs)
                        .into_any_element()
                };
                mods_body = mods_body.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(spacing::N12))
                        .child(stat(
                            t!("settings.version.setup.upgrade.status.incompatible").to_string(),
                            report.incompatible,
                            TextTone::Danger,
                        ))
                        .child(stat(
                            t!("settings.version.setup.upgrade.status.unknown").to_string(),
                            report.unknown,
                            TextTone::Tertiary,
                        )),
                );
                let issues: Vec<&UpgradeModReport> = report
                    .mods
                    .iter()
                    .filter(|item| {
                        matches!(
                            item.status,
                            UpgradeModStatus::Incompatible | UpgradeModStatus::Unknown
                        )
                    })
                    .collect();
                mods_body = mods_body.child(if issues.is_empty() {
                    muted_line(t!("settings.version.setup.upgrade.noIssues").to_string())
                } else {
                    let issue_rows: Vec<AnyElement> =
                        issues.into_iter().map(|item| mod_row(item, cx)).collect();
                    div()
                        .id("upgrade-mod-list")
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N4))
                        .max_h(px(300.))
                        .overflow_y_scrollbar()
                        .on_scroll(|_, _, cx| cx.stop_propagation())
                        .children(issue_rows)
                        .into_any_element()
                });
                let has_issues = report.incompatible > 0 || report.update > 0;
                if has_issues && !self.instance_upgrade_disable_incompatible {
                    mods_body = mods_body.child(warning_line(
                        t!("settings.version.setup.upgrade.warningNoDisableShort").to_string(),
                        cx,
                    ));
                }
                mods_body = mods_body.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(spacing::N16))
                        .child(disable_incompatible)
                        .child(disable_unknown),
                );
            }
            page = page.child(setup_card(
                self,
                SetupCardSpec {
                    title: t!("settings.version.setup.upgrade.modsTitle").to_string(),
                    desc: Some(t!("settings.version.setup.upgrade.modsDescShort").to_string()),
                    actions: Some(check.into_any_element()),
                    flush: false,
                    fill: false,
                    body: mods_body.into_any_element(),
                },
            ));
        }
        page.id("instance-upgrade-scroll")
            .overflow_y_scrollbar()
            .into_any_element()
    }
}

fn info_chip(text: String) -> AnyElement {
    Tag::tone(text, TagTone::Neutral).into_any_element()
}

fn muted_line(text: String) -> AnyElement {
    Text::new(text)
        .tone(TextTone::Tertiary)
        .size(TextSize::Xs)
        .into_any_element()
}

fn warning_line(text: String, cx: &App) -> AnyElement {
    div()
        .flex()
        .items_start()
        .gap(px(spacing::N6))
        .child(
            Icon::new(IconName::CircleAlert)
                .size(px(size::ICON_XS))
                .text_color(rgba(Tone::Warning.color(cx))),
        )
        .child(Text::new(text).tone(TextTone::Warning).size(TextSize::Xs))
        .into_any_element()
}

fn mod_row(item: &UpgradeModReport, cx: &App) -> AnyElement {
    let (icon, tone, text_tone, label) = match item.status {
        UpgradeModStatus::Compatible => (
            IconName::Check,
            Tone::Success,
            TextTone::Success,
            t!("settings.version.setup.upgrade.status.compatible").to_string(),
        ),
        UpgradeModStatus::Update => (
            IconName::ArrowUp,
            Tone::Warning,
            TextTone::Warning,
            t!("settings.version.setup.upgrade.status.update").to_string(),
        ),
        UpgradeModStatus::Incompatible => (
            IconName::X,
            Tone::Danger,
            TextTone::Danger,
            t!("settings.version.setup.upgrade.status.incompatible").to_string(),
        ),
        UpgradeModStatus::Unknown => (
            IconName::CircleAlert,
            Tone::Neutral,
            TextTone::Tertiary,
            t!("settings.version.setup.upgrade.status.unknown").to_string(),
        ),
    };
    let mut meta = Vec::new();
    if let Some(id) = &item.mod_id {
        meta.push(id.clone());
    }
    if let Some(version) = &item.current_version {
        meta.push(
            t!(
                "settings.version.setup.upgrade.currentVersion",
                version = version.clone()
            )
            .to_string(),
        );
    }
    if item.status != UpgradeModStatus::Update
        && let Some(version) = &item.compatible_version
    {
        meta.push(
            t!(
                "settings.version.setup.upgrade.compatibleVersion",
                version = version.clone()
            )
            .to_string(),
        );
    }
    let reason = mod_reason(item);
    Surface::outline()
        .flex()
        .items_start()
        .gap(px(spacing::N8))
        .p(px(spacing::N8))
        .rounded(px(radius::XS))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(spacing::N4))
                .child(
                    Icon::new(icon)
                        .size(px(size::ICON_XS))
                        .text_color(rgba(tone.color(cx))),
                )
                .child(Text::new(label).tone(text_tone).size(TextSize::Xs)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(spacing::N2))
                .child(
                    Text::new(item.file_name.clone())
                        .tone(TextTone::Primary)
                        .size(TextSize::Sm)
                        .overflow_hidden()
                        .text_ellipsis(),
                )
                .child(
                    Text::new(meta.join(" · "))
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xs),
                ),
        )
        .child(
            Text::new(reason)
                .tone(TextTone::Secondary)
                .size(TextSize::Xs)
                .flex_none()
                .max_w(px(260.)),
        )
        .into_any_element()
}

fn mod_reason(item: &UpgradeModReport) -> String {
    if item.status == UpgradeModStatus::Update
        && let Some(version) = &item.compatible_version
    {
        return t!(
            "settings.version.setup.upgrade.reasons.updateAvailable",
            version = version.clone()
        )
        .to_string();
    }
    let Some(reason) = &item.reason else {
        return String::new();
    };
    let key = format!("settings.version.setup.upgrade.reasons.{reason}");
    let text = t!(key.as_str()).to_string();
    if text == key {
        return reason.clone();
    }
    match &item.reason_detail {
        Some(detail) if !detail.is_empty() => text.replace("%{detail}", detail),
        _ => text,
    }
}

fn pending_to(pending: &elytra_domain::game::version::upgrade::UpgradeBackupMeta) -> String {
    if let Some(to) = pending.to_version.as_ref()
        && to != &pending.from_version
    {
        return to.clone();
    }
    if pending.target_loader == "vanilla" {
        pending.target_mc.clone()
    } else {
        format!(
            "{}-{}-{}",
            pending.target_mc,
            pending.target_loader,
            pending.target_loader_version.clone().unwrap_or_default()
        )
    }
}

fn loader_min_version(loader: &str) -> Option<&'static str> {
    match loader {
        "neoforge" => Some("1.20.2"),
        "forge" => Some("1.1"),
        "fabric" => Some("1.14"),
        "quilt" => Some("1.14.4"),
        "optifine" => Some("1.2.5"),
        _ => None,
    }
}

fn version_tuple(value: &str) -> Vec<u32> {
    value
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u32>().ok())
        .collect()
}

fn version_gte(value: &str, min: &str) -> bool {
    let a = version_tuple(value);
    let b = version_tuple(min);
    for index in 0..a.len().max(b.len()) {
        let left = a.get(index).copied().unwrap_or(0);
        let right = b.get(index).copied().unwrap_or(0);
        if left != right {
            return left > right;
        }
    }
    true
}
