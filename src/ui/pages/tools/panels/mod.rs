//! 工具面板：状态、MOTD、下载、种子与地图预览。

use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::input::Textarea;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::maps::{MapCamera, MapView};
use crate::app::{AuxColorTarget, PopupId, Shell};
use crate::mc::motd::{
    escape_server_properties, gradient_motd, parse_motd, strip_codes, visible_length,
};
use crate::ui::components::activation::ActivateExt;
use crate::ui::components::card::{SectionCard, section_card};
use crate::ui::ds::button::{ButtonTone, IconActionTone, button as ui_button, icon_action};
use crate::ui::ds::divider::Divider;
use crate::ui::ds::surface::{Surface, interactive_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::theme::*;

use crate::ui::components::color::color_swatch;
use crate::ui::components::color_picker::color_picker_popup;
use crate::ui::components::controls;
use crate::ui::ds::field::number_input;
use crate::ui::ds::state::{EmptyState, empty_hint, empty_state};

mod download;
mod map;
mod motd;
mod status;

pub(crate) use map::{map_empty, map_zoom_controls};

impl Shell {
    /// 工具详情卡（对齐 Tauri `.tool-card`）：紧凑密度 + 标题/副标题。
    pub(crate) fn tool_card(
        &self,
        title: String,
        subtitle: String,
        content: AnyElement,
    ) -> AnyElement {
        section_card(
            self,
            SectionCard::new(content)
                .title(title)
                .subtitle(subtitle)
                .compact(),
        )
    }

    pub(crate) fn tool_button(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label_for_log = label.clone();
        ui_button(
            SharedString::from(format!("tool-btn-{id}")),
            ButtonTone::Secondary,
            false,
            cx,
        )
        .gap(px(spacing::N6))
        .px(px(spacing::N16))
        .rounded(px(radius::MD))
        .activate(cx, move |this, _, cx| {
            this.push_sys_log(t!("logs.migrating", label = label_for_log.clone()).to_string());
            cx.notify();
        })
        .child(Icon::new(icon).size(px(size::ICON_SM)))
        .child(label)
        .into_any_element()
    }

    pub(crate) fn tool_button_action(
        &self,
        id: &'static str,
        icon: IconName,
        label: String,
        disabled: bool,
        action: controls::ActionHandler,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        ui_button(
            SharedString::from(format!("tool-btn-{id}")),
            ButtonTone::Secondary,
            disabled,
            cx,
        )
        .gap(px(spacing::N6))
        .px(px(spacing::N16))
        .rounded(px(radius::MD))
        .activate(cx, move |this, _, cx| {
            action(this, cx);
            cx.notify();
        })
        .child(Icon::new(icon).size(px(size::ICON_SM)))
        .child(label)
        .into_any_element()
    }
}
