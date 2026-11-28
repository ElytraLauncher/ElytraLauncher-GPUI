//! 工具箱：世界预览（存档地图）。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::maps::{MapPaintOverlay, TileSource};
use crate::tools::biomes_data::biome_label;
use crate::ui::components::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, icon_action,
};
use crate::ui::components::controls;
use crate::ui::components::empty::{EmptyState, EmptyVariant, empty_state};
use crate::ui::components::map_canvas::map_canvas;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::theme::*;

use super::panels::{MAP_CANVAS_H, map_zoom_controls};

impl Shell {
    pub(crate) fn tool_worldpreview_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let state = &self.maps.world;

        let pick = action_button(
            self,
            "world-pick",
            Some(IconName::FolderOpen),
            t!("tools.worldpreview.chooseFolder").to_string(),
            ButtonTone::Secondary,
            ButtonSize::Sm,
            false,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_pick_folder(cx)));

        let world_options: Vec<(String, String)> = state
            .roots
            .iter()
            .map(|entry| (entry.root.clone(), entry.name.clone()))
            .collect();
        let world_label = state
            .selected
            .and_then(|index| state.roots.get(index))
            .map(|entry| entry.name.clone())
            .unwrap_or_else(|| t!("tools.worldpreview.selectSave").to_string());
        let world_select = controls::select_field(
            self,
            "world-select",
            world_label,
            world_options,
            Rc::new(|index, this, cx| this.worldmap_select_world(index, cx)),
            cx,
        );

        let dimensions: Vec<(String, String)> = state
            .info
            .as_ref()
            .map(|info| {
                info.dimensions
                    .iter()
                    .map(|id| (id.clone(), state.dimension_label(id)))
                    .collect()
            })
            .unwrap_or_default();
        let dimension_select = controls::select_field(
            self,
            "world-dimension",
            state.dimension_label(&state.dimension),
            dimensions,
            Rc::new(|index, this, cx| this.worldmap_set_dimension(index, cx)),
            cx,
        );

        let refresh = icon_action(
            self,
            "world-refresh",
            IconName::RefreshCw,
            IconActionTone::Neutral,
            size::ICON_BOX_LG,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_refresh(cx)));

        let header = div()
            .flex()
            .items_end()
            .gap(px(spacing::N8))
            .w_full()
            .child(div().flex_none().child(pick))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .flex_1()
                    .min_w(px(160.))
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(palette.text_tertiary))
                            .child(t!("tools.worldpreview.selectFolder").to_string()),
                    )
                    .child(world_select),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .w(px(150.))
                    .flex_none()
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(palette.text_tertiary))
                            .child(t!("worldPreview.dimensions").to_string()),
                    )
                    .child(dimension_select),
            )
            .child(div().flex_none().child(refresh));

        let minus_y = icon_action(
            self,
            "world-y-minus",
            IconName::Minus,
            IconActionTone::Neutral,
            size::ICON_BOX_LG,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.worldmap_step_max_y(-crate::app::maps::world::MAX_Y_STEP, cx);
        }));
        let plus_y = icon_action(
            self,
            "world-y-plus",
            IconName::Plus,
            IconActionTone::Neutral,
            size::ICON_BOX_LG,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.worldmap_step_max_y(crate::app::maps::world::MAX_Y_STEP, cx);
        }));
        let grid = controls::check_toggle(
            self,
            SharedString::from("world-grid"),
            state.grid,
            t!("worldPreview.grid").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_grid(cx)));
        let chunks = controls::check_toggle(
            self,
            SharedString::from("world-chunks"),
            state.chunk_borders,
            t!("worldPreview.chunkBorders").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_chunk_borders(cx)));
        let mods = controls::check_toggle(
            self,
            SharedString::from("world-mods"),
            state.mod_colors,
            t!("worldPreview.modColors").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_mod_colors(cx)));

        let config = div()
            .flex()
            .items_center()
            .gap(px(spacing::N10))
            .flex_wrap()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N4))
                    .child(
                        div()
                            .text_size(px(font::XS))
                            .text_color(rgba(palette.text_tertiary))
                            .child(format!("{}: {}", t!("worldPreview.maxY"), state.max_y)),
                    )
                    .child(minus_y)
                    .child(plus_y),
            )
            .child(grid)
            .child(chunks)
            .child(mods);

        let overworld = state.dimension.is_empty();
        let mode_label = if state.find_mode == 1 {
            t!("worldPreview.findSlime").to_string()
        } else {
            t!("worldPreview.findBiome").to_string()
        };
        let mut find_mode_options = vec![(
            "biome".to_string(),
            t!("worldPreview.findBiome").to_string(),
        )];
        if overworld {
            find_mode_options.push((
                "slime".to_string(),
                t!("worldPreview.findSlime").to_string(),
            ));
        }
        let mode_select = controls::select_field(
            self,
            "world-find-mode",
            mode_label,
            find_mode_options,
            Rc::new(|index, this, cx| this.worldmap_set_find_mode(index, cx)),
            cx,
        );
        let mut find = div()
            .flex()
            .items_end()
            .gap(px(spacing::N8))
            .flex_wrap()
            .w_full()
            .child(labelled(
                self,
                t!("worldPreview.find").to_string(),
                px(112.),
                mode_select,
            ));
        if state.find_mode == 0 {
            let biome_options: Vec<(String, String)> = state
                .biomes
                .iter()
                .map(|biome| (biome.biome.clone(), biome_label(&biome.biome)))
                .collect();
            let biome_label_text = if state.biomes_loading {
                t!("worldPreview.scanning").to_string()
            } else {
                state
                    .biome_index
                    .and_then(|index| state.biomes.get(index))
                    .map(|biome| biome_label(&biome.biome))
                    .unwrap_or_else(|| t!("worldPreview.findBiome").to_string())
            };
            let biome_select = controls::select_field(
                self,
                "world-biome",
                biome_label_text,
                biome_options,
                Rc::new(|index, this, cx| this.worldmap_set_biome(index, cx)),
                cx,
            );
            find = find.child(labelled(
                self,
                t!("worldPreview.findBiome").to_string(),
                px(180.),
                biome_select,
            ));
        }
        find = find
            .child(
                action_button(
                    self,
                    "world-find",
                    Some(IconName::Search),
                    if state.find_busy {
                        t!("worldPreview.finding").to_string()
                    } else {
                        t!("worldPreview.findAction").to_string()
                    },
                    ButtonTone::Secondary,
                    ButtonSize::Sm,
                    state.root_path().is_none() || state.find_busy,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_find(cx))),
            )
            .child(
                action_button(
                    self,
                    "world-reset-view",
                    Some(IconName::RotateCcw),
                    t!("worldPreview.resetView").to_string(),
                    ButtonTone::Secondary,
                    ButtonSize::Sm,
                    state.regions.is_empty(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_reset_view(cx))),
            );

        let mut actions = div().flex().items_center().gap(px(spacing::N4));
        if state.seed.is_some() {
            actions = actions.child(
                icon_action(
                    self,
                    "world-copy-seed",
                    IconName::Copy,
                    IconActionTone::Neutral,
                    size::ICON_BOX_LG,
                    cx,
                )
                .tip(t!("worldPreview.copySeed"))
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_copy_seed(cx))),
            );
        }
        if state.root_path().is_some() {
            actions = actions.child(
                icon_action(
                    self,
                    "world-open-folder",
                    IconName::FolderOpen,
                    IconActionTone::Neutral,
                    size::ICON_BOX_LG,
                    cx,
                )
                .tip(t!("worldPreview.openFolder"))
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_open_folder(cx))),
            );
        }
        find = find.child(div().flex_1()).child(actions);

        let root = state.root_path();
        let map = match (&root, &state.info) {
            (Some(root), Some(info))
                if !state.dimension.is_empty() || !info.dimensions.is_empty() =>
            {
                let view = state.view.clone();
                let regions: Vec<(i32, i32)> = state
                    .regions
                    .iter()
                    .map(|region| (region.x, region.z))
                    .collect();
                let region_pairs = Some(regions.clone());
                let overlay = MapPaintOverlay {
                    grid: state.grid,
                    chunk_borders: state.chunk_borders,
                    slime: state.show_slime && overworld,
                };
                let source = TileSource::World {
                    root: root.clone(),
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
                let canvas = map_canvas(
                    SharedString::from("world-canvas"),
                    &view,
                    source,
                    region_pairs,
                    overlay,
                    rgba(palette.surface_page).into(),
                    hover,
                    cx,
                );
                let loading = view.pending_len();
                let status = state.find_status.clone();
                let empty = state.regions.is_empty();
                div()
                    .relative()
                    .w_full()
                    .h(px(MAP_CANVAS_H))
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .overflow_hidden()
                    .child(canvas)
                    .children(empty.then(|| {
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(empty_state(
                                self,
                                EmptyState {
                                    icon: Some(IconName::Layers),
                                    icon_size: Some(40.),
                                    title: Some(t!("worldPreview.empty").to_string()),
                                    hint: None,
                                    variant: EmptyVariant::Panel,
                                    min_height: None,
                                    grow: false,
                                },
                            ))
                    }))
                    .child(map_zoom_controls(self, &view, "world", None, cx))
                    .children(status.map(|status| {
                        div()
                            .absolute()
                            .left(px(spacing::N8))
                            .bottom(px(spacing::N8))
                            .px(px(spacing::N8))
                            .py(px(spacing::N3))
                            .rounded(px(radius::SM))
                            .bg(rgba(palette.overlay))
                            .text_size(px(font::XXS))
                            .text_color(rgba(palette.text_secondary))
                            .child(status)
                    }))
                    .children((loading > 0).then(|| {
                        div()
                            .absolute()
                            .right(px(spacing::N10))
                            .bottom(px(spacing::N8))
                            .px(px(spacing::N8))
                            .py(px(spacing::N3))
                            .rounded(px(radius::SM))
                            .bg(rgba(palette.overlay))
                            .text_size(px(font::XXS))
                            .text_color(rgba(palette.text_secondary))
                            .child(t!("worldPreview.loading").to_string())
                    }))
                    .into_any_element()
            }
            _ => div()
                .w_full()
                .h(px(MAP_CANVAS_H))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(palette.border_default))
                .child(empty_state(
                    self,
                    EmptyState {
                        icon: Some(IconName::MapPin),
                        icon_size: Some(44.),
                        title: Some(t!("tools.worldpreview.empty").to_string()),
                        hint: Some(t!("tools.worldpreview.subtitle").to_string()),
                        variant: EmptyVariant::Panel,
                        min_height: None,
                        grow: true,
                    },
                ))
                .into_any_element(),
        };

        let hover = state.hover.as_ref();
        let coords = match hover {
            Some(hover) => format!("X: {}, Z: {}", hover.x, hover.z),
            None => "X: —, Z: —".to_string(),
        };
        let biome = match hover {
            Some(hover) if hover.pending => t!("worldPreview.loadingBiome").to_string(),
            Some(hover) => hover
                .biome
                .as_deref()
                .map(biome_label)
                .unwrap_or_else(|| t!("worldPreview.unknownBiome").to_string()),
            None => t!("worldPreview.noBiome").to_string(),
        };
        let seed = state
            .seed
            .clone()
            .map(|seed| format!("Seed: {seed}"))
            .unwrap_or_default();
        let footer = div()
            .flex()
            .items_center()
            .gap(px(spacing::N10))
            .w_full()
            .child(
                div()
                    .min_w(px(100.))
                    .font_family("Consolas")
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_secondary))
                    .child(coords),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_secondary))
                    .child(biome),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex_none()
                    .text_size(px(font::XXS))
                    .text_color(rgba(palette.text_tertiary))
                    .child(seed),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N10))
            .w_full()
            .min_w(px(0.))
            .child(header)
            .child(config)
            .child(find)
            .child(map)
            .child(footer)
            .into_any_element()
    }
}

fn labelled(shell: &Shell, label: String, width: Pixels, control: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::N4))
        .w(width)
        .flex_none()
        .child(
            div()
                .text_size(px(font::XS))
                .text_color(rgba(shell.palette.text_tertiary))
                .child(label),
        )
        .child(control)
        .into_any_element()
}
