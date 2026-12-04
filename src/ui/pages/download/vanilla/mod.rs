use super::*;

mod detail;
mod fabric_api;
mod helpers;
mod list;
mod rows;

use crate::ui::components::controls;
use crate::ui::ds::button::Button as DsButton;
use crate::ui::ds::expander::{ExpandableCard, expandable_card};
use crate::ui::ds::feedback::loading_line;
use crate::ui::ds::icon::IconName;
use crate::ui::ds::icon_button::IconButton;
use crate::ui::ds::scroll::ScrollableElement;
use crate::ui::ds::state::{EmptyState, empty_hint, empty_state, error_state};
use crate::ui::ds::surface::{Surface, hover_row, selectable_card};
use crate::ui::ds::text::{Text, TextSize, TextTone};
use crate::ui::format::{fmt_datetime, format_error_full};
use elytra_domain::game::version::model::VersionMeta;
use helpers::*;

const LOADER_ICON_SIZE: f32 = 32.0;

const LOADER_ICONS: [&str; 5] = [
    "assets/loader/fabric.png",
    "assets/loader/quilt.png",
    "assets/loader/forge.png",
    "assets/loader/neoforge.png",
    "assets/loader/optifine.png",
];

impl Shell {
    pub(crate) fn download_vanilla_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.install.vd_selected.is_some() {
            self.vanilla_detail(window, cx)
        } else {
            self.vanilla_list(window, cx)
        }
    }
}
