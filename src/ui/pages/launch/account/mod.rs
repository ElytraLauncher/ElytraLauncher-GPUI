use crate::ui::ds::divider::Divider;
use crate::ui::ds::hover::{self, HoverStyle};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::icon_button::IconButton;
use crate::ui::ds::input::Input;
use crate::ui::ds::panel::{PanelSize, PopoverPanel};
use crate::ui::ds::popover::Popover as AnimatedPopover;
use crate::ui::ds::spinner::Spinner;
use crate::ui::ds::surface::{Surface, hover_row};
use crate::ui::ds::tag::{Tag, TagTone};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::ds::transition;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{AuthMode, Nav, Shell};
use crate::ui::components::activation::on_activate;
use crate::ui::ds::button::{
    ButtonSize, ButtonTone, IconActionTone, action_button, button_sized, icon_action,
};
use crate::ui::ds::segmented::tab_with_icon;
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::pages::settings::SettingsTab;
use crate::ui::skin::avatar::offline_head;
use crate::ui::theme::*;

mod actions;
mod auth;
mod body;
mod card;
mod history;

fn account_menu_surface(
    id: &'static str,
    rows: Vec<AnyElement>,
    size: PanelSize,
    max_height: f32,
    _cx: &App,
) -> AnyElement {
    PopoverPanel::new(id, size)
        .max_height(max_height)
        .children(rows)
        .into_any_element()
}

/// 离线名称输入框下划线：底层用分隔线，聚焦时叠加品牌色淡入。
fn focus_underline(focused: bool, key: u64, cx: &App) -> AnyElement {
    let brand = Tone::Brand.color(cx);
    div()
        .relative()
        .h(px(size::FOCUS_LINE_H))
        .child(Divider::horizontal().h(px(size::FOCUS_LINE_H)))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .bg(rgba(brand))
                .with_animation(
                    SharedString::from(format!("auth-focus-{key}")),
                    Animation::new(motion::NORMAL).with_easing(motion::ease),
                    move |el, delta| {
                        let opacity = if key == 0 {
                            0.0
                        } else if focused {
                            delta
                        } else {
                            1.0 - delta
                        };
                        el.opacity(opacity)
                    },
                ),
        )
        .into_any_element()
}
