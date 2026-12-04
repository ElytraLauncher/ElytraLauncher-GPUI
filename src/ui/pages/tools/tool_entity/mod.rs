//! 工具箱：生物 NBT 生成面板（对照 Tauri EntityNbtTool）。

use crate::ui::ds::icon::IconName;
use crate::ui::ds::input::{Input, Textarea};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::mc::give::{check_fragment, localized, max_version};
use crate::mc::give_data::VERSION_OPTIONS;
use crate::mc::nbt::{
    EntityFlags, VillagerOptions, build_entity_command, build_entity_fragment,
    villager_profession_name, villager_type_name,
};
use crate::mc::nbt_data::{NamedEntry, SUMMON_ENTITIES, VILLAGER_PROFESSIONS, VILLAGER_TYPES};
use crate::ui::components::controls;
use crate::ui::components::output::{OutputBlock, output_block};
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::ds::combobox::{Combobox, ComboboxOption};
use crate::ui::ds::divider::Divider;
use crate::ui::ds::field::{FieldRow, field_row, number_input};
use crate::ui::ds::state::empty_hint;
use crate::ui::ds::surface::page_container;
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::theme::*;

const VERSION_MAX_W: f32 = 280.0;

mod helpers;
mod output;
mod villager;
mod villager_form;
mod villager_list;

impl Shell {
    pub(crate) fn tool_entity_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let version = VERSION_OPTIONS[self.tools.entity_version].value;
        let max = max_version(version);

        let version_select = controls::select_field(
            self,
            "entity-version",
            VERSION_OPTIONS[self.tools.entity_version].label.to_string(),
            VERSION_OPTIONS
                .iter()
                .map(|option| (option.value.to_string(), option.label.to_string()))
                .collect(),
            std::rc::Rc::new(|index, this, cx| {
                this.tools.entity_version = index;
                cx.notify();
            }),
            cx,
        );

        let selected_entity = self.entity_entry().map(|entry| entry.id);
        let options: Vec<ComboboxOption> = SUMMON_ENTITIES
            .iter()
            .map(|entry| {
                ComboboxOption::new(entry.id, localized(entry.name, entry.name_en), entry.id)
            })
            .collect();
        let shell = cx.entity();
        let entity_picker = Combobox::new(
            "entity-item",
            &self.tools.entity_query,
            options,
            selected_entity.map(SharedString::from),
        )
        .empty_label(t!("tools.search.empty").to_string())
        .on_pick(move |value, _window, cx| {
            shell.update(cx, |this, cx| {
                if let Some(index) = SUMMON_ENTITIES
                    .iter()
                    .position(|entry| entry.id == value.as_ref())
                {
                    this.tools.entity_id = Some(index);
                }
                cx.notify();
            });
        });
        let entity_section = div()
            .mb(px(spacing::N8))
            .child(field_row(
                self,
                FieldRow::tool(
                    t!("tools.entity.entity").to_string(),
                    div()
                        .flex_1()
                        .max_w(px(size::FIELD_MAX_W_XL))
                        .min_w(px(0.))
                        .child(entity_picker)
                        .into_any_element(),
                )
                .label_width(56.),
            ))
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
                    self.tools.entity_flags[index],
                    t!(*key).to_string(),
                    cx,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.tools.entity_flags[index] = !this.tools.entity_flags[index];
                    cx.notify();
                }));
                checks.push(toggle.into_any_element());
            }
            sections.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .child(Divider::horizontal())
                    .child(
                        Text::new(t!("tools.entity.commonNbt").to_string())
                            .size(TextSize::Base)
                            .weight(FontWeight::SEMIBOLD)
                            .tone(TextTone::Primary)
                            .mb(px(spacing::N2)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(spacing::N12))
                            .children(checks),
                    )
                    .child(if max < 8.0 {
                        empty_hint(self, t!("tools.entity.oldVersionHint").to_string())
                    } else {
                        div().into_any_element()
                    })
                    .into_any_element(),
            );
            sections.push(field_row(
                self,
                FieldRow::tool(
                    t!("tools.entity.customName").to_string(),
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(controls::text_field(self, &self.tools.entity_name))
                        .into_any_element(),
                )
                .label_width(56.),
            ));
            sections.push(field_row(
                self,
                FieldRow::tool(
                    t!("tools.entity.health").to_string(),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(spacing::N8))
                        .child(number_input(self, &self.tools.entity_health, 64.))
                        .child(empty_hint(self, t!("tools.entity.healthHint").to_string()))
                        .into_any_element(),
                )
                .label_width(56.),
            ));

            if entry.id == "villager" {
                sections.push(self.entity_villager_section(cx));
            }

            // 附加 NBT
            sections.push(
                div()
                    .flex()
                    .items_start()
                    .gap(px(spacing::N8))
                    .mb(px(spacing::N8))
                    .child(
                        Text::new(t!("tools.entity.extraNbt").to_string())
                            .flex_none()
                            .min_w(px(size::LABEL_W_XS))
                            .flex_none()
                            .whitespace_nowrap()
                            .size(TextSize::Base)
                            .tone(TextTone::Secondary),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(Textarea::new(&self.tools.entity_extra)),
                    )
                    .into_any_element(),
            );

            sections.push(self.entity_output_section(version, entry, cx));
        } else {
            sections.push(empty_hint(self, t!("tools.entity.selectFirst").to_string()));
        }

        div()
            .flex()
            .flex_col()
            .child(field_row(
                self,
                FieldRow::tool(
                    t!("tools.entity.version").to_string(),
                    div()
                        .flex_1()
                        .min_w(px(size::FIELD_MIN_W_MD))
                        .max_w(px(VERSION_MAX_W))
                        .child(version_select)
                        .into_any_element(),
                )
                .label_width(56.),
            ))
            .children(sections)
            .into_any_element()
    }
}
