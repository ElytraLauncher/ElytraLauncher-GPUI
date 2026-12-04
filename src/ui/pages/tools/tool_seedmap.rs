//! 工具箱：种子地图（群系瓦片 + 结构/史莱姆查找）。

use std::rc::Rc;

use crate::ui::ds::icon::IconName;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::maps::seedmap::{FIND_STRUCTURES, LEGEND, SeedFindResult};
use crate::app::maps::{MapCamera, MapPaintOverlay, TileSource};
use crate::mc::biomes_data::{biome_label, structure_color};
use crate::ui::components::controls;
use crate::ui::components::map_canvas::map_canvas;
use crate::ui::ds::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::ds::surface::{Surface, hover_row};
use crate::ui::ds::tag::{Tag, TagTone};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::theme::*;

use super::panels::{map_empty, map_zoom_controls};

const SEED_MIN_W: f32 = 220.0;
const MAP_MIN_H: f32 = 260.0;
const COORDS_MIN_W: f32 = 88.0;
const STATUS_MIN_W: f32 = 240.0;
const STATUS_MAX_W: f32 = 340.0;
const STATUS_MAX_H: f32 = 300.0;
const LEGEND_DOT_SIZE: f32 = 7.0;

impl Shell {
    pub(crate) fn tool_seedmap_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.maps.seedmap;
        let seed_value = self
            .tools
            .tool_seed_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let applied = state.applied.clone();

        let version_options: Vec<(String, String)> = state
            .versions
            .iter()
            .map(|version| (version.id.clone(), version.label.clone()))
            .collect();
        let version_select = controls::select_field(
            self,
            "seedmap-version",
            state.version.clone(),
            version_options,
            Rc::new(|index, this, cx| this.seedmap_set_version(index, cx)),
            cx,
        );
        let open = action_button(
            "seedmap-open",
            None,
            t!("tools.seedmap.view").to_string(),
            ButtonTone::Secondary,
            ButtonSize::Md,
            seed_value.is_empty(),
            cx,
        )
        .text_size(px(font::BASE))
        .px(px(spacing::N16))
        .on_click(cx.listener(|this, _, _, cx| this.seedmap_open(cx)));

        let mut bar = div()
            .flex()
            .items_end()
            .gap(px(spacing::N8))
            .w_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .flex_1()
                    .min_w(px(SEED_MIN_W))
                    .child(
                        Text::new(t!("tools.seedmap.seedLabel").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs),
                    )
                    .child(controls::text_field(self, &self.tools.tool_seed_input)),
            )
            .child(labelled(
                self,
                t!("tools.seedmap.versionLabel").to_string(),
                px(150.),
                version_select,
            ))
            .child(div().flex_none().child(open));

        if let Some(resolved) = &state.resolved
            && !resolved.exact
        {
            bar = bar.child(
                Text::new(
                    t!(
                        "tools.seedmap.approx",
                        version = resolved.version.clone(),
                        family = resolved.family.clone()
                    )
                    .to_string(),
                )
                .tone(TextTone::Warning)
                .size(TextSize::Xs)
                .w_full(),
            );
        }

        let mode_label = if state.find_mode == 1 {
            t!("tools.seedmap.slimeMode").to_string()
        } else {
            t!("tools.seedmap.structureMode").to_string()
        };
        let mode_select = controls::select_field(
            self,
            "seedmap-mode",
            mode_label,
            vec![
                (
                    "structure".to_string(),
                    t!("tools.seedmap.structureMode").to_string(),
                ),
                (
                    "slime".to_string(),
                    t!("tools.seedmap.slimeMode").to_string(),
                ),
            ],
            Rc::new(|index, this, cx| this.seedmap_set_mode(index, cx)),
            cx,
        );
        let mut find_bar = div()
            .flex()
            .items_end()
            .gap(px(spacing::N8))
            .flex_wrap()
            .w_full()
            .child(labelled(
                self,
                t!("tools.seedmap.typeLabel").to_string(),
                px(112.),
                mode_select,
            ));
        if state.find_mode == 0 {
            let kind = state.structure_kind();
            let options: Vec<(String, String)> = FIND_STRUCTURES
                .iter()
                .map(|kind| {
                    (
                        (*kind).to_string(),
                        t!(format!("tools.seedmap.structures.{kind}")).to_string(),
                    )
                })
                .collect();
            let kind_select = controls::select_field(
                self,
                "seedmap-structure",
                t!(format!("tools.seedmap.structures.{kind}")).to_string(),
                options,
                Rc::new(|picked, this, cx| this.seedmap_set_structure(picked, cx)),
                cx,
            );
            find_bar = find_bar.child(labelled(
                self,
                t!("tools.seedmap.structureLabel").to_string(),
                px(150.),
                kind_select,
            ));
        }
        let radius_label = match state.radius() {
            1000 => "1k",
            20000 => "20k",
            _ => "5k",
        };
        let radius_select = controls::select_field(
            self,
            "seedmap-radius",
            radius_label.to_string(),
            vec![
                ("1000".to_string(), "1k".to_string()),
                ("5000".to_string(), "5k".to_string()),
                ("20000".to_string(), "20k".to_string()),
            ],
            Rc::new(|index, this, cx| this.seedmap_set_radius(index, cx)),
            cx,
        );
        find_bar = find_bar
            .child(labelled(
                self,
                t!("tools.seedmap.radiusLabel").to_string(),
                px(84.),
                radius_select,
            ))
            .child(
                action_button(
                    "seedmap-find",
                    Some(IconName::Search),
                    if state.find_busy {
                        t!("tools.seedmap.finding").to_string()
                    } else {
                        t!("tools.seedmap.findAction").to_string()
                    },
                    ButtonTone::Secondary,
                    ButtonSize::Md,
                    applied.is_none() || state.find_busy,
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.seedmap_find(cx))),
            )
            .child(
                action_button(
                    "seedmap-reset",
                    Some(IconName::RotateCcw),
                    t!("tools.seedmap.reset").to_string(),
                    ButtonTone::Secondary,
                    ButtonSize::Md,
                    state.results.is_empty(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| this.seedmap_clear_find(cx))),
            );

        let map = if let Some(applied) = applied {
            let view = state.view.clone();
            let overlay = MapPaintOverlay {
                grid: false,
                chunk_borders: false,
                slime: state.show_slime,
            };
            let source = TileSource::Seed {
                family: applied.family.clone(),
                seed: applied.seed,
            };
            let hover = Rc::new(
                |this: &mut Shell, block: Option<(i32, i32)>, cx: &mut Context<Shell>| {
                    this.seedmap_hover(block, cx);
                },
            );
            let canvas = map_canvas(
                SharedString::from("seedmap-canvas"),
                &view,
                source,
                None,
                overlay,
                rgba(color::TRANSPARENT).into(),
                hover,
                cx,
            );
            let camera = view.camera();
            let bounds = view.viewport_bounds();
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let markers: Vec<AnyElement> = if width > 0.0 && height > 0.0 {
                view.structures()
                    .into_iter()
                    .take(600)
                    .filter_map(|(kind, x, z)| {
                        let sx = width / 2.0 + (x as f32 - camera.x) * camera.scale;
                        let sy = height / 2.0 + (z as f32 - camera.z) * camera.scale;
                        (sx >= -8.0 && sy >= -8.0 && sx <= width + 8.0 && sy <= height + 8.0).then(
                            || {
                                div()
                                    .absolute()
                                    .left(px(sx - 4.0))
                                    .top(px(sy - 4.0))
                                    .size(px(size::STATUS_DOT))
                                    .rounded_full()
                                    .bg(rgba(structure_color(&kind)))
                                    .border_1()
                                    .border_color(rgba(color::OVERLAY_35))
                                    .into_any_element()
                            },
                        )
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let results = state.results.clone();
            let loading = view.pending_len();
            let status = state.status.clone();
            Surface::outline()
                .relative()
                .flex_1()
                .min_h(px(MAP_MIN_H))
                .w_full()
                .overflow_hidden()
                .child(canvas)
                .children(markers)
                .child(
                    div()
                        .absolute()
                        .left(px(spacing::N8))
                        .top(px(spacing::N8))
                        .child(map_zoom_controls(
                            self,
                            &view,
                            "seedmap",
                            Some(MapCamera {
                                x: 0.0,
                                z: 0.0,
                                scale: 0.25,
                            }),
                            false,
                            cx,
                        )),
                )
                .children(seed_results_panel(self, &results, cx))
                .children(status.map(|status| {
                    div()
                        .absolute()
                        .left(px(spacing::N8))
                        .bottom(px(spacing::N8))
                        .child(Tag::tone(status, TagTone::Neutral))
                }))
                .children((loading > 0).then(|| {
                    div()
                        .absolute()
                        .right(px(spacing::N10))
                        .bottom(px(spacing::N8))
                        .child(Tag::tone(
                            t!("tools.seedmap.loading").to_string(),
                            TagTone::Neutral,
                        ))
                }))
                .into_any_element()
        } else {
            Surface::outline()
                .flex_1()
                .min_h(px(MAP_MIN_H))
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .child(map_empty(
                    self,
                    IconName::Map,
                    t!("tools.seedmap.empty").to_string(),
                    t!("tools.seedmap.emptySub").to_string(),
                ))
                .into_any_element()
        };

        let hover = state.hover.as_ref();
        let coords = match hover {
            Some(hover) => format!("X: {}, Z: {}", hover.x, hover.z),
            None => "X: —, Z: —".to_string(),
        };
        let biome = match hover {
            Some(hover) if hover.pending => t!("tools.seedmap.loading").to_string(),
            Some(hover) => hover
                .biome
                .as_deref()
                .map(biome_label)
                .unwrap_or_else(|| t!("tools.seedmap.unknownBiome").to_string()),
            None => t!("tools.seedmap.hoverHint").to_string(),
        };
        let mut legend = div().flex().items_center().gap(px(spacing::N6)).flex_wrap();
        for kind in LEGEND {
            legend = legend.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N4))
                    .child(
                        div()
                            .size(px(LEGEND_DOT_SIZE))
                            .rounded_full()
                            .bg(rgba(structure_color(kind))),
                    )
                    .child(
                        Text::new(t!(format!("tools.seedmap.structures.{kind}")).to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xxs),
                    ),
            );
        }
        let footer = div()
            .flex()
            .items_center()
            .gap(px(spacing::N8))
            .w_full()
            .child(
                Text::new(coords)
                    .tone(TextTone::Secondary)
                    .size(TextSize::Xs)
                    .min_w(px(COORDS_MIN_W))
                    .font_family("Consolas"),
            )
            .child(
                Text::new(biome)
                    .tone(TextTone::Secondary)
                    .size(TextSize::Xs)
                    .flex_none()
                    .whitespace_nowrap(),
            )
            .child(div().flex_1())
            .child(legend);

        div()
            .flex()
            .flex_col()
            .gap(px(spacing::N10))
            .size_full()
            .h_full()
            .min_w(px(0.))
            .min_h_0()
            .child(bar)
            .child(find_bar)
            .child(map)
            .child(footer)
            .into_any_element()
    }
}

fn seed_results_panel(
    _shell: &Shell,
    results: &[SeedFindResult],
    cx: &mut Context<Shell>,
) -> Option<AnyElement> {
    if results.is_empty() {
        return None;
    }
    let rows: Vec<AnyElement> = results
        .iter()
        .map(|result| {
            let label = if result.kind == "slime" {
                format!(
                    "{} ({}, {})",
                    t!("tools.seedmap.chunkLabel"),
                    result.x.div_euclid(16),
                    result.z.div_euclid(16)
                )
            } else {
                t!(format!("tools.seedmap.structures.{}", result.kind)).to_string()
            };
            let x = result.x;
            let z = result.z;
            hover_row(SharedString::from(format!("seedmap-result-{x}-{z}")), cx)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(spacing::N8))
                .px(px(spacing::N8))
                .py(px(spacing::N4))
                .rounded(px(radius::XS))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.seedmap_focus(x, z, cx);
                }))
                .child(
                    Text::new(label)
                        .tone(TextTone::Primary)
                        .size(TextSize::Xs)
                        .flex_1()
                        .min_w(px(0.))
                        .truncate(),
                )
                .child(
                    Text::new(format!("({}, {})", result.x, result.z))
                        .tone(TextTone::Tertiary)
                        .size(TextSize::Xxs)
                        .flex_none(),
                )
                .child(
                    Text::new(
                        t!("tools.seedmap.blocksAway", n = result.distance.to_string()).to_string(),
                    )
                    .tone(TextTone::Tertiary)
                    .size(TextSize::Xxs)
                    .flex_none(),
                )
                .into_any_element()
        })
        .collect();
    Some(
        Surface::card()
            .absolute()
            .top(px(spacing::N8))
            .right(px(spacing::N8))
            .w(relative(0.32))
            .min_w(px(STATUS_MIN_W))
            .max_w(px(STATUS_MAX_W))
            .max_h(px(STATUS_MAX_H))
            .shadow_lg()
            .p(px(spacing::N6))
            .flex()
            .flex_col()
            .gap(px(spacing::N2))
            .child(
                Text::new(t!("tools.seedmap.results", n = results.len().to_string()).to_string())
                    .tone(TextTone::Secondary)
                    .size(TextSize::Xs)
                    .weight(FontWeight::SEMIBOLD)
                    .px(px(spacing::N6))
                    .py(px(spacing::N4)),
            )
            .child(
                div()
                    .id("seedmap-results-scroll")
                    .flex()
                    .flex_col()
                    .overflow_y_scroll()
                    .children(rows),
            )
            .into_any_element(),
    )
}

fn labelled(_shell: &Shell, label: String, width: Pixels, control: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::N4))
        .w(width)
        .flex_none()
        .child(Text::new(label).tone(TextTone::Tertiary).size(TextSize::Xs))
        .child(control)
        .into_any_element()
}
