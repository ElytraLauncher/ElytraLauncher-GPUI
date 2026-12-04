//! 模态对话框：重命名、删除资源与中继确认。

use gpui_kit::*;
use rust_i18n::t;

use crate::app::model::versions::scan_versions;
use crate::app::settings::DEFAULT_DIR_SENTINEL;
use crate::app::{Nav, Shell};
use crate::ui::components::controls;
use crate::ui::components::dialog;
use crate::ui::format::format_error_text;
use crate::ui::theme::*;
use elytra_domain::game::version::{dir as version_dir, watch};

mod account;
mod install;
mod instance;
mod resource;
