use super::*;

const RATIO_INPUT_MIN_W: f32 = 64.0;
const SELECT_MIN_W: f32 = 110.0;
const SELECT_MAX_W: f32 = 190.0;

impl Shell {
    pub(super) fn command_target_field(
        &self,
        def: &CommandDef,
        field: &CommandField,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = format!("{}:{}", def.id, field.key);
        let selector = self
            .tools
            .command_targets
            .get(&key)
            .cloned()
            .unwrap_or_default();
        let expanded = self.tools.command_target_expanded.contains(&key);
        let base_options = vec![
            (
                "@e".to_string(),
                t!("tools.target.baseAllEntities").to_string(),
            ),
            (
                "@a".to_string(),
                t!("tools.target.baseAllPlayers").to_string(),
            ),
            (
                "@p".to_string(),
                t!("tools.target.baseNearestPlayer").to_string(),
            ),
            ("@s".to_string(), t!("tools.target.baseSelf").to_string()),
            (
                "@r".to_string(),
                t!("tools.target.baseRandomPlayer").to_string(),
            ),
        ];
        let base_label = base_options
            .iter()
            .find(|(value, _)| value == &selector.base)
            .map(|(_, label)| label.clone())
            .unwrap_or_else(|| selector.base.clone());
        let base_key = key.clone();
        let base_select = controls::select_field(
            self,
            "command-target-base",
            base_label,
            base_options,
            std::rc::Rc::new(move |index, this, cx| {
                let bases = ["@e", "@a", "@p", "@s", "@r"];
                if let Some(model) = this.tools.command_targets.get_mut(&base_key) {
                    model.base = bases[index.min(4)].to_string();
                }
                cx.notify();
            }),
            cx,
        );
        let toggle_key = key.clone();
        let toggle = action_button(
            SharedString::from(format!("command-target-expand-{key}")),
            Some(if expanded {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            }),
            t!("tools.target.conditions").to_string(),
            ButtonTone::Secondary,
            ButtonSize::Sm,
            false,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            let expanded = this.tools.command_target_expanded.remove(&toggle_key);
            if !expanded {
                this.tools
                    .command_target_expanded
                    .insert(toggle_key.clone());
            }
            cx.notify();
        }));
        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(spacing::N6))
            .w_full()
            .min_w(px(0.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        div()
                            .w(relative(0.16))
                            .min_w(px(SELECT_MIN_W))
                            .max_w(px(SELECT_MAX_W))
                            .child(base_select),
                    )
                    .child(toggle)
                    .child(
                        Text::new(target::serialize(&selector))
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Sm)
                            .font_family("Consolas")
                            .flex_1()
                            .min_w(px(0.))
                            .truncate(),
                    ),
            );
        if !expanded {
            return root.into_any_element();
        }
        let input = |part: &str, ratio: Option<f32>| -> AnyElement {
            self.tools
                .command_target_inputs
                .get(&format!("{key}:{part}"))
                .map(|entity| {
                    let wrapper = match ratio {
                        Some(ratio) => div().w(relative(ratio)).min_w(px(RATIO_INPUT_MIN_W)),
                        None => div().flex_1().min_w(px(size::FIELD_MIN_W_SM)),
                    };
                    wrapper
                        .child(Input::new(entity).h(px(size::INPUT_H)))
                        .into_any_element()
                })
                .unwrap_or_else(|| div().into_any_element())
        };
        let mut panel = Surface::page()
            .border_0()
            .flex()
            .flex_col()
            .gap(px(spacing::N8))
            .p(px(spacing::N10))
            .rounded(px(radius::SM))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.target.distance").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(input("distance_min", Some(0.14)))
                    .child(Text::new("..".to_string()).tone(TextTone::Tertiary))
                    .child(input("distance_max", Some(0.14)))
                    .child(
                        Text::new(t!("tools.target.openRangeHint").to_string())
                            .tone(TextTone::Tertiary)
                            .size(TextSize::Xs),
                    ),
            );
        if selector.base == "@e" {
            panel = panel.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.target.type").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(input("type", None)),
            );
        }
        let sort_options = vec![
            ("".to_string(), t!("tools.target.sortDefault").to_string()),
            (
                "nearest".to_string(),
                t!("tools.target.sortNearest").to_string(),
            ),
            (
                "furthest".to_string(),
                t!("tools.target.sortFurthest").to_string(),
            ),
            (
                "random".to_string(),
                t!("tools.target.sortRandom").to_string(),
            ),
            (
                "arbitrary".to_string(),
                t!("tools.target.sortArbitrary").to_string(),
            ),
        ];
        let sort_label = sort_options
            .iter()
            .find(|(value, _)| value == &selector.sort)
            .map(|(_, label)| label.clone())
            .unwrap_or_else(|| t!("tools.target.sortDefault").to_string());
        let sort_key = key.clone();
        let sort_select = controls::select_field(
            self,
            "command-target-sort",
            sort_label,
            sort_options,
            std::rc::Rc::new(move |index, this, cx| {
                let sorts = ["", "nearest", "furthest", "random", "arbitrary"];
                if let Some(model) = this.tools.command_targets.get_mut(&sort_key) {
                    model.sort = sorts[index.min(4)].to_string();
                }
                cx.notify();
            }),
            cx,
        );
        panel = panel.child(
            div()
                .flex()
                .items_center()
                .gap(px(spacing::N8))
                .child(
                    Text::new(t!("tools.target.count").to_string())
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm)
                        .flex_none()
                        .min_w(px(size::LABEL_W_XS)),
                )
                .child(input("limit", Some(0.12)))
                .child(
                    Text::new(t!("tools.target.sort").to_string())
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(SELECT_MIN_W))
                        .max_w(px(SELECT_MAX_W))
                        .child(sort_select),
                ),
        );
        let name_key = key.clone();
        let exclude_name = controls::check_toggle(
            self,
            SharedString::from(format!("command-target-name-negate-{key}")),
            selector.name.negate,
            t!("tools.target.exclude").to_string(),
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(model) = this.tools.command_targets.get_mut(&name_key) {
                model.name.negate = !model.name.negate;
            }
            cx.notify();
        }));
        let tag_key = key.clone();
        let exclude_tag = controls::check_toggle(
            self,
            SharedString::from(format!("command-target-tag-negate-{key}")),
            selector.tag.negate,
            t!("tools.target.exclude").to_string(),
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(model) = this.tools.command_targets.get_mut(&tag_key) {
                model.tag.negate = !model.tag.negate;
            }
            cx.notify();
        }));
        panel = panel
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.target.name").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(input("name", None))
                    .child(exclude_name),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.target.tag").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(input("tag", None))
                    .child(exclude_tag),
            );
        if selector.base != "@e" {
            let gamemode_options = vec![
                ("".to_string(), t!("tools.target.gamemodeAny").to_string()),
                (
                    "survival".to_string(),
                    t!("tools.target.gamemodeSurvival").to_string(),
                ),
                (
                    "creative".to_string(),
                    t!("tools.target.gamemodeCreative").to_string(),
                ),
                (
                    "adventure".to_string(),
                    t!("tools.target.gamemodeAdventure").to_string(),
                ),
                (
                    "spectator".to_string(),
                    t!("tools.target.gamemodeSpectator").to_string(),
                ),
            ];
            let gamemode_label = gamemode_options
                .iter()
                .find(|(value, _)| value == &selector.gamemode.value)
                .map(|(_, label)| label.clone())
                .unwrap_or_else(|| t!("tools.target.gamemodeAny").to_string());
            let gamemode_key = key.clone();
            let gamemode_select = controls::select_field(
                self,
                "command-target-gamemode",
                gamemode_label,
                gamemode_options,
                std::rc::Rc::new(move |index, this, cx| {
                    let values = ["", "survival", "creative", "adventure", "spectator"];
                    if let Some(model) = this.tools.command_targets.get_mut(&gamemode_key) {
                        model.gamemode.value = values[index.min(4)].to_string();
                    }
                    cx.notify();
                }),
                cx,
            );
            let negate_key = key.clone();
            let exclude_gamemode = controls::check_toggle(
                self,
                SharedString::from(format!("command-target-gamemode-negate-{key}")),
                selector.gamemode.negate,
                t!("tools.target.exclude").to_string(),
                cx,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(model) = this.tools.command_targets.get_mut(&negate_key) {
                    model.gamemode.negate = !model.gamemode.negate;
                }
                cx.notify();
            }));
            panel = panel.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.target.gamemode").to_string())
                            .tone(TextTone::Secondary)
                            .size(TextSize::Sm)
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(SELECT_MIN_W))
                            .max_w(px(SELECT_MAX_W))
                            .child(gamemode_select),
                    )
                    .child(exclude_gamemode),
            );
        }
        let extra_area = self.tools.command_target_areas.get(&key).map(|area| {
            div()
                .flex_1()
                .min_w(px(0.))
                .child(Textarea::new(area))
                .into_any_element()
        });
        panel = panel.child(
            div()
                .flex()
                .items_start()
                .gap(px(spacing::N8))
                .child(
                    Text::new(t!("tools.target.extra").to_string())
                        .tone(TextTone::Secondary)
                        .size(TextSize::Sm)
                        .flex_none()
                        .min_w(px(size::LABEL_W_XS))
                        .flex_none(),
                )
                .children(extra_area),
        );
        root = root.child(panel);
        root.into_any_element()
    }
}
