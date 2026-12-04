use crate::ui::pages::instance::{online, version_subtitle};

use super::*;

mod actions;
mod content;

impl Shell {
    pub(crate) fn version_detail_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(version) = self
            .selected
            .and_then(|index| self.versions.get(index))
            .cloned()
        else {
            return div()
                .flex()
                .flex_1()
                .h_full()
                .items_center()
                .justify_center()
                .child(empty_state(
                    self,
                    EmptyState::page(t!("launch.noSelection").to_string())
                        .icon(IconName::FileText)
                        .icon_size(size::ICON_2XL),
                ))
                .into_any_element();
        };

        let tab = self.launch_tab;
        let version_dir = self.game_dir.join("versions").join(&version.id);
        let icon_source = version_icon_source(&version_dir, &version.loader);
        let subtitle = version_subtitle(&version);
        let available = LaunchTab::available(&version);
        let cx_ref = &*cx;

        let actions = self.version_detail_actions(&version, cx_ref);
        let header = div()
            .flex_none()
            .child(resource_row(
                self,
                ResourceRow::new(
                    SharedString::from(format!("detail-head-{}", version.id)),
                    img(icon_source)
                        .size(px(size::ICON_LG))
                        .rounded(px(radius::XXS))
                        .object_fit(ObjectFit::Contain)
                        .into_any_element(),
                    version.id.clone(),
                )
                .subtitle(subtitle)
                .tail_width(96.)
                .trailing(div().into_any_element())
                .actions(actions),
                {
                    let row_version_id = version.id.clone();
                    Some(Box::new(cx_ref.listener(move |this, _, _, cx| {
                        this.open_instance_settings(&row_version_id, cx);
                    })))
                },
                cx_ref,
            ))
            .child(Divider::horizontal());

        let open_dir = version_dir.clone();
        let open_kind = tab.dir_name().to_string();
        let rail_w = (self.viewport_width * size::DETAIL_RAIL_RATIO)
            .clamp(size::DETAIL_RAIL_MIN_W, size::DETAIL_RAIL_MAX_W);
        let rail = Surface::card()
            .w(px(rail_w))
            .flex_none()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .py(px(spacing::N8))
            .gap(px(spacing::N6))
            .rounded(px(0.))
            .border_0()
            .children(available.iter().copied().map(|item| {
                let active = item == tab;
                let id = SharedString::from(format!("detail-tab-{}", item as u8));
                IconButton::new(id, item.icon())
                    .size(size::ICON_BOX_XL)
                    .tone(IconButtonTone::Brand)
                    .active(active)
                    .on_click(cx_ref.listener(move |this, _, _, cx| {
                        this.launch_tab = item;
                        this.refresh_launch_items_with_details(cx);
                        cx.notify();
                    }))
            }))
            .child(div().flex_1())
            .child(
                IconButton::new("detail-open-folder", IconName::FolderOpen)
                    .size(size::ICON_BOX_XL)
                    .tone(IconButtonTone::Neutral)
                    .on_click(cx_ref.listener(move |_this, _, _, cx| {
                        let target = if open_kind.is_empty() {
                            open_dir.clone()
                        } else {
                            open_dir.join(&open_kind)
                        };
                        let _ = std::fs::create_dir_all(&target);
                        cx.open_with_system(&target);
                        cx.notify();
                    })),
            );

        let content = self.version_detail_content(&version, tab, cx_ref);
        let folder_dir = version_dir.clone();
        let repair_id = version.id.clone();
        let repair_title = t!(
            "launch.version.repairTaskName",
            version = version.id.clone()
        )
        .to_string();
        let repairing = self.install.tasks.iter().any(|task| {
            task.title == repair_title && !task.done.load(std::sync::atomic::Ordering::Relaxed)
        });
        let footer = Surface::card()
            .flex()
            .flex_none()
            .gap(px(spacing::N8))
            .p(px(spacing::N12))
            .rounded_b(px(radius::XL))
            .border_0()
            .child(
                action_button(
                    "detail-folder",
                    Some(IconName::FolderOpen),
                    t!("launch.action.gameFolder").to_string(),
                    ButtonTone::Secondary,
                    ButtonSize::Md,
                    false,
                    cx_ref,
                )
                .flex_1()
                .rounded(px(radius::MD))
                .on_click(cx_ref.listener(move |_this, _, _, cx| {
                    let _ = std::fs::create_dir_all(&folder_dir);
                    cx.open_with_system(&folder_dir);
                    cx.notify();
                })),
            )
            .child(
                action_button(
                    "detail-repair",
                    Some(if repairing {
                        IconName::RefreshCw
                    } else {
                        IconName::CloudDownload
                    }),
                    if repairing {
                        t!("launch.action.checking").to_string()
                    } else {
                        t!("launch.action.repair").to_string()
                    },
                    ButtonTone::Secondary,
                    ButtonSize::Md,
                    repairing || self.launch.is_running(),
                    cx_ref,
                )
                .flex_1()
                .rounded(px(radius::MD))
                .on_click(cx_ref.listener(move |this, _, _, cx| {
                    this.repair_version(&repair_id, cx);
                    cx.notify();
                })),
            );

        Surface::card()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .rounded(px(radius::XL))
            .shadow_md()
            .overflow_hidden()
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(rail)
                    .child(Divider::vertical())
                    .child(transition::switch_in(
                        SharedString::from(format!("detail-{}", tab as u8)),
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .min_h_0()
                            .child(content),
                    )),
            )
            .child(online::online_panel(self, cx))
            .child(Divider::horizontal())
            .child(footer)
            .into_any_element()
    }

    fn detail_icon_button(
        &self,
        id: &'static str,
        icon: IconName,
        cx: &Context<Self>,
    ) -> HoverRoot {
        icon_action(self, id, icon, IconActionTone::Brand, size::ICON_BOX_MD, cx)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
}
