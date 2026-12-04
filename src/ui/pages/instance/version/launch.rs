use super::*;

impl Shell {
    pub(crate) fn refresh_launch_items_with_details(&mut self, cx: &mut Context<Self>) {
        self.refresh_launch_items();
        self.load_launch_tab_details(cx);
    }

    pub(crate) fn load_launch_tab_details(&mut self, cx: &mut Context<Self>) {
        if self.launch_tab == LaunchTab::Saves {
            return;
        }
        let kind = self.launch_tab.dir_name();
        if kind.is_empty() {
            return;
        }
        if let Some(version_id) = self.current_version_id() {
            self.load_instance_file_details(&version_id, kind, false, cx);
        }
    }

    pub(crate) fn launch_area(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.and_then(|index| self.versions.get(index));
        let running = self.launch.is_running();
        let blocker = selected.and_then(|version| self.launch_block_reason(&version.id));
        let disabled = running || blocker.is_some();
        let (label, subtitle) = match selected {
            Some(version) if running => (
                t!("launch.action.launching").to_string(),
                version.id.clone(),
            ),
            Some(version) => match &blocker {
                Some(task) => (
                    t!("launch.action.blocked").to_string(),
                    t!("launch.status.blocked", task = task.clone()).to_string(),
                ),
                None => (t!("launch.action.launch").to_string(), version.id.clone()),
            },
            None => (
                t!("launch.action.downloadGame").to_string(),
                t!("launch.status.noVersion").to_string(),
            ),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N12))
            .w_full()
            .child(
                DsButton::new("launch-game")
                    .primary()
                    .disabled(disabled)
                    .h_auto()
                    .w_full()
                    .px(px(spacing::N16))
                    .py(px(spacing::N16))
                    .rounded(px(radius::LG))
                    .shadow_lg()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !disabled {
                            this.start_game(cx);
                        }
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(spacing::N2))
                            .child(
                                div()
                                    .text_size(px(font::XL))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(label),
                            )
                            .child(div().text_size(px(font::SM)).opacity(0.8).child(subtitle)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(spacing::N8))
                    .w_full()
                    .child(self.launch_shortcut(
                        "manage-instances",
                        IconName::LayoutGrid,
                        t!("launch.action.selectVersion").to_string(),
                        Nav::InstanceManage,
                        cx,
                    ))
                    .child(self.launch_shortcut(
                        "open-tools",
                        IconName::Wrench,
                        t!("tools.tabs.title").to_string(),
                        Nav::Tools,
                        cx,
                    )),
            )
    }

    fn launch_shortcut(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        target: Nav,
        cx: &Context<Self>,
    ) -> AnyElement {
        DsButton::new(id)
            .secondary()
            .h_auto()
            .flex_1()
            .px(px(spacing::N8))
            .py(px(spacing::N8))
            .rounded(px(radius::MD))
            .on_click(cx.listener(move |this, _, window, cx| {
                hover::reset_all(cx);
                window.blur(cx);
                this.active = target;
                cx.notify();
            }))
            .child(Icon::new(icon).size(px(size::ICON_SM)))
            .child(label)
            .into_any_element()
    }
}
