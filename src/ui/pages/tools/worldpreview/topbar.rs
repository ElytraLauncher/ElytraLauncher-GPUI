use super::widgets::pick_world_button;
use super::*;
use crate::app::maps::world::WorldMapState;

impl Shell {
    pub(crate) fn world_topbar(&self, state: &WorldMapState, cx: &mut Context<Self>) -> AnyElement {
        let world_label = state
            .selected
            .and_then(|index| state.roots.get(index))
            .map(|entry| entry.name.clone())
            .unwrap_or_else(|| t!("tools.worldpreview.selectSave").to_string());
        let world_select: AnyElement = if state.roots.len() > 1 {
            let mut options: Vec<(String, String)> = state
                .roots
                .iter()
                .map(|entry| (entry.root.clone(), entry.name.clone()))
                .collect();
            options.push((
                "__browse__".to_string(),
                t!("tools.worldpreview.browse").to_string(),
            ));
            controls::select_field(
                self,
                "world-select",
                world_label.clone(),
                options,
                Rc::new(|index, this, cx| {
                    if index < this.maps.world.roots.len() {
                        this.worldmap_select_world(index, cx);
                    } else {
                        this.worldmap_pick_folder(cx);
                    }
                }),
                cx,
            )
        } else {
            pick_world_button(world_label, state.selected.is_none(), cx)
        };
        let refresh = icon_action(
            self,
            "world-refresh",
            IconName::RefreshCw,
            IconActionTone::Neutral,
            size::ICON_BOX_LG,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_refresh(cx)));
        let clear = icon_action(
            self,
            "world-clear",
            IconName::X,
            IconActionTone::Neutral,
            size::ICON_BOX_LG,
            cx,
        )
        .tip(t!("tools.worldpreview.clear"))
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_clear(cx)));
        div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .w_full()
            .child(div().flex_1().min_w(px(0.)).child(world_select))
            .child(refresh)
            .child(clear)
            .into_any_element()
    }
}
