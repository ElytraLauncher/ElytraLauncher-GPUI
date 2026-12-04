//! 皮肤衣柜页：左侧 3D 舞台，右侧皮肤 / 披风衣柜（对齐 Tauri SkinStudio）。

use crate::ui::ds::divider::Divider;
use crate::ui::ds::hover::{self, HoverStyle};
use crate::ui::ds::icon::Icon;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::icon_button::{IconButton, IconButtonTone};
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::spinner::Spinner;
use crate::ui::ds::surface::{Surface, interactive_card, page_container, selectable_card};
use crate::ui::ds::tag::{Tag, TagTone};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::ds::tone::Tone;
use crate::ui::ds::transition;
use gpui_kit::*;
use rust_i18n::t;
use std::sync::Arc;

use crate::app::skin::studio::{StudioCape, StudioPhase, StudioSelection};
use crate::app::{AuthMode, Shell};
use crate::ui::ds::button::{ButtonSize, ButtonTone, IconActionTone, action_button, icon_action};
use crate::ui::ds::feedback::loading_line;
use crate::ui::ds::segmented::{SegmentedControl, SegmentedItem, SegmentedStyle, segmented};
use crate::ui::ds::state::{EmptyState, empty_state};
use crate::ui::ds::tooltip::TooltipExt;
use crate::ui::skin::avatar::head_from_base64;
use crate::ui::theme::*;

type FabHandler = dyn Fn(&ClickEvent, &mut Window, &mut App);

const STUDIO_CARD_H: f32 = 186.0;

mod stage;
mod wardrobe;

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
}
