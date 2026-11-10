//! 工具箱：生物 NBT 生成面板（对照 Tauri EntityNbtTool）。

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::core::give::max_version;
use crate::core::give_data::VERSION_OPTIONS;
use crate::core::nbt::{
    EntityFlags, VillagerOptions, VillagerTrade, build_entity_command, build_entity_fragment,
    villager_profession_name, villager_type_name,
};
use crate::core::nbt_data::{NamedEntry, SUMMON_ENTITIES, VILLAGER_PROFESSIONS, VILLAGER_TYPES};
use crate::ui::controls;
use crate::ui::theme::*;

impl Shell {
    fn entity_entry(&self) -> Option<&'static NamedEntry> {
        self.entity_id.and_then(|index| SUMMON_ENTITIES.get(index))
    }

    fn entity_query_filtered(&self, cx: &Context<Self>) -> Vec<(usize, &'static NamedEntry)> {
        let query = self.entity_query.read(cx).value().trim().to_lowercase();
        SUMMON_ENTITIES
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                query.is_empty()
                    || entry.id.contains(&query)
                    || entry.name.contains(&query)
                    || entry.name_en.to_lowercase().contains(&query)
            })
            .take(50)
            .collect()
    }

    fn entity_flag_values(&self) -> EntityFlags {
        EntityFlags {
            no_ai: self.entity_flags[0],
            invulnerable: self.entity_flags[1],
            silent: self.entity_flags[2],
            persist: self.entity_flags[3],
            glowing: self.entity_flags[4],
            no_gravity: self.entity_flags[5],
        }
    }

    fn entity_villager_options(&self, cx: &Context<Self>) -> Option<VillagerOptions> {
        if self.entity_entry()?.id != "villager" {
            return None;
        }
        let profession = self
            .entity_profession
            .and_then(|index| VILLAGER_PROFESSIONS.get(index))
            .map(|entry| entry.id.to_string())
            .unwrap_or_else(|| "none".to_string());
        let villager_type = self
            .entity_vtype
            .and_then(|index| VILLAGER_TYPES.get(index))
            .map(|entry| entry.id.to_string())
            .unwrap_or_else(|| "plains".to_string());
        let level = self
            .entity_level
            .read(cx)
            .value()
            .trim()
            .parse::<u32>()
            .unwrap_or(2);
        Some(VillagerOptions {
            era_modern: self.entity_era_modern,
            profession,
            villager_type,
            level,
            trades: self.entity_trades.clone(),
        })
    }

    pub(crate) fn tool_entity_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.palette;
        let version = VERSION_OPTIONS[self.entity_version].value;
        let max = max_version(version);

        let label = |text: String| {
            div()
                .w(px(56.))
                .flex_none()
                .text_size(px(12.5))
                .text_color(rgba(palette.text_secondary))
                .child(text)
                .into_any_element()
        };
        let row = |children: Vec<AnyElement>| {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .mb(px(8.))
                .flex_wrap()
                .children(children)
                .into_any_element()
        };

        let version_select = controls::select_field(
            self,
            "entity-version",
            VERSION_OPTIONS[self.entity_version].label.to_string(),
            VERSION_OPTIONS
                .iter()
                .map(|option| (option.value.to_string(), option.label.to_string()))
                .collect(),
            std::rc::Rc::new(|index, this, cx| {
                this.entity_version = index;
                cx.notify();
            }),
            cx,
        );

        let entity_input = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .flex_1()
            .min_w(px(0.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .max_w(px(360.))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            if !this.entity_open {
                                this.entity_open = true;
                                cx.notify();
                            }
                        }),
                    )
                    .child(controls::text_field(self, &self.entity_query)),
            )
            .child(
                div()
                    .id("entity-item-toggle")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(26.))
                    .rounded(px(radius::SM))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .cursor_pointer()
                    .text_color(rgba(palette.text_tertiary))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            if this.entity_open {
                                this.close_entity_list(cx);
                            } else {
                                this.entity_closing = false;
                                this.entity_open = true;
                                cx.notify();
                            }
                        }),
                    )
                    .child(
                        Icon::new(if self.entity_open {
                            IconName::ChevronUp
                        } else {
                            IconName::ChevronDown
                        })
                        .size(px(14.)),
                    ),
            )
            .into_any_element();
        let open = self.entity_open;
        let entity_list = if self.entity_open || self.entity_closing {
            let entries = self.entity_query_filtered(cx);
            let rows: Vec<AnyElement> = entries
                .into_iter()
                .map(|(index, entry)| {
                    div()
                        .id(SharedString::from(format!("entity-item-{index}")))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .px(px(8.))
                        .py(px(5.))
                        .rounded(px(radius::SM))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgba(palette.surface_hover)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.entity_id = Some(index);
                            this.entity_open = false;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(rgba(palette.text_primary))
                                .child(entry.name.to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgba(palette.text_tertiary))
                                .child(entry.id.to_string()),
                        )
                        .into_any_element()
                })
                .collect();
            deferred(
                div()
                    .id("entity-item-popover")
                    .absolute()
                    .top(px(34.))
                    .left(px(56.))
                    .right(px(0.))
                    .max_h(px(200.))
                    .overflow_y_scroll()
                    .p(px(4.))
                    .bg(rgba(palette.surface_card))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .rounded(px(radius::SM))
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .children(rows)
                    .with_animation(
                        SharedString::from(if open { "entity-pop" } else { "entity-pop-out" }),
                        Animation::new(motion::FAST).with_easing(motion::ease),
                        move |el, delta| {
                            if open {
                                el.opacity(delta).mt(px(-4.0 * (1.0 - delta)))
                            } else {
                                el.opacity(1.0 - delta).mt(px(-4.0 * delta))
                            }
                        },
                    ),
            )
            .into_any_element()
        } else {
            div().into_any_element()
        };
        let entity_section = div()
            .relative()
            .mb(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(label(t!("tools.entity.entity").to_string()))
                    .child(entity_input),
            )
            .child(entity_list)
            .into_any_element();
        let mut sections: Vec<AnyElement> = vec![entity_section];

        if let Some(entry) = self.entity_entry() {
            // 通用 NBT
            let checkbox_labels = [
                ("tools.entity.noAi", 8.0),
                ("tools.entity.invulnerable", 8.0),
                ("tools.entity.silent", 8.0),
                ("tools.entity.persist", 8.0),
                ("tools.entity.glowing", 9.0),
                ("tools.entity.noGravity", 10.0),
            ];
            let mut checks: Vec<AnyElement> = Vec::new();
            for (index, (key, since)) in checkbox_labels.iter().enumerate() {
                if max < *since {
                    continue;
                }
                let toggle = controls::check_toggle(
                    self,
                    SharedString::from(format!("entity-flag-{index}")),
                    self.entity_flags[index],
                    t!(*key).to_string(),
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.entity_flags[index] = !this.entity_flags[index];
                    cx.notify();
                }));
                checks.push(toggle.into_any_element());
            }
            sections.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .pt(px(10.))
                    .mb(px(8.))
                    .border_t_1()
                    .border_color(rgba(palette.border_default))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(palette.text_primary))
                            .mb(px(2.))
                            .child(t!("tools.entity.commonNbt").to_string()),
                    )
                    .child(div().flex().flex_wrap().gap(px(12.)).children(checks))
                    .child(if max < 8.0 {
                        div()
                            .text_size(px(11.5))
                            .text_color(rgba(palette.text_tertiary))
                            .child(t!("tools.entity.oldVersionHint").to_string())
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .into_any_element(),
            );
            sections.push(row(vec![
                label(t!("tools.entity.customName").to_string()),
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(controls::text_field(self, &self.entity_name))
                    .into_any_element(),
            ]));
            sections.push(row(vec![
                label(t!("tools.entity.health").to_string()),
                div()
                    .w(px(64.))
                    .child(Input::new(&self.entity_health).h(px(30.)))
                    .into_any_element(),
                div()
                    .text_size(px(11.))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("tools.entity.healthHint").to_string())
                    .into_any_element(),
            ]));

            // 村民
            if entry.id == "villager" {
                let era_current = if self.entity_era_modern {
                    t!("tools.entity.eraModern").to_string()
                } else {
                    t!("tools.entity.eraPre").to_string()
                };
                let era_select = controls::select_field(
                    self,
                    "entity-era",
                    era_current,
                    vec![
                        (
                            "modern".to_string(),
                            t!("tools.entity.eraModern").to_string(),
                        ),
                        ("pre".to_string(), t!("tools.entity.eraPre").to_string()),
                    ],
                    std::rc::Rc::new(|index, this, cx| {
                        this.entity_era_modern = index == 0;
                        cx.notify();
                    }),
                    cx,
                );
                let mut villager_section = div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .pt(px(10.))
                    .mb(px(12.))
                    .border_t_1()
                    .border_color(rgba(palette.border_default))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba(palette.text_primary))
                            .mb(px(2.))
                            .child(t!("tools.entity.villager").to_string()),
                    )
                    .child(row(vec![
                        label(t!("tools.entity.era").to_string()),
                        div().w(px(220.)).child(era_select).into_any_element(),
                    ]));
                if self.entity_era_modern {
                    let profession_current = self
                        .entity_profession
                        .and_then(|index| VILLAGER_PROFESSIONS.get(index))
                        .map(|entry| villager_profession_name(entry.id))
                        .unwrap_or_else(|| "—".to_string());
                    let profession_select = controls::select_field(
                        self,
                        "entity-profession",
                        profession_current,
                        VILLAGER_PROFESSIONS
                            .iter()
                            .map(|entry| (entry.id.to_string(), villager_profession_name(entry.id)))
                            .collect(),
                        std::rc::Rc::new(|index, this, cx| {
                            this.entity_profession = Some(index);
                            cx.notify();
                        }),
                        cx,
                    );
                    let type_current = self
                        .entity_vtype
                        .and_then(|index| VILLAGER_TYPES.get(index))
                        .map(|entry| villager_type_name(entry.id))
                        .unwrap_or_else(|| "—".to_string());
                    let type_select = controls::select_field(
                        self,
                        "entity-vtype",
                        type_current,
                        VILLAGER_TYPES
                            .iter()
                            .map(|entry| (entry.id.to_string(), villager_type_name(entry.id)))
                            .collect(),
                        std::rc::Rc::new(|index, this, cx| {
                            this.entity_vtype = Some(index);
                            cx.notify();
                        }),
                        cx,
                    );
                    villager_section = villager_section.child(row(vec![
                        label(t!("tools.entity.profession").to_string()),
                        div()
                            .w(px(140.))
                            .child(profession_select)
                            .into_any_element(),
                        div()
                            .text_size(px(12.5))
                            .text_color(rgba(palette.text_secondary))
                            .child(t!("tools.entity.type").to_string())
                            .into_any_element(),
                        div().w(px(110.)).child(type_select).into_any_element(),
                        div()
                            .text_size(px(12.5))
                            .text_color(rgba(palette.text_secondary))
                            .child(t!("tools.entity.level").to_string())
                            .into_any_element(),
                        div()
                            .w(px(64.))
                            .child(Input::new(&self.entity_level).h(px(30.)))
                            .into_any_element(),
                    ]));
                }

                // 交易列表 + 添加行
                let trade_rows: Vec<AnyElement> = self
                    .entity_trades
                    .iter()
                    .enumerate()
                    .map(|(index, trade)| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .px(px(8.))
                            .py(px(4.))
                            .rounded(px(radius::SM))
                            .bg(rgba(palette.surface_page))
                            .text_size(px(11.5))
                            .text_color(rgba(palette.text_secondary))
                            .child(format!(
                                "{} ×{} → {} ×{}",
                                trade.buy_id, trade.buy_count, trade.sell_id, trade.sell_count
                            ))
                            .child(div().flex_1())
                            .child(
                                div()
                                    .id(SharedString::from(format!("entity-trade-del-{index}")))
                                    .cursor_pointer()
                                    .text_color(rgba(palette.text_tertiary))
                                    .hover(|style| style.text_color(rgba(palette.danger)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.entity_trades.remove(index);
                                        cx.notify();
                                    }))
                                    .child(Icon::new(IconName::X).size(px(12.))),
                            )
                            .into_any_element()
                    })
                    .collect();
                let add_trade = div()
                    .id("entity-trade-add")
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .h(px(30.))
                    .px(px(10.))
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(rgba(palette.border_default))
                    .cursor_pointer()
                    .text_size(px(12.))
                    .text_color(rgba(palette.text_secondary))
                    .on_click(cx.listener(|this, _, window, cx| {
                        let buy_id = this.entity_buy.read(cx).value().trim().to_string();
                        let sell_id = this.entity_sell.read(cx).value().trim().to_string();
                        if buy_id.is_empty() || sell_id.is_empty() {
                            return;
                        }
                        let buy_count = this
                            .entity_buy_count
                            .read(cx)
                            .value()
                            .trim()
                            .parse::<u32>()
                            .unwrap_or(1);
                        let sell_count = this
                            .entity_sell_count
                            .read(cx)
                            .value()
                            .trim()
                            .parse::<u32>()
                            .unwrap_or(1);
                        let max_uses = this
                            .entity_max_uses
                            .read(cx)
                            .value()
                            .trim()
                            .parse::<u32>()
                            .unwrap_or(8);
                        this.entity_trades.push(VillagerTrade {
                            buy_id,
                            buy_count,
                            buy_b_id: String::new(),
                            buy_b_count: 0,
                            sell_id,
                            sell_count,
                            max_uses,
                            reward_exp: this.entity_reward_exp,
                        });
                        this.entity_buy
                            .update(cx, |state, cx| state.set_value("", window, cx));
                        this.entity_sell
                            .update(cx, |state, cx| state.set_value("", window, cx));
                        cx.notify();
                    }))
                    .child(Icon::new(IconName::Plus).size(px(13.)))
                    .child(t!("tools.entity.addTrade").to_string());
                let reward_toggle = controls::check_toggle(
                    self,
                    SharedString::from("entity-reward"),
                    self.entity_reward_exp,
                    t!("tools.entity.rewardExp").to_string(),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.entity_reward_exp = !this.entity_reward_exp;
                    cx.notify();
                }));
                villager_section = villager_section
                    .child(div().flex().flex_col().gap(px(4.)).children(trade_rows))
                    .child(row(vec![
                        div()
                            .w(px(110.))
                            .child(Input::new(&self.entity_buy).h(px(30.)))
                            .into_any_element(),
                        div()
                            .w(px(56.))
                            .child(Input::new(&self.entity_buy_count).h(px(30.)))
                            .into_any_element(),
                        div()
                            .text_size(px(12.))
                            .text_color(rgba(palette.text_tertiary))
                            .child("→".to_string())
                            .into_any_element(),
                        div()
                            .w(px(110.))
                            .child(Input::new(&self.entity_sell).h(px(30.)))
                            .into_any_element(),
                        div()
                            .w(px(56.))
                            .child(Input::new(&self.entity_sell_count).h(px(30.)))
                            .into_any_element(),
                        div()
                            .w(px(56.))
                            .child(Input::new(&self.entity_max_uses).h(px(30.)))
                            .into_any_element(),
                        reward_toggle.into_any_element(),
                        add_trade.into_any_element(),
                    ]));
                sections.push(villager_section.into_any_element());
            }

            // 附加 NBT
            sections.push(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .mb(px(8.))
                    .child(label(t!("tools.entity.extraNbt").to_string()))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Textarea::new(&self.entity_extra).h(px(52.))),
                    )
                    .into_any_element(),
            );

            // 输出
            let flags = self.entity_flag_values();
            let villager = self.entity_villager_options(cx);
            let custom_name = self.entity_name.read(cx).value().to_string();
            let health = self
                .entity_health
                .read(cx)
                .value()
                .trim()
                .parse::<u32>()
                .unwrap_or(0);
            let extra = self.entity_extra.read(cx).value().to_string();
            let fragment = build_entity_fragment(
                version,
                entry.id,
                flags,
                &custom_name,
                health,
                villager.as_ref(),
                &extra,
            );
            let command = build_entity_command(
                version,
                entry.id,
                flags,
                &custom_name,
                health,
                villager.as_ref(),
                &extra,
            );
            let raw_error = if extra.trim().is_empty() {
                None
            } else {
                crate::core::give::check_fragment(&extra)
            };
            let copy_fragment = fragment.clone();
            let copy_command = command.clone();
            sections.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .pt(px(10.))
                    .border_t_1()
                    .border_color(rgba(palette.border_default))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgba(palette.text_tertiary))
                                    .child(t!("tools.entity.nbtFragment").to_string()),
                            )
                            .child(
                                div()
                                    .id("entity-copy-fragment")
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .h(px(26.))
                                    .px(px(8.))
                                    .rounded(px(radius::SM))
                                    .border_1()
                                    .border_color(rgba(palette.border_default))
                                    .cursor_pointer()
                                    .text_size(px(12.))
                                    .text_color(rgba(palette.text_secondary))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if copy_fragment.is_empty() {
                                            return;
                                        }
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                            copy_fragment.clone(),
                                        ));
                                        this.push_sys_log(t!("tools.entity.nbtCopied").to_string());
                                        cx.notify();
                                    }))
                                    .child(Icon::new(IconName::Copy).size(px(13.)))
                                    .child(t!("common.action.copy").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .px(px(12.))
                            .py(px(10.))
                            .rounded(px(radius::SM))
                            .bg(rgba(0x00000059))
                            .font_family("Consolas")
                            .text_size(px(12.))
                            .line_height(relative(1.6))
                            .text_color(rgba(palette.text_primary))
                            .child(if fragment.is_empty() {
                                "（空）".to_string()
                            } else {
                                fragment.clone()
                            }),
                    )
                    .child(if let Some(error) = raw_error {
                        div()
                            .text_size(px(11.5))
                            .text_color(rgba(palette.danger))
                            .child(error)
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .mt(px(4.))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgba(palette.text_tertiary))
                                    .child(t!("tools.entity.fullCommand").to_string()),
                            )
                            .child(
                                div()
                                    .id("entity-copy-command")
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .h(px(26.))
                                    .px(px(8.))
                                    .rounded(px(radius::SM))
                                    .border_1()
                                    .border_color(rgba(palette.border_default))
                                    .cursor_pointer()
                                    .text_size(px(12.))
                                    .text_color(rgba(palette.text_secondary))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if copy_command.is_empty() {
                                            return;
                                        }
                                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                            copy_command.clone(),
                                        ));
                                        this.push_sys_log(
                                            t!("tools.entity.commandCopied").to_string(),
                                        );
                                        cx.notify();
                                    }))
                                    .child(Icon::new(IconName::Copy).size(px(13.)))
                                    .child(t!("common.action.copy").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .px(px(12.))
                            .py(px(10.))
                            .rounded(px(radius::SM))
                            .bg(rgba(0x00000059))
                            .font_family("Consolas")
                            .text_size(px(12.))
                            .line_height(relative(1.6))
                            .text_color(rgba(palette.text_primary))
                            .child(if command.is_empty() {
                                t!("tools.entity.outputEmpty").to_string()
                            } else {
                                command
                            }),
                    )
                    .into_any_element(),
            );
        } else {
            sections.push(
                div()
                    .text_size(px(12.))
                    .text_color(rgba(palette.text_tertiary))
                    .child(t!("tools.entity.selectFirst").to_string())
                    .into_any_element(),
            );
        }

        div()
            .flex()
            .flex_col()
            .child(row(vec![
                label(t!("tools.entity.version").to_string()),
                div().w(px(230.)).child(version_select).into_any_element(),
            ]))
            .children(sections)
            .into_any_element()
    }
}
