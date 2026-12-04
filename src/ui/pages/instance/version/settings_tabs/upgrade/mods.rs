use super::super::page_container;
use super::*;

use elytra_domain::game::updates::UpgradeReport;
use elytra_domain::game::version::upgrade::InstanceUpgradeInfo;

const MOD_LIST_MAX_H: f32 = 300.0;

impl Shell {
    pub(crate) fn upgrade_mods_card(
        &self,
        info: &InstanceUpgradeInfo,
        report: Option<&UpgradeReport>,
        check: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut page = page_container();
        let disable_incompatible = controls::check_toggle(
            self,
            SharedString::from("upgrade-disable-incompatible"),
            self.instance.upgrade_disable_incompatible,
            t!("settings.version.setup.upgrade.disableIncompatible").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.instance.upgrade_disable_incompatible =
                !this.instance.upgrade_disable_incompatible;
            cx.notify();
        }));
        let disable_unknown = controls::check_toggle(
            self,
            SharedString::from("upgrade-disable-unknown"),
            self.instance.upgrade_disable_unknown,
            t!("settings.version.setup.upgrade.disableUnknown").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.instance.upgrade_disable_unknown = !this.instance.upgrade_disable_unknown;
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
                        .max_h(px(MOD_LIST_MAX_H))
                        .overflow_y_scrollbar()
                        .on_scroll(|_, _, cx| cx.stop_propagation())
                        .children(issue_rows)
                        .into_any_element()
                });
                let has_issues = report.incompatible > 0 || report.update > 0;
                if has_issues && !self.instance.upgrade_disable_incompatible {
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
        page.into_any_element()
    }
}
