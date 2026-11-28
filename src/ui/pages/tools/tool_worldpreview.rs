//! 工具箱：世界预览（存档地图）。地图铺满，维度/配置/坐标以浮层呈现。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::collapsible::Collapsible;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::maps::world::MAX_Y_STEP;
use crate::app::maps::{MapPaintOverlay, TileSource};
use crate::tools::biomes_data::biome_label;
use crate::ui::components::button::{IconActionTone, icon_action};
use crate::ui::components::controls;
use crate::ui::components::map_canvas::map_canvas;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::theme::*;

use super::panels::{map_empty, map_zoom_controls};

impl Shell {
    pub(crate) fn tool_worldpreview_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let state = &self.maps.world;
        let root = state.root_path();
        let has_world = root.is_some();
        let dims: Vec<String> = state
            .info
            .as_ref()
            .map(|info| info.dimensions.clone())
            .unwrap_or_default();
        let has_map = has_world && !dims.is_empty();

        // ── 顶栏：世界选择 / 刷新 / 清空 ──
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
            pick_world_button(self, world_label, state.selected.is_none(), cx)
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
        let top_bar = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .w_full()
            .child(div().flex_1().min_w(px(0.)).child(world_select))
            .child(refresh)
            .child(clear);

        // ── 地图区 ──
        let mut map_area = div()
            .relative()
            .flex_1()
            .min_h(px(300.))
            .w_full()
            .rounded(px(radius::MD))
            .border_1()
            .border_color(rgba(palette.border_default))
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
                slime: false,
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
                state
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
                            .then(|| {
                                div()
                                    .absolute()
                                    .left(px(sx - 4.0))
                                    .top(px(sy - 4.0))
                                    .flex()
                                    .items_center()
                                    .gap(px(spacing::N4))
                                    .child(
                                        div()
                                            .size(px(8.))
                                            .rounded_full()
                                            .bg(rgba(palette.brand))
                                            .border_1()
                                            .border_color(rgba(palette.text_inverse)),
                                    )
                                    .child(
                                        div()
                                            .px(px(spacing::N4))
                                            .py(px(spacing::N2))
                                            .rounded(px(radius::XS))
                                            .border_1()
                                            .border_color(rgba(palette.border_default))
                                            .bg(rgba(palette.overlay))
                                            .text_size(px(font::XXS))
                                            .text_color(rgba(palette.text_primary))
                                            .whitespace_nowrap()
                                            .child(player.name.clone()),
                                    )
                                    .into_any_element()
                            })
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let canvas = map_canvas(
                SharedString::from("world-canvas"),
                &view,
                source,
                Some(regions),
                overlay,
                rgba(palette.surface_page).into(),
                hover,
                cx,
            );
            map_area = map_area
                .child(canvas)
                .children(player_markers)
                .child(self.world_dimension_panel(
                    &dims,
                    &state.dimension,
                    state.dim_open,
                    state.dims_more,
                    cx,
                ))
                .child(
                    div()
                        .absolute()
                        .right(px(spacing::N14))
                        .top(px(spacing::N12))
                        .child(map_zoom_controls(self, &view, "world", None, true, cx)),
                )
                .child(self.world_config_panel(state.config_open, cx))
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

    /// 顶部居中维度浮层。
    fn world_dimension_panel(
        &self,
        dims: &[String],
        dimension: &str,
        open: bool,
        dims_more: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let palette = self.palette;
        let head = |label: String, icon: IconName, id: &'static str, cx: &mut Context<Self>| {
            div()
                .id(SharedString::from(id))
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .px(px(spacing::N10))
                .py(px(spacing::N8))
                .rounded(px(radius::SM))
                .cursor_pointer()
                .text_size(px(font::SM))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(palette.text_secondary))
                .hover(|style| style.text_color(rgba(palette.text_primary)))
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_dim_panel(cx)))
                .child(Icon::new(icon).size(px(size::ICON_SM)))
                .child(label)
        };

        let mut card = div()
            .flex()
            .flex_col()
            .rounded(px(radius::MD))
            .border_1()
            .border_color(rgba(palette.border_default))
            .bg(rgba(palette.surface_card))
            .shadow_md()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        if !open {
            card = card.child(head(
                t!("worldPreview.dimensions").to_string(),
                IconName::Layers,
                "world-dims-expand",
                cx,
            ));
        } else {
            let mut row = div()
                .flex()
                .items_center()
                .gap(px(spacing::N4))
                .pl(px(spacing::N8))
                .pr(px(spacing::N4))
                .py(px(spacing::N6));
            for (index, id) in dims.iter().take(3).enumerate() {
                row = row.child(self.world_dim_button(index, id, dimension, cx));
            }
            if dims.len() > 3 {
                row = row.child(
                    icon_action(
                        self,
                        "world-dims-more",
                        IconName::Ellipsis,
                        IconActionTone::Neutral,
                        24.,
                        cx,
                    )
                    .on_click(
                        cx.listener(|this, _, _, cx| this.worldmap_toggle_extra_dimensions(cx)),
                    ),
                );
            }
            row = row.child(
                icon_action(
                    self,
                    "world-dims-collapse",
                    IconName::ChevronUp,
                    IconActionTone::Neutral,
                    22.,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_dim_panel(cx))),
            );
            card = card.child(row);
            if dims_more && dims.len() > 3 {
                let mut extra = div()
                    .flex()
                    .flex_wrap()
                    .gap(px(spacing::N4))
                    .px(px(spacing::N8))
                    .pb(px(spacing::N8));
                for (offset, id) in dims.iter().skip(3).enumerate() {
                    extra = extra.child(self.world_dim_button(3 + offset, id, dimension, cx));
                }
                card = card.child(extra);
            }
        }

        let card = card.with_animation(
            SharedString::from(if open {
                "world-dims-open"
            } else {
                "world-dims-close"
            }),
            Animation::new(motion::FAST).with_easing(motion::ease),
            move |el, delta| el.opacity(delta),
        );
        div()
            .absolute()
            .top(px(spacing::N12))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(card)
            .into_any_element()
    }

    fn world_dim_button(
        &self,
        index: usize,
        id: &str,
        dimension: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let palette = self.palette;
        let active = dimension == id;
        div()
            .id(SharedString::from(format!("world-dim-{index}")))
            .flex_none()
            .max_w(px(180.))
            .truncate()
            .px(px(spacing::N8))
            .py(px(spacing::N5))
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(if active {
                palette.brand
            } else {
                palette.border_default
            }))
            .bg(rgba(if active {
                palette.brand_bg
            } else {
                color::TRANSPARENT
            }))
            .text_size(px(font::SM))
            .text_color(rgba(if active {
                palette.brand
            } else {
                palette.text_secondary
            }))
            .cursor_pointer()
            .hover(|style| style.border_color(rgba(palette.border_strong)))
            .on_click(cx.listener(move |this, _, _, cx| this.worldmap_set_dimension(index, cx)))
            .child(self.maps.world.dimension_label(id))
            .into_any_element()
    }

    /// 左上角管理浮层：玩家标点 / 最大 Y / 显示 / 数据。
    fn world_config_panel(&self, open: bool, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let state = &self.maps.world;
        let header = div()
            .id("world-config-toggle")
            .flex()
            .items_center()
            .gap(px(spacing::N6))
            .px(px(spacing::N10))
            .py(px(spacing::N6))
            .cursor_pointer()
            .text_size(px(font::SM))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgba(palette.text_secondary))
            .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_config(cx)))
            .child(Icon::new(IconName::Settings2).size(px(size::ICON_SM)))
            .child(t!("worldPreview.manage").to_string())
            .child(
                Icon::new(if open {
                    IconName::ChevronLeft
                } else {
                    IconName::ChevronRight
                })
                .size(px(size::ICON_XS))
                .text_color(rgba(palette.text_tertiary)),
            );
        let mut card = div()
            .absolute()
            .top(px(spacing::N12))
            .left(px(spacing::N14))
            .flex()
            .flex_col()
            .rounded(px(radius::MD))
            .border_1()
            .border_color(rgba(palette.border_default))
            .bg(rgba(palette.surface_card))
            .shadow_md()
            .overflow_hidden()
            // 配置内滚动到边界时不要把滚轮继续传给页面/地图。
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        let mut body = div()
            .id("world-config-body")
            .flex()
            .flex_col()
            .gap(px(spacing::N10))
            .p(px(spacing::N10))
            .pt(px(spacing::N2))
            .max_h(px(340.))
            .overflow_y_scroll();

        // 玩家标点
        body = body.child(section_label(self, t!("worldPreview.players").to_string()));
        body = body.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(font::XXS))
                .text_color(rgba(palette.text_tertiary))
                .child(format!("{} / 5", state.selected_players.len())),
        );
        if state.players_loading {
            body = body.child(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("worldPreview.playersLoading").to_string()),
            );
        } else if state.players.is_empty() {
            body = body.child(
                div()
                    .text_size(px(font::XS))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("worldPreview.playersEmpty").to_string()),
            );
        } else {
            let mut list = div().flex().flex_col().gap(px(spacing::N2));
            for player in &state.players {
                let checked = state.selected_players.contains(&player.uuid);
                let uuid = player.uuid.clone();
                let label = format!(
                    "{}  ·  {}  ({}, {})",
                    player.name,
                    state.dimension_label(&player.dimension),
                    player.x.round() as i32,
                    player.z.round() as i32
                );
                list = list.child(
                    controls::check_toggle(
                        self,
                        SharedString::from(format!("world-player-{}", player.uuid)),
                        checked,
                        label,
                        cx,
                    )
                    .w_full()
                    .text_size(px(font::XS))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.worldmap_toggle_player(uuid.clone(), cx)
                    })),
                );
            }
            body = body.child(list);
        }

        // 最大 Y
        let minus = icon_action(
            self,
            "world-y-minus",
            IconName::Minus,
            IconActionTone::Neutral,
            size::ICON_BOX,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_step_max_y(-MAX_Y_STEP, cx)));
        let plus = icon_action(
            self,
            "world-y-plus",
            IconName::Plus,
            IconActionTone::Neutral,
            size::ICON_BOX,
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_step_max_y(MAX_Y_STEP, cx)));
        body = body.child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(font::XS))
                        .text_color(rgba(palette.text_tertiary))
                        .child(format!("{}: {}", t!("worldPreview.maxY"), state.max_y)),
                )
                .child(minus)
                .child(plus),
        );

        // 显示
        body = body.child(section_label(self, t!("worldPreview.display").to_string()));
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
        body = body.child(section_label(self, t!("worldPreview.data").to_string()));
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

        card = card
            .w(px(if open { 252. } else { 90. }))
            .child(header)
            .child(
                Collapsible::new()
                    .open(open)
                    .motion_id("world-config-reveal")
                    .content(body),
            );
        card.into_any_element()
    }

    /// 底部居中坐标浮层。
    fn world_coordinate_panel(&self, open: bool, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let state = &self.maps.world;
        let hover = state.hover.as_ref();
        let coords = match hover {
            Some(hover) => format!("X: {}, Z: {}", hover.x, hover.z),
            None => "X: —, Z: —".to_string(),
        };
        let compact = match hover {
            Some(hover) => format!("({}, {})", hover.x, hover.z),
            None => t!("worldPreview.coordinates").to_string(),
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

        let mut card = div()
            .flex()
            .flex_col()
            .max_w(px(600.))
            .rounded(px(radius::MD))
            .border_1()
            .border_color(rgba(palette.border_default))
            .bg(rgba(palette.surface_card))
            .shadow_md()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        if open {
            card = card.min_w(px(280.));
        }

        let main: AnyElement = if !open {
            div()
                .id("world-coord-expand")
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .px(px(spacing::N10))
                .py(px(spacing::N6))
                .cursor_pointer()
                .text_size(px(font::XS))
                .text_color(rgba(palette.text_secondary))
                .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_coord(cx)))
                .child(Icon::new(IconName::MapPin).size(px(size::ICON_SM)))
                .child(compact)
                .into_any_element()
        } else {
            let copy = icon_action(
                self,
                "world-copy-coords",
                IconName::Copy,
                IconActionTone::Neutral,
                size::ICON_BOX,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.worldmap_copy_coords(cx)));
            let collapse = icon_action(
                self,
                "world-coord-collapse",
                IconName::ChevronDown,
                IconActionTone::Neutral,
                size::ICON_BOX,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.worldmap_toggle_coord(cx)));
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .px(px(spacing::N12))
                .py(px(spacing::N6))
                .child(
                    div()
                        .flex_1()
                        .font_family("Consolas")
                        .text_size(px(font::SM))
                        .text_color(rgba(palette.text_primary))
                        .child(coords),
                )
                .child(copy)
                .child(collapse)
                .into_any_element()
        };
        let biome_row = div()
            .px(px(spacing::N12))
            .pb(px(spacing::N6))
            .text_size(px(font::XXS))
            .text_color(rgba(palette.text_tertiary))
            .child(biome);
        let card = card.child(main).child(
            Collapsible::new()
                .open(open)
                .motion_id("world-coord-reveal")
                .content(biome_row),
        );

        div()
            .absolute()
            .bottom(px(spacing::N12))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(card)
            .into_any_element()
    }
}

fn section_label(shell: &Shell, label: String) -> AnyElement {
    div()
        .pt(px(spacing::N2))
        .text_size(px(font::XXS))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgba(shell.palette.text_tertiary))
        .child(label)
        .into_any_element()
}

/// 无可切换世界时，整条控件直接打开文件夹选择（对齐旧版 MapFolderTool）。
fn pick_world_button(
    shell: &Shell,
    label: String,
    placeholder: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let palette = shell.palette;
    div()
        .id("world-pick")
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .h(px(size::CONTROL_H))
        .px(px(spacing::N10))
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgba(palette.border_strong))
        .bg(rgba(palette.surface_card))
        .cursor_pointer()
        .hover(|style| style.border_color(rgba(palette.brand)))
        .on_click(cx.listener(|this, _, _, cx| this.worldmap_pick_folder(cx)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .truncate()
                .text_size(px(font::BASE))
                .text_color(rgba(if placeholder {
                    palette.text_tertiary
                } else {
                    palette.text_primary
                }))
                .child(label),
        )
        .child(
            Icon::new(IconName::FolderOpen)
                .size(px(size::ICON_XS))
                .text_color(rgba(palette.text_tertiary)),
        )
        .into_any_element()
}
