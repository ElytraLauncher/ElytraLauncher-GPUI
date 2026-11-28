//! 皮肤衣柜页：左侧 3D 舞台，右侧皮肤 / 披风衣柜（对齐 Tauri SkinStudio）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::*;
use rust_i18n::t;
use std::sync::Arc;

use crate::app::skin::studio::{StudioCape, StudioPhase, StudioSelection};
use crate::app::{AuthMode, Shell};
use crate::ui::components::button::{ButtonSize, ButtonTone, action_button};
use crate::ui::components::dialog::{self, DialogSpec};
use crate::ui::components::empty::{EmptyState, empty_state};
use crate::ui::components::feedback::loading_line;
use crate::ui::components::tooltip::TooltipExt;
use crate::ui::motion::HoverConfig;
use crate::ui::skin::avatar::head_from_base64;
use crate::ui::theme::*;

const STUDIO_CARD_H: f32 = 186.0;

impl Shell {
    pub(crate) fn skins_page(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_row()
            .w_full()
            .min_w(px(0.0))
            .h_full()
            .min_h_0()
            .child(self.studio_stage(cx))
            .child(self.studio_wardrobe(cx))
            .into_any_element()
    }

    fn studio_premium(&self) -> bool {
        self.accounts.auth_mode == AuthMode::Premium && self.accounts.ms_account.is_some()
    }

    fn studio_stage(&self, cx: &mut Context<Self>) -> AnyElement {
        let studio = &self.skin.studio;
        let stage_bg = lerp_color(self.palette.surface_page, self.palette.brand, 0.04);
        let top_glow = lerp_color(stage_bg, self.palette.brand, 0.08);
        let content: AnyElement = if let Some(image) = studio.preview.clone() {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    img(ImageSource::Render(image))
                        .size_full()
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element()
        } else if studio.phase == StudioPhase::Loading {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spacing::N10))
                .child(Spinner::new())
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("skin.studio.loadingPreview").to_string()),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(spacing::N6))
                .child(
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_secondary))
                        .child(t!("skin.studio.emptyPreview").to_string()),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("skin.studio.emptyPreviewHint").to_string()),
                )
                .into_any_element()
        };

        let slim = studio.current_slim();
        let type_tag = div()
            .absolute()
            .top(px(spacing::N12))
            .left(px(spacing::N12))
            .px(px(spacing::N10))
            .py(px(spacing::N3))
            .rounded_full()
            .border_1()
            .border_color(rgba(if slim {
                self.palette.brand
            } else {
                self.palette.border_default
            }))
            .bg(rgba(if slim {
                self.palette.brand_bg
            } else {
                self.palette.surface_card
            }))
            .text_size(px(font::SM))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgba(if slim {
                self.palette.brand
            } else {
                self.palette.text_secondary
            }))
            .child(
                t!(if slim {
                    "skin.studio.model.slim"
                } else {
                    "skin.studio.model.classic"
                })
                .to_string(),
            );

        let fab = |id: &'static str, icon: IconName, cx: &mut Context<Self>| {
            self.hoverable(
                SharedString::from(format!("studio-fab-{id}")),
                HoverConfig::new()
                    .bg(self.palette.surface_card, self.palette.brand_bg)
                    .border(self.palette.border_default, self.palette.brand)
                    .fg(self.palette.text_secondary, self.palette.brand)
                    .radius(radius::SM),
                cx,
            )
            .size(px(30.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::SM))
            .border_1()
            .border_color(rgba(self.palette.border_default))
            .bg(rgba(self.palette.surface_card))
            .shadow_sm()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(Icon::new(icon).size(px(size::ICON_SM)))
        };
        let reset = fab("reset", IconName::RotateCcw, cx)
            .tip(t!("skin.studio.resetView"))
            .on_click(cx.listener(|this, _, _, cx| this.studio_reset_view(cx)));
        let refresh = fab("refresh", IconName::RefreshCw, cx)
            .tip(t!("skin.studio.refreshTooltip"))
            .on_click(cx.listener(|this, _, _, cx| this.refresh_studio(cx)));
        let export = fab("export", IconName::Download, cx)
            .tip(t!("skin.studio.exportTooltip"))
            .on_click(cx.listener(|this, _, _, cx| this.studio_export(cx)));
        let mut actions = div()
            .absolute()
            .top(px(spacing::N12))
            .right(px(spacing::N12))
            .flex()
            .flex_col()
            .items_end()
            .gap(px(spacing::N6))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(reset)
            .child(refresh)
            .child(export);
        if studio.selected_local().is_some() {
            let busy = studio.apply_busy;
            let label = if busy {
                t!("skin.studio.applying").to_string()
            } else {
                t!("skin.studio.apply").to_string()
            };
            let mut apply = self
                .hoverable(
                    "studio-apply",
                    HoverConfig::new()
                        .bg(self.palette.brand, self.palette.brand_dark)
                        .fg(self.palette.text_inverse, self.palette.text_inverse)
                        .radius(radius::SM),
                    cx,
                )
                .flex_none()
                .flex()
                .items_center()
                .gap(px(spacing::N5))
                .h(px(30.0))
                .px(px(spacing::N11))
                .rounded(px(radius::SM))
                .bg(rgba(self.palette.brand))
                .text_size(px(font::SM))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba(self.palette.text_inverse))
                .shadow_sm()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(Icon::new(IconName::Check).size(px(size::ICON_SM)))
                .child(label);
            if studio.can_apply() {
                apply = apply
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.studio_apply_selected(cx)));
            } else {
                apply = apply.opacity(0.45);
            }
            actions = actions.child(apply);
        }

        let anim_labels = [
            t!("skin.studio.anim.none").to_string(),
            t!("skin.studio.anim.idle").to_string(),
            t!("skin.studio.anim.walk").to_string(),
        ];
        let mut anim_buttons = div()
            .flex()
            .items_center()
            .gap(px(spacing::N2))
            .p(px(spacing::N3))
            .rounded(px(radius::SM))
            .bg(rgba(self.palette.surface_card))
            .shadow_sm()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        for (index, label) in anim_labels.into_iter().enumerate() {
            let active = studio.animation == index;
            anim_buttons = anim_buttons.child(
                self.hoverable(
                    SharedString::from(format!("studio-anim-{index}")),
                    HoverConfig::new()
                        .bg(
                            if active {
                                self.palette.brand_bg
                            } else {
                                color::TRANSPARENT
                            },
                            self.palette.surface_hover,
                        )
                        .fg(
                            if active {
                                self.palette.brand
                            } else {
                                self.palette.text_secondary
                            },
                            self.palette.text_primary,
                        )
                        .radius(radius::SM),
                    cx,
                )
                .px(px(spacing::N10))
                .py(px(spacing::N4))
                .rounded(px(radius::SM))
                .text_size(px(font::SM))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_studio_animation(index, cx);
                }))
                .child(label),
            );
        }
        let anim_layer = div()
            .absolute()
            .bottom(px(spacing::N14))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(anim_buttons);

        let stage =
            div()
                .relative()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .p(px(spacing::N16))
                .overflow_hidden()
                .bg(rgba(stage_bg))
                .capture_any_mouse_down(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if event.button == MouseButton::Left {
                        this.studio_begin_drag(event.position, cx);
                    }
                }))
                .child(div().absolute().top_0().left_0().right_0().h(px(320.0)).bg(
                    linear_gradient(
                        180.0,
                        LinearColorStop {
                            color: rgba(top_glow).into(),
                            percentage: 0.0,
                        },
                        LinearColorStop {
                            color: rgba(color::TRANSPARENT).into(),
                            percentage: 1.0,
                        },
                    ),
                ))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .p(px(spacing::N16))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(content),
                )
                .child(type_tag)
                .child(actions)
                .child(anim_layer);

        let dragging = studio.dragging;
        let mut stage_interactive = stage
            .cursor_grab()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.skin.studio.dragging {
                    this.studio_drag(event.position, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.studio_end_drag(cx);
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                let delta = match event.delta {
                    ScrollDelta::Lines(point) => point.y,
                    ScrollDelta::Pixels(point) => f32::from(point.y) / 40.0,
                };
                if delta.abs() < f32::EPSILON {
                    return;
                }
                let factor = if delta > 0.0 { 1.1 } else { 1.0 / 1.1 };
                this.studio_zoom_by(factor, cx);
                cx.stop_propagation();
            }))
            .on_pinch(cx.listener(|this, event: &PinchEvent, _, cx| {
                this.studio_zoom_by((1.0 + event.delta).clamp(0.5, 2.0), cx);
            }));
        if dragging {
            stage_interactive = stage_interactive.cursor_grabbing();
        }

        div()
            .relative()
            .w(relative(0.38))
            .h_full()
            .min_h_0()
            .min_w(px(size::SKIN_STAGE_MIN_W))
            .max_w(px(size::SKIN_STAGE_MAX_W))
            .flex_none()
            .border_r_1()
            .border_color(rgba(self.palette.border_default))
            .bg(rgba(stage_bg))
            .rounded_bl(self.window_corners.bottom_left)
            .overflow_hidden()
            .child(stage_interactive)
            .into_any_element()
    }

    fn studio_wardrobe(&self, cx: &mut Context<Self>) -> AnyElement {
        let studio = &self.skin.studio;
        let premium = self.studio_premium();

        let tab =
            |index: usize, icon: IconName, label: String, active: bool, cx: &mut Context<Self>| {
                self.hoverable(
                    SharedString::from(format!("studio-tab-{index}")),
                    HoverConfig::new()
                        .bg(
                            if active {
                                self.palette.surface_card
                            } else {
                                color::TRANSPARENT
                            },
                            self.palette.surface_hover,
                        )
                        .fg(
                            if active {
                                self.palette.brand
                            } else {
                                self.palette.text_secondary
                            },
                            self.palette.text_primary,
                        )
                        .radius(radius::SM),
                    cx,
                )
                .flex()
                .items_center()
                .gap(px(spacing::N6))
                .px(px(spacing::N12))
                .py(px(spacing::N5))
                .rounded(px(radius::SM))
                .text_size(px(font::BASE))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.skin.studio.tab = index;
                    cx.notify();
                }))
                .child(Icon::new(icon).size(px(size::ICON_SM)))
                .child(label)
            };
        let tabs = div()
            .flex()
            .items_center()
            .gap(px(spacing::N2))
            .p(px(spacing::N2))
            .rounded(px(radius::SM))
            .bg(rgba(self.palette.surface_hover))
            .child(tab(
                0,
                IconName::Shirt,
                t!("skin.studio.tabSkins").to_string(),
                studio.tab == 0,
                cx,
            ))
            .child(tab(
                1,
                IconName::Wind,
                t!("skin.studio.tabCapes").to_string(),
                studio.tab == 1,
                cx,
            ));

        let mut seen = std::collections::HashSet::new();
        if !studio.official_skin.is_empty() {
            seen.insert(studio.official_skin.clone());
        }
        let local_entries: Vec<&elytra_domain::auth::skins::LocalSkinView> = studio
            .local
            .iter()
            .filter(|item| item.skin.is_empty() || seen.insert(item.skin.clone()))
            .collect();
        let count = local_entries.len();
        let right_label = if studio.tab == 0 {
            (count > 0).then(|| t!("skin.studio.favorites", count = count.to_string()).to_string())
        } else if premium && !studio.capes.is_empty() {
            Some(
                if studio.capes.iter().any(|cape| cape.active) {
                    t!("skin.studio.equipped")
                } else {
                    t!("skin.studio.notEquipped")
                }
                .to_string(),
            )
        } else {
            None
        };
        let header = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(spacing::N12))
            .px(px(spacing::N16))
            .py(px(spacing::N9))
            .border_b_1()
            .border_color(rgba(self.palette.border_default))
            .child(tabs)
            .children(right_label.map(|label| {
                div()
                    .text_size(px(font::SM))
                    .text_color(rgba(self.palette.text_tertiary))
                    .child(label)
            }));

        let body: AnyElement =
            if studio.phase == StudioPhase::Loading && (studio.tab == 0 || premium) {
                let loading_label = if studio.tab == 0 {
                    t!("skin.studio.loadingSkins").to_string()
                } else {
                    t!("skin.studio.loadingCapes").to_string()
                };
                div()
                    .flex_1()
                    .w_full()
                    .min_h(px(160.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(loading_line(self, loading_label))
                    .into_any_element()
            } else if studio.tab == 0 {
                let mut cards: Vec<AnyElement> = Vec::new();
                let selected_key = match &studio.selected {
                    StudioSelection::Official => "official".to_string(),
                    StudioSelection::Local(id) => {
                        if local_entries.iter().any(|item| &item.id == id) {
                            id.clone()
                        } else {
                            "official".to_string()
                        }
                    }
                };
                if !studio.official_skin.is_empty() {
                    cards.push(self.studio_skin_card(
                        "official",
                        &studio.official_skin,
                        studio.official_model.eq_ignore_ascii_case("slim"),
                        None,
                        selected_key == "official",
                        cx,
                    ));
                }
                for item in &local_entries {
                    let slim = item.variant.eq_ignore_ascii_case("SLIM");
                    cards.push(self.studio_skin_card(
                        &item.id,
                        &item.skin,
                        slim,
                        Some(item.id.clone()),
                        selected_key == item.id,
                        cx,
                    ));
                }
                cards.push(
                    self.hoverable(
                        "studio-upload-card",
                        HoverConfig::new()
                            .bg(color::TRANSPARENT, self.palette.brand_bg)
                            .border(self.palette.border_strong, self.palette.brand)
                            .fg(self.palette.text_secondary, self.palette.brand)
                            .radius(radius::MD),
                        cx,
                    )
                    .w_full()
                    .h(px(STUDIO_CARD_H))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(spacing::N8))
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_dashed()
                    .border_color(rgba(self.palette.border_strong))
                    .bg(rgba(color::TRANSPARENT))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.studio_pick_skin(cx)))
                    .child(
                        div()
                            .size(px(44.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius::FULL))
                            .border_1()
                            .border_dashed()
                            .border_color(rgba(self.palette.border_strong))
                            .child(Icon::new(IconName::Plus).size(px(size::ICON_BOX))),
                    )
                    .child(
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.text_secondary))
                            .child(t!("skin.studio.uploadLocal").to_string()),
                    )
                    .into_any_element(),
                );
                let grid = div()
                    .id("studio-skin-grid")
                    .grid()
                    .grid_cols(3)
                    .gap(px(spacing::N12))
                    .max_h(px(STUDIO_CARD_H * 2.0 + spacing::N12))
                    .overflow_y_scrollbar()
                    .children(cards);
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .p(px(spacing::N16))
                    .pt(px(spacing::N14))
                    .pb(px(spacing::N18))
                    .child(grid)
                    .children(studio.local_error.clone().map(|error| {
                        div()
                            .text_size(px(font::SM))
                            .text_color(rgba(self.palette.danger))
                            .child(error)
                    }))
                    .into_any_element()
            } else if premium {
                let cape_label = |cape: &StudioCape| {
                    if cape.alias.is_empty() {
                        cape.id.chars().take(8).collect::<String>()
                    } else {
                        cape.alias.clone()
                    }
                };
                let mut cards: Vec<AnyElement> = Vec::new();
                cards.push(self.studio_cape_card(
                    "",
                    t!("skin.studio.noCape").to_string(),
                    None,
                    studio.selected_cape.is_empty(),
                    cx,
                ));
                for cape in &studio.capes {
                    cards.push(self.studio_cape_card(
                        &cape.id,
                        cape_label(cape),
                        cape.thumb.clone(),
                        studio.selected_cape == cape.id,
                        cx,
                    ));
                }
                if studio.capes.is_empty() {
                    div()
                        .flex_1()
                        .min_h(px(120.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .p(px(spacing::N20))
                        .child(empty_state(
                            self,
                            EmptyState::panel(t!("skin.studio.noCapes").to_string(), 120.0)
                                .icon(IconName::Wind)
                                .hint(t!("skin.studio.capePremiumHint").to_string()),
                        ))
                        .into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(spacing::N8))
                        .p(px(spacing::N16))
                        .pt(px(spacing::N14))
                        .pb(px(spacing::N18))
                        .child(
                            div()
                                .grid()
                                .grid_cols(4)
                                .gap(px(spacing::N12))
                                .children(cards),
                        )
                        .children(studio.capes_error.clone().map(|error| {
                            div()
                                .text_size(px(font::SM))
                                .text_color(rgba(self.palette.danger))
                                .child(error)
                        }))
                        .into_any_element()
                }
            } else {
                div()
                    .flex_1()
                    .min_h(px(120.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(spacing::N20))
                    .child(empty_state(
                        self,
                        EmptyState::panel(t!("skin.studio.capePremiumRequired").to_string(), 120.0)
                            .icon(IconName::Wind)
                            .hint(t!("skin.studio.capePremiumHint").to_string()),
                    ))
                    .into_any_element()
            };

        let footer = (!premium
            || studio.official_error.is_some()
            || studio.error.is_some()
            || studio.capes_error.is_some()
            || studio.local_error.is_some())
        .then(|| {
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(spacing::N6))
                .px(px(spacing::N16))
                .pt(px(spacing::N10))
                .pb(px(spacing::N12))
                .border_t_1()
                .border_color(rgba(self.palette.border_default))
                .children((!premium).then(|| {
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(t!("skin.studio.footerHint").to_string())
                }))
                .children(studio.official_error.clone().map(|error| {
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.danger))
                        .child(error)
                }))
                .children(studio.capes_error.clone().map(|error| {
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.danger))
                        .child(error)
                }))
                .children(studio.local_error.clone().map(|error| {
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.danger))
                        .child(error)
                }))
                .children(studio.error.clone().map(|error| {
                    div()
                        .text_size(px(font::SM))
                        .text_color(rgba(self.palette.danger))
                        .child(error)
                }))
        });

        div()
            .flex_1()
            .min_w(px(0.0))
            .h_full()
            .min_h_0()
            .flex()
            .flex_col()
            .child(header)
            .child(
                self.switch_in(
                    SharedString::from(format!("skin-studio-tab-{}", studio.tab)),
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .child(body),
                ),
            )
            .children(footer)
            .into_any_element()
    }

    fn studio_skin_card(
        &self,
        key: &str,
        skin: &str,
        slim: bool,
        local_id: Option<String>,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let hover_id = SharedString::from(format!("studio-card-{key}"));
        let hovered = self
            .hover_states
            .get(&hover_id)
            .is_some_and(|state| state.hovered);
        let thumb_key = self.skin.studio.thumb_key(skin, slim);
        let thumb = self.skin.studio.thumbnails.get(&thumb_key).cloned();
        let fallback = (!skin.is_empty()).then(|| head_from_base64(skin)).flatten();
        let mut card = self
            .hoverable(hover_id, HoverConfig::new(), cx)
            .w_full()
            .h(px(STUDIO_CARD_H))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(spacing::N7))
            .p(px(spacing::N10))
            .rounded(px(radius::MD))
            .border_1()
            .border_color(rgba(if selected {
                self.palette.brand
            } else {
                self.palette.border_default
            }))
            .bg(rgba(self.palette.surface_card))
            .overflow_hidden()
            .cursor_pointer();
        if selected {
            card = card.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .rounded(px(radius::MD))
                    .border_2()
                    .border_color(rgba(self.palette.brand)),
            );
        }
        let thumb_area = div()
            .flex_1()
            .w_full()
            .min_h(px(120.0))
            .flex()
            .items_center()
            .justify_center()
            .child(if let Some(thumb) = thumb {
                img(ImageSource::Render(thumb))
                    .max_w_full()
                    .max_h_full()
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else if let Some(fallback) = fallback {
                img(ImageSource::Render(fallback))
                    .size(px(96.0))
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            } else {
                Icon::new(IconName::Shirt)
                    .size(px(size::ICON_2XL))
                    .text_color(rgba(self.palette.text_tertiary))
                    .into_any_element()
            });
        card = card.child(thumb_area).child(
            div()
                .absolute()
                .top(px(spacing::N5))
                .left(px(spacing::N5))
                .px(px(spacing::N5))
                .py(px(1.0))
                .rounded(px(radius::XS))
                .bg(rgba(if slim {
                    self.palette.brand_bg
                } else {
                    self.palette.surface_hover
                }))
                .text_size(px(font::XS))
                .font_weight(FontWeight::BOLD)
                .text_color(rgba(if slim {
                    self.palette.brand
                } else {
                    self.palette.text_tertiary
                }))
                .child(
                    t!(if slim {
                        "skin.studio.model.slim"
                    } else {
                        "skin.studio.model.classic"
                    })
                    .to_string(),
                ),
        );
        if let Some(id) = &local_id
            && hovered
        {
            let id = id.clone();
            card = card.child(
                div()
                    .absolute()
                    .top(px(spacing::N4))
                    .right(px(spacing::N4))
                    .child(
                        self.hoverable(
                            SharedString::from(format!("studio-card-del-{id}")),
                            HoverConfig::new()
                                .bg(self.palette.surface_card, self.palette.danger_bg)
                                .fg(self.palette.text_tertiary, self.palette.danger)
                                .radius(radius::SM),
                            cx,
                        )
                        .tip(t!("skin.studio.deleteTooltip"))
                        .size(px(20.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius::SM))
                        .bg(rgba(self.palette.surface_card))
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.studio_delete_local(id.clone(), cx);
                        }))
                        .child(Icon::new(IconName::X).size(px(size::ICON_XS))),
                    ),
            );
        }
        let selection = match &local_id {
            Some(id) => StudioSelection::Local(id.clone()),
            None => StudioSelection::Official,
        };
        card.on_click(cx.listener(move |this, _, _, cx| {
            this.select_studio_skin(selection.clone(), cx);
        }))
        .into_any_element()
    }

    fn studio_cape_card(
        &self,
        id: &str,
        label: String,
        thumb: Option<Arc<RenderImage>>,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let card_id = SharedString::from(format!("studio-cape-{id}"));
        let id_owned = id.to_string();
        let card = self
            .hoverable(
                card_id,
                HoverConfig::new()
                    .bg(self.palette.surface_card, self.palette.brand_bg)
                    .border(self.palette.border_default, self.palette.brand)
                    .radius(radius::MD),
                cx,
            )
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(spacing::N7))
            .p(px(spacing::N10))
            .rounded(px(radius::MD))
            .border_1()
            .border_color(rgba(if selected {
                self.palette.brand
            } else {
                self.palette.border_default
            }))
            .bg(rgba(self.palette.surface_card))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.studio_use_cape(id_owned.clone(), cx);
            }))
            .child(
                div()
                    .h(px(64.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(if let Some(thumb) = thumb {
                        img(ImageSource::Render(thumb))
                            .h(px(64.0))
                            .w(px(40.0))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    } else if id.is_empty() {
                        Icon::new(IconName::X)
                            .size(px(18.0))
                            .text_color(rgba(self.palette.text_tertiary))
                            .into_any_element()
                    } else {
                        Icon::new(IconName::Wind)
                            .size(px(size::ICON_XL))
                            .text_color(rgba(self.palette.text_tertiary))
                            .into_any_element()
                    }),
            )
            .child(
                div()
                    .max_w_full()
                    .truncate()
                    .text_size(px(font::SM))
                    .text_color(rgba(if selected {
                        self.palette.brand
                    } else {
                        self.palette.text_secondary
                    }))
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .child(label),
            );
        card.into_any_element()
    }

    /// 上传皮肤前选择模型（与 Tauri AlertDialog 一致）。
    pub(crate) fn studio_model_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let studio = &self.skin.studio;
        if !studio.model_dialog_open {
            return div().into_any_element();
        }
        let picked = studio.picked_model.clone();
        let options = [
            (
                "CLASSIC",
                t!("skin.studio.model.classicModel").to_string(),
                t!("skin.studio.model.classicSub").to_string(),
            ),
            (
                "SLIM",
                t!("skin.studio.model.slimModel").to_string(),
                t!("skin.studio.model.slimSub").to_string(),
            ),
        ];
        let mut choose = div().flex().gap(px(spacing::N8)).mt(px(spacing::N12));
        for (variant, label, sub) in options {
            let active = picked.as_deref() == Some(variant);
            choose = choose.child(
                self.hoverable(
                    SharedString::from(format!("studio-model-{variant}")),
                    HoverConfig::new()
                        .bg(
                            if active {
                                self.palette.brand_bg
                            } else {
                                self.palette.surface_card
                            },
                            self.palette.brand_bg,
                        )
                        .border(
                            if active {
                                self.palette.brand
                            } else {
                                self.palette.border_default
                            },
                            self.palette.brand,
                        )
                        .radius(radius::MD),
                    cx,
                )
                .flex_1()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(spacing::N3))
                .px(px(spacing::N10))
                .py(px(spacing::N8))
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgba(if active {
                    self.palette.brand
                } else {
                    self.palette.border_default
                }))
                .cursor_pointer()
                .on_click({
                    let variant = variant.to_string();
                    cx.listener(move |this, _, _, cx| {
                        this.skin.studio.picked_model = Some(variant.clone());
                        cx.notify();
                    })
                })
                .child(
                    div()
                        .text_size(px(font::BASE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba(self.palette.text_primary))
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(font::XS))
                        .text_color(rgba(self.palette.text_tertiary))
                        .child(sub),
                ),
            );
        }
        let body = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(px(font::BASE))
                    .line_height(relative(font::LH_RELAXED))
                    .text_color(rgba(self.palette.text_secondary))
                    .child(t!("skin.studio.modelDialogDesc").to_string()),
            )
            .child(choose)
            .into_any_element();
        let footer = vec![
            dialog::cancel_button(
                t!("common.action.cancel").to_string(),
                &self.palette,
                cx.listener(|this, _, _, cx| this.studio_close_model_dialog(cx)),
            ),
            action_button(
                self,
                "studio-model-confirm",
                None,
                t!("common.action.confirm").to_string(),
                ButtonTone::Primary,
                ButtonSize::Sm,
                picked.is_none(),
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.studio_confirm_upload(cx)))
            .into_any_element(),
        ];
        dialog::overlay(
            "studio-model",
            false,
            DialogSpec {
                title: t!("skin.studio.modelDialogTitle").to_string().into(),
                body,
                footer,
            },
            window,
            &self.palette,
            cx.listener(|this, _, _, cx| this.studio_close_model_dialog(cx)),
        )
    }
}
