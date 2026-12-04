use super::*;

const COLOR_MIN_W: f32 = 100.0;
const COLOR_MAX_W: f32 = 160.0;
const FIELD_MAX_W: f32 = 240.0;

impl Shell {
    pub(super) fn give_potion_editor(&self, version: &str, cx: &mut Context<Self>) -> AnyElement {
        if max_version(version) < 9.0 {
            return empty_hint(self, t!("tools.give.potionLegacyHint").to_string());
        }
        let mut base_options: Vec<(String, String)> =
            vec![(String::new(), t!("tools.potion.noBase").to_string())];
        base_options.extend(potion::bases_for(version).into_iter().map(|base| {
            (
                base.id.to_string(),
                localized(base.name, base.name_en).to_string(),
            )
        }));
        let base = controls::select_field(
            self,
            "give-potion-base",
            if self.tools.give_potion_base.is_empty() {
                t!("tools.potion.noBase").to_string()
            } else {
                potion::base_name(&self.tools.give_potion_base)
            },
            base_options,
            std::rc::Rc::new(|index, this, cx| {
                this.tools.give_potion_base = if index == 0 {
                    String::new()
                } else {
                    let version = VERSION_OPTIONS[this.tools.give_version].value;
                    potion::bases_for(version)
                        .get(index - 1)
                        .map(|base| base.id.to_string())
                        .unwrap_or_default()
                };
                cx.notify();
            }),
            cx,
        );
        let effect_options: Vec<(String, String)> = potion::effects_for(version)
            .into_iter()
            .map(|effect| (effect.id.to_string(), potion::effect_name(effect.id)))
            .collect();
        let effect = controls::select_field(
            self,
            "give-potion-effect",
            if self.tools.give_potion_effect.is_empty() {
                t!("tools.potion.chooseEffect").to_string()
            } else {
                potion::effect_name(&self.tools.give_potion_effect)
            },
            effect_options,
            std::rc::Rc::new(|index, this, cx| {
                let version = VERSION_OPTIONS[this.tools.give_version].value;
                this.tools.give_potion_effect = potion::effects_for(version)
                    .get(index)
                    .map(|effect| effect.id.to_string())
                    .unwrap_or_default();
                cx.notify();
            }),
            cx,
        );
        let add = ui_button(
            "give-potion-add",
            ButtonTone::Secondary,
            self.tools.give_potion_effect.is_empty(),
            cx,
        )
        .gap(px(spacing::N4))
        .on_click(cx.listener(|this, _, window, cx| {
            if this.tools.give_potion_effect.is_empty() {
                return;
            }
            let amplifier = this
                .tools
                .give_potion_amp
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(1)
                .min(255);
            let seconds = this
                .tools
                .give_potion_duration
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(60)
                .max(1);
            this.tools
                .give_potion_effects
                .push(crate::mc::potion::PotionEffectInput {
                    id: this.tools.give_potion_effect.clone(),
                    amplifier,
                    duration: seconds.saturating_mul(20).clamp(1, 1_000_000),
                });
            this.tools.give_potion_effect.clear();
            this.tools
                .give_potion_amp
                .update(cx, |state, cx| state.set_value("1".to_string(), window, cx));
            this.tools.give_potion_duration.update(cx, |state, cx| {
                state.set_value("60".to_string(), window, cx);
            });
            cx.notify();
        }))
        .child(Icon::new(IconName::Plus).size(px(size::ICON_SM)))
        .child(t!("common.action.add").to_string());
        let effect_rows: Vec<AnyElement> = self
            .tools
            .give_potion_effects
            .iter()
            .enumerate()
            .map(|(index, effect)| {
                Surface::page()
                    .border_0()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N6))
                    .px(px(spacing::N8))
                    .py(px(spacing::N3))
                    .rounded(px(radius::SM))
                    .child(
                        Text::new(format!(
                            "{} {} · {}s",
                            potion::effect_name(&effect.id),
                            effect.amplifier,
                            effect.duration / 20
                        ))
                        .tone(TextTone::Secondary)
                        .size(TextSize::Xs),
                    )
                    .child(div().flex_1())
                    .child(
                        icon_action(
                            self,
                            SharedString::from(format!("give-potion-del-{index}")),
                            IconName::Trash,
                            IconActionTone::Danger,
                            size::ICON_BOX,
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.tools.give_potion_effects.remove(index);
                            cx.notify();
                        })),
                    )
                    .into_any_element()
            })
            .collect();
        let custom = controls::check_toggle(
            self,
            SharedString::from("give-potion-custom"),
            self.tools.give_potion_custom,
            t!("tools.potion.custom").to_string(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.tools.give_potion_custom = !this.tools.give_potion_custom;
            cx.notify();
        }));
        let color_input = self.tools.give_potion_custom.then(|| {
            div()
                .w(relative(0.16))
                .min_w(px(COLOR_MIN_W))
                .max_w(px(COLOR_MAX_W))
                .child(controls::text_field(self, &self.tools.give_potion_color))
                .into_any_element()
        });
        let mut section = Surface::page()
            .border_0()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .mb(px(spacing::N8))
            .child(
                Text::new(t!("tools.potion.title").to_string())
                    .tone(TextTone::Primary)
                    .size(TextSize::Base)
                    .weight(FontWeight::SEMIBOLD),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.potion.base").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(size::FIELD_MIN_W))
                            .max_w(px(FIELD_MAX_W))
                            .child(base),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(size::FIELD_MIN_W))
                            .max_w(px(FIELD_MAX_W))
                            .child(effect),
                    )
                    .child(
                        Text::new(t!("tools.potion.level").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Xs),
                    )
                    .child(number_input(self, &self.tools.give_potion_amp, 56.))
                    .child(
                        Text::new(t!("tools.potion.duration").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Xs),
                    )
                    .child(number_input(self, &self.tools.give_potion_duration, 64.))
                    .child(add),
            );
        if !effect_rows.is_empty() {
            section = section.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N4))
                    .children(effect_rows),
            );
        }
        section
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.potion.liquidColor").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(custom)
                    .children(color_input)
                    .children((!self.tools.give_potion_custom).then(|| {
                        empty_hint(self, t!("tools.potion.defaultLiquidColor").to_string())
                    })),
            )
            .into_any_element()
    }
}
