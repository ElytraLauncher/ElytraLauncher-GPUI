use super::super::page_container;
use super::*;
use elytra_domain::game::version::upgrade::UpgradeBackupMeta;

impl Shell {
    pub(crate) fn upgrade_pending_card(
        &self,
        version_id: &str,
        pending: &UpgradeBackupMeta,
        busy: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut page = page_container();
        if let Some(pending) = Some(pending.clone()) {
            let commit_id = version_id.to_string();
            let rollback_id = version_id.to_string();
            let commit = action_button(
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

        page.into_any_element()
    }
}
