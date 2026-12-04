use super::helpers::*;
use super::*;

impl Shell {
    pub(super) fn give_firework_editor(&self, item_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let is_rocket = item_id == "firework_rocket";
        let shape_options: Vec<(String, String)> = firework::SHAPES
            .iter()
            .map(|shape| {
                (
                    shape.id.to_string(),
                    localized(shape.name, shape.name_en).to_string(),
                )
            })
            .collect();
        let shape = controls::select_field(
            self,
            "give-fw-shape",
            firework::shape_name(&self.tools.give_firework_shape),
            shape_options,
            std::rc::Rc::new(|index, this, cx| {
                if let Some(shape) = firework::SHAPES.get(index) {
                    this.tools.give_firework_shape = shape.id.to_string();
                }
                cx.notify();
            }),
            cx,
        );
        let flight = if is_rocket {
            Some(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.firework.flight").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(number_input(self, &self.tools.give_firework_flight, 64.))
                    .child(empty_hint(self, "1–3".to_string()))
                    .into_any_element(),
            )
        } else {
            None
        };
        let mut primary_colors: Vec<AnyElement> = Vec::new();
        let mut fade_colors: Vec<AnyElement> = Vec::new();
        for (code, color) in MC_COLORS {
            let rgb = color >> 8;
            let active = self.tools.give_firework_colors.contains(&rgb);
            primary_colors.push(
                color_swatch(
                    SharedString::from(format!("give-fw-color-{code}")),
                    color,
                    active,
                    size::ICON_MD,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    toggle_color(&mut this.tools.give_firework_colors, rgb);
                    cx.notify();
                }))
                .into_any_element(),
            );
            let active = self.tools.give_firework_fades.contains(&rgb);
            fade_colors.push(
                color_swatch(
                    SharedString::from(format!("give-fw-fade-{code}")),
                    color,
                    active,
                    size::ICON_MD,
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    toggle_color(&mut this.tools.give_firework_fades, rgb);
                    cx.notify();
                }))
                .into_any_element(),
            );
        }
        let trail = controls::check_toggle(
            self,
            SharedString::from("give-fw-trail"),
            self.tools.give_firework_trail,
            t!("tools.firework.trail").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.tools.give_firework_trail = !this.tools.give_firework_trail;
            cx.notify();
        }));
        let twinkle = controls::check_toggle(
            self,
            SharedString::from("give-fw-twinkle"),
            self.tools.give_firework_twinkle,
            t!("tools.firework.twinkle").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.tools.give_firework_twinkle = !this.tools.give_firework_twinkle;
            cx.notify();
        }));
        let can_add = !self.tools.give_firework_colors.is_empty();
        let add = ui_button("give-fw-add", ButtonTone::Secondary, !can_add, cx)
            .gap(px(spacing::N4))
            .on_click(cx.listener(|this, _, _, cx| {
                if this.tools.give_firework_colors.is_empty() {
                    return;
                }
                this.tools
                    .give_firework_explosions
                    .push(crate::mc::firework::FireworkExplosion {
                        shape: this.tools.give_firework_shape.clone(),
                        colors: std::mem::take(&mut this.tools.give_firework_colors),
                        fade_colors: std::mem::take(&mut this.tools.give_firework_fades),
                        trail: this.tools.give_firework_trail,
                        twinkle: this.tools.give_firework_twinkle,
                    });
                this.tools.give_firework_trail = false;
                this.tools.give_firework_twinkle = false;
                cx.notify();
            }))
            .child(Icon::new(IconName::Plus).size(px(size::ICON_SM)))
            .child(t!("tools.firework.addExplosion").to_string());
        let explosion_rows: Vec<AnyElement> = self
            .tools
            .give_firework_explosions
            .iter()
            .enumerate()
            .map(|(index, explosion)| {
                let mut summary = firework::shape_name(&explosion.shape);
                if explosion.trail {
                    summary.push_str(&format!(" · {}", t!("tools.firework.trail")));
                }
                if explosion.twinkle {
                    summary.push_str(&format!(" · {}", t!("tools.firework.twinkle")));
                }
                Surface::page()
                    .border_0()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .px(px(spacing::N8))
                    .py(px(spacing::N3))
                    .rounded(px(radius::SM))
                    .child(
                        Text::new(summary)
                            .tone(TextTone::Secondary)
                            .size(TextSize::Xs),
                    )
                    .child(div().flex_1())
                    .child(
                        icon_action(
                            self,
                            SharedString::from(format!("give-fw-del-{index}")),
                            IconName::Trash,
                            IconActionTone::Danger,
                            size::ICON_BOX,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.tools.give_firework_explosions.remove(index);
                            cx.notify();
                        })),
                    )
                    .into_any_element()
            })
            .collect();
        let mut section = Surface::page()
            .border_0()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .mb(px(spacing::N8))
            .child(
                Text::new(t!("tools.firework.title").to_string())
                    .tone(TextTone::Primary)
                    .size(TextSize::Base)
                    .weight(FontWeight::SEMIBOLD),
            )
            .children(flight)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.firework.shape").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(size::FIELD_MIN_W_SM))
                            .max_w(px(size::FIELD_MAX_W))
                            .child(shape),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.firework.primaryColors").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(spacing::N4))
                            .children(primary_colors),
                    )
                    .children(
                        (self.tools.give_firework_colors.is_empty())
                            .then(|| empty_hint(self, t!("tools.firework.atLeastOne").to_string())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.firework.fadeColors").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(spacing::N4))
                            .children(fade_colors),
                    )
                    .children(
                        (self.tools.give_firework_fades.is_empty())
                            .then(|| empty_hint(self, t!("tools.firework.optional").to_string())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N12))
                    .child(trail)
                    .child(twinkle)
                    .child(add),
            );
        if !explosion_rows.is_empty() {
            section = section.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .children(explosion_rows),
            );
        }
        section.into_any_element()
    }
}
