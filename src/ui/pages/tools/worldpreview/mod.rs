//! 工具箱：世界预览（存档地图）。地图铺满，维度/配置/坐标以浮层呈现。

use std::rc::Rc;

use crate::ui::ds::collapsible::Collapsible;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::slider::Slider;
use crate::ui::ds::surface::{Surface, interactive_card, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::{Tone, dot};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::maps::{MapPaintOverlay, TileSource};
use crate::mc::biomes_data::biome_label;
use crate::ui::components::controls;
use crate::ui::components::map_canvas::map_canvas;
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::theme::*;

use super::panels::{map_empty, map_zoom_controls};

const MAP_MIN_H: f32 = 300.0;

mod panels;
mod topbar;
mod widgets;

impl Shell {
    pub(crate) fn tool_worldpreview_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.maps.world;
        let root = state.root_path();
        let has_world = root.is_some();
        let dims: Vec<String> = state
            .info
            .as_ref()
            .map(|info| info.dimensions.clone())
            .unwrap_or_default();
        let has_map = has_world && !dims.is_empty();

        let top_bar = self.world_topbar(state, cx);

        // ── 地图区 ──
        let mut map_area = Surface::page()
            .relative()
            .flex_1()
            .min_h(px(MAP_MIN_H))
            .w_full()
            .overflow_hidden();

        if has_map {
            let view = state.view.clone();
            let regions: Vec<(i32, i32)> = state
                .regions
                .iter()
                .map(|region| (region.x, region.z))
                .collect();
            let overlay = MapPaintOverlay {
                grid: state.grid,
                chunk_borders: state.chunk_borders,
                slime: state.show_slime && state.dimension.is_empty(),
            };
            let source = TileSource::World {
                root: root.clone().unwrap_or_default(),
                dimension: state.dimension.clone(),
                max_y: state.max_y,
                mod_colors: state.mod_colors,
                seed: state.seed_value(),
            };
            let hover = Rc::new(
                |this: &mut Shell, block: Option<(i32, i32)>, cx: &mut Context<Shell>| {
                    this.worldmap_hover(block, cx);
                },
            );
            let camera = view.camera();
            let viewport = view.viewport_bounds();
            let view_w = f32::from(viewport.size.width);
            let view_h = f32::from(viewport.size.height);
            let player_markers: Vec<AnyElement> = if view_w > 0.0 && view_h > 0.0 {
                let mut visible: Vec<_> = state
                    .players
                    .iter()
                    .filter(|player| {
                        player.dimension == state.dimension
                            && state.selected_players.contains(&player.uuid)
                    })
                    .take(5)
                    .filter_map(|player| {
                        let sx = view_w / 2.0 + (player.x as f32 - camera.x) * camera.scale;
                        let sy = view_h / 2.0 + (player.z as f32 - camera.z) * camera.scale;
                        (sx >= -12.0 && sx <= view_w + 12.0 && sy >= -12.0 && sy <= view_h + 12.0)
                            .then_some((player, sx, sy))
                    })
                    .collect();
                visible.sort_by(|a, b| a.2.total_cmp(&b.2));
                let mut next_label_y = f32::NEG_INFINITY;
                visible
                    .into_iter()
                    .map(|(player, sx, sy)| {
                        let label_y = sy.max(next_label_y + 4.0);
                        next_label_y = label_y + 20.0;
                        div()
                            .absolute()
                            .left(px(sx - 4.0))
                            .top(px(sy - 4.0))
                            .flex()
                            .items_center()
                            .gap(px(spacing::N4))
                            .child(dot(Tone::Brand, 8., cx))
                            .child(
                                Surface::card()
                                    .relative()
                                    .top(px(label_y - sy))
                                    .px(px(spacing::N4))
                                    .py(px(spacing::N2))
                                    .rounded(px(radius::XS))
                                    .whitespace_nowrap()
                                    .child(
                                        Text::new(player.name.clone())
                                            .size(TextSize::Xxs)
                                            .tone(TextTone::Primary),
                                    ),
                            )
                            .into_any_element()
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let find_marker = state.find_hit.and_then(|(x, z)| {
                let sx = view_w / 2.0 + (x as f32 - camera.x) * camera.scale;
                let sy = view_h / 2.0 + (z as f32 - camera.z) * camera.scale;
                (sx >= -24.0 && sx <= view_w + 24.0 && sy >= -40.0 && sy <= view_h + 24.0).then(
                    || {
                        div()
                            .absolute()
                            .left(px(sx - 10.0))
                            .top(px(sy - 36.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(spacing::N2))
                            .child(
                                Surface::warning()
                                    .px(px(spacing::N4))
                                    .py(px(spacing::N2))
                                    .rounded(px(radius::XS))
                                    .whitespace_nowrap()
                                    .child(
                                        Text::new(format!("X {x}, Z {z}"))
                                            .size(TextSize::Xxs)
                                            .tone(TextTone::Warning),
                                    ),
                            )
                            .child(Icon::new(IconName::MapPin).size(px(size::ICON_XL)))
                            .into_any_element()
                    },
                )
            });
            let canvas = map_canvas(
                SharedString::from("world-canvas"),
                &view,
                source,
                Some(regions),
                overlay,
                rgba(color::TRANSPARENT).into(),
                hover,
                cx,
            );
            map_area = map_area
                .child(canvas)
                .children(player_markers)
                .children(find_marker)
                .child(
                    div()
                        .absolute()
                        .right(px(spacing::N14))
                        .top(px(spacing::N12))
                        .child(map_zoom_controls(self, &view, "world", None, true, cx)),
                )
                .child(self.world_config_panel(state.config_open, cx))
                .child(self.world_find_panel(state.find_open, cx))
                .child(self.world_players_panel(state.player_open, cx))
                .child(self.world_dimension_panel(
                    &dims,
                    &state.dimension,
                    state.dim_open,
                    state.dims_more,
                    cx,
                ))
                .child(self.world_coordinate_panel(state.coord_open, cx))
                .children((state.regions.is_empty()).then(|| {
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(map_empty(
                                    self,
                                    IconName::Layers,
                                    t!("worldPreview.empty").to_string(),
                                    String::new(),
                                )),
                        )
                }))
                .children((view.pending_len() > 0).then(|| {
                    Surface::muted()
                        .absolute()
                        .right(px(spacing::N10))
                        .bottom(px(spacing::N8))
                        .px(px(spacing::N8))
                        .py(px(spacing::N3))
                        .rounded(px(radius::SM))
                        .child(
                            Text::new(t!("worldPreview.loading").to_string())
                                .size(TextSize::Xxs)
                                .tone(TextTone::Secondary),
                        )
                }));
        } else {
            let hint = if has_world && dims.is_empty() {
                t!("worldPreview.empty").to_string()
            } else {
                t!("tools.worldpreview.subtitle").to_string()
            };
            map_area = map_area.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(map_empty(
                        self,
                        IconName::MapPin,
                        if has_world {
                            t!("worldPreview.empty").to_string()
                        } else {
                            t!("tools.worldpreview.empty").to_string()
                        },
                        hint,
                    )),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N10))
            .size_full()
            .h_full()
            .min_w(px(0.))
            .min_h_0()
            .child(top_bar)
            .child(map_area)
            .into_any_element()
    }
}
