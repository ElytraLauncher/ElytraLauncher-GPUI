use super::super::widgets::*;
use super::super::*;

const COLOR_VALUE_W: f32 = 52.0;
const COLOR_VALUE_H: f32 = 26.0;

impl Shell {
    pub(crate) fn world_config_panel(&self, open: bool, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.maps.world;
        let header = div()
            .id("world-config-toggle")
            .flex()
            .items_center()
            .gap(px(spacing::N6))
            .px(px(spacing::N10))
            .py(px(spacing::N6))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_config(cx)))
            .child(Icon::new(IconName::Settings2).size(px(size::ICON_SM)))
            .child(
                Text::new(t!("worldPreview.manage").to_string())
                    .size(TextSize::Sm)
                    .weight(FontWeight::SEMIBOLD)
                    .tone(TextTone::Secondary),
            )
            .child(
                Icon::new(if open {
                    IconName::ChevronLeft
                } else {
                    IconName::ChevronRight
                })
                .size(px(size::ICON_XS)),
            );
        let mut card = Surface::card()
            .flex()
            .flex_col()
            .shadow_md()
            .overflow_hidden();

        let mut body = div()
            .id("world-config-body")
            .flex()
            .flex_col()
            .gap(px(spacing::N10))
            .p(px(spacing::N10))
            .pt(px(spacing::N2))
            .max_h(px(if state.find_open { 310. } else { 340. }))
            .overflow_y_scroll();

        // 最大 Y
        body = body.child(section_label(t!("worldPreview.maxY").to_string()));
        if let Some(slider) = &state.max_y_slider {
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N16))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(size::FIELD_MIN_W_SM))
                            .pr(px(spacing::N4))
                            .child(Slider::new(slider).w_full()),
                    )
                    .child(
                        Surface::page()
                            .flex_none()
                            .w(px(COLOR_VALUE_W))
                            .h(px(COLOR_VALUE_H))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius::SM))
                            .child(
                                Text::new(format!("Y {}", state.max_y))
                                    .size(TextSize::Xs)
                                    .tone(TextTone::Primary),
                            ),
                    ),
            );
        } else {
            body = body.child(
                Text::new(format!("Y {}", state.max_y))
                    .size(TextSize::Xs)
                    .tone(TextTone::Tertiary),
            );
        }

        // 显示
        body = body.child(section_label(t!("worldPreview.display").to_string()));
        body = body
            .child(
                controls::check_toggle(
                    self,
                    SharedString::from("world-grid"),
                    state.grid,
                    t!("worldPreview.grid").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_grid(cx))),
            )
            .child(
                controls::check_toggle(
                    self,
                    SharedString::from("world-chunks"),
                    state.chunk_borders,
                    t!("worldPreview.chunkBorders").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_chunk_borders(cx))),
            )
            .child(
                controls::check_toggle(
                    self,
                    SharedString::from("world-mods"),
                    state.mod_colors,
                    t!("worldPreview.modColors").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_mod_colors(cx))),
            );

        // 数据
        body = body.child(section_label(t!("worldPreview.data").to_string()));
        let copy_seed = icon_action(
            self,
            "world-copy-seed",
            IconName::Copy,
            IconActionTone::Neutral,
            size::ICON_BOX_LG,
            cx,
        )
        .tip(t!("worldPreview.copySeed"))
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_copy_seed(cx)));
        let open_folder = icon_action(
            self,
            "world-open-folder",
            IconName::FolderOpen,
            IconActionTone::Neutral,
            size::ICON_BOX_LG,
            cx,
        )
        .tip(t!("worldPreview.openFolder"))
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_open_folder(cx)));
        let reset_view = icon_action(
            self,
            "world-reset-view",
            IconName::RotateCcw,
            IconActionTone::Neutral,
            size::ICON_BOX_LG,
            cx,
        )
        .tip(t!("worldPreview.resetView"))
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_reset_view(cx)));
        body = body.child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .child(copy_seed)
                .child(open_folder)
                .child(reset_view),
        );

        card = card.w_full().child(header).child(
            Collapsible::new()
                .open(open)
                .motion_id("world-config-reveal")
                .content(body),
        );
        // 配置内滚动到边界时不要把滚轮继续传给页面/地图。
        div()
            .absolute()
            .top(px(spacing::N12))
            .left(px(spacing::N14))
            .w(relative(if open { 0.3 } else { 0.12 }))
            .min_w(px(if open { 220. } else { 90. }))
            .max_w(px(if open { 300. } else { 110. }))
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(card)
            .into_any_element()
    }
}
