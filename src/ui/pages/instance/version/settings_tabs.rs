//! 实例设置页各 tab：Mods / 存档 / 资源包 / 图标 / 服务器 / 日志。

use crate::ui::ds::divider::Divider;
use crate::ui::ds::hover::HoverRoot;
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::input::Input;
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::surface::{Surface, interactive_card, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::ds::transition;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::model::resources::ResourceItem;
use crate::app::model::versions::{VersionEntry, version_icon};
use crate::ui::components::batch_action_bar::{BatchActionBarSpec, batch_action_bar};
use crate::ui::components::community_file_row::{CommunityFileRowSpec, community_file_row};
use crate::ui::components::controls;
use crate::ui::components::list_row::{ResourceRow, resource_row};
use crate::ui::components::setup_card::{SetupCardSpec, setup_card};
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::ds::state::{EmptyState, empty_state};
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::format::{fmt_size, fmt_unix};
use crate::ui::theme::*;

use super::DetailTab;

mod export;
mod logs;
mod misc;
mod mods;
mod resource;
mod saves;
mod server;

mod auto_tasks;
mod launch_options;
mod upgrade;

fn page_container() -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(spacing::N12))
        .flex_1()
        .w_full()
        .min_w(px(0.))
        .min_h_0()
        .overflow_x_hidden()
        .p(px(spacing::N20))
}

fn head_card(icon: IconName, title: String, actions: Option<AnyElement>, cx: &App) -> AnyElement {
    Surface::card()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(spacing::N8))
        .px(px(spacing::N14))
        .py(px(spacing::N12))
        .child(
            Icon::new(icon)
                .size(px(size::ICON_MD))
                .text_color(rgba(Tone::Brand.color(cx))),
        )
        .child(
            Text::new(title)
                .tone(TextTone::Primary)
                .size(TextSize::Base)
                .weight(FontWeight::SEMIBOLD)
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .text_ellipsis(),
        )
        .children(actions)
        .into_any_element()
}

fn setup_action(
    _shell: &Shell,
    id: &'static str,
    icon: IconName,
    label: String,
    disabled: bool,
    cx: &mut Context<Shell>,
) -> HoverRoot {
    action_button(
        id,
        Some(icon),
        label,
        ButtonTone::Secondary,
        ButtonSize::Sm,
        disabled,
        cx,
    )
}

fn list_card(body: AnyElement, footer: Option<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .min_w(px(0.))
        .min_h_0()
        .overflow_hidden()
        .child(body)
        .children(footer)
        .into_any_element()
}

fn list_scroll(id: &'static str, children: Vec<AnyElement>) -> AnyElement {
    div()
        .id(id)
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .min_w(px(0.))
        .min_h_0()
        .gap(px(spacing::N8))
        .p(px(spacing::N10))
        .overflow_x_hidden()
        .overflow_y_scrollbar()
        .children(children)
        .into_any_element()
}

