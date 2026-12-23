use super::*;

const TAB_ROW_H: f32 = 36.0;

impl Shell {
    pub(crate) fn instance_settings_shell(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(version) = self
            .selected
            .and_then(|index| self.versions.get(index))
            .cloned()
        else {
            return div()
                .flex()
                .items_center()
                .justify_center()
                .size_full()
                .child(empty_state(
                    self,
                    EmptyState::page(t!("settings.version.select.noVersions").to_string()),
                ))
                .into_any_element();
        };
        div()
            .flex()
            .size_full()
            .min_w(px(0.))
            .min_h_0()
            .child(self.instance_settings_nav(&version, cx))
            .child(self.instance_settings_body(&version, cx))
            .into_any_element()
    }

    fn instance_settings_nav(&self, version: &VersionEntry, cx: &mut Context<Self>) -> AnyElement {
        let mut children: Vec<AnyElement> = Vec::new();
        for tab in DetailTab::all() {
            let active = self.instance.detail_tab == tab;
            let tab_id = tab as u8;
            let id = SharedString::from(format!("settings-nav-{tab_id}"));
            let (hovered, _) = hover::status(id.clone(), cx);
            let refreshable = matches!(
                tab,
                DetailTab::Mods
                    | DetailTab::Saves
                    | DetailTab::Resourcepacks
                    | DetailTab::Shaderpacks
                    | DetailTab::Datapacks
            );
            let mut spec = NavItemSpec::new(id, tab.icon(), tab.label(), active);
            if refreshable {
                let refresh = icon_action(
                    self,
                    SharedString::from(format!("settings-refresh-{tab_id}")),
                    IconName::RefreshCw,
                    IconActionTone::Brand,
                    22.,
                    cx,
                )
                .opacity(if hovered { 1.0 } else { 0.0 })
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.activate_detail_tab(tab, true, window, cx);
                }));
                spec = spec.trailing(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_end()
                        .child(refresh)
                        .into_any_element(),
                );
            }
            children.push(
                nav_item_spec(self, spec, cx)
                    .h(px(TAB_ROW_H))
                    .text_size(px(font::BASE))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate_detail_tab(tab, false, window, cx);
                    }))
                    .into_any_element(),
            );
        }
        let _ = version;
        nav_column(
            self,
            NavColumn {
                width: 240.,
                min_width: None,
                padding_x: spacing::N12,
                padding_y: spacing::N12,
                scroll: true,
                children,
            },
        )
    }

    fn instance_settings_body(&self, version: &VersionEntry, cx: &mut Context<Self>) -> AnyElement {
        let content = match self.instance.detail_tab {
            DetailTab::Mods => self.settings_mods_page(version, cx),
            DetailTab::Saves => self.settings_saves_page(version, cx),
            DetailTab::Resourcepacks | DetailTab::Shaderpacks | DetailTab::Datapacks => {
                self.settings_resource_page(version, cx)
            }
            DetailTab::Misc => self.settings_misc_page(version, cx),
            DetailTab::Server => self.settings_server_page(version, cx),
            DetailTab::Logs => self.settings_logs_page(version, cx),
            DetailTab::Export => self.settings_export_page(version, cx),
            DetailTab::LaunchOptions => self.settings_launch_options_page(version, cx),
            DetailTab::AutoTasks => self.settings_auto_tasks_page(version, cx),
            DetailTab::Upgrade => self.settings_upgrade_page(version, cx),
        };
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .child(transition::switch_in(
                SharedString::from(format!(
                    "instance-settings-{}",
                    self.instance.detail_tab as u8
                )),
                page_container("instance-settings-body", cx)
                    .min_w_0()
                    .pr(px(spacing::N8))
                    .h_full()
                    .flex()
                    .flex_col()
                    .rounded_br(self.theme.window_corners.bottom_right)
                    .child(content),
            ))
            .into_any_element()
    }

    pub(crate) fn open_instance_settings(&mut self, version_id: &str, cx: &mut Context<Self>) {
        hover::reset_all(cx);
        if let Some(index) = self
            .versions
            .iter()
            .position(|entry| entry.id == version_id)
        {
            self.selected = Some(index);
        }
        self.instance.detail_tab = DetailTab::Mods;
        self.refresh_detail_items();
        self.load_instance_file_details(version_id, "mods", false, cx);
        self.instance.detail = true;
        self.active = Nav::InstanceManage;
        cx.notify();
    }
}
