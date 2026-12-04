//! 应用状态与按功能划分的行为模块。
//! UI 根入口在 `crate::ui::root`，根状态在 `crate::app::shell::Shell`。

use crate::app::community::{CommunityCategoryState, CommunityDetailState, CommunityDownloadState};
use crate::app::model::resources::ResourceItem;
use crate::app::model::versions::{VersionEntry, WorldEntry};
use crate::app::online::OnlineNodeCheck;
use crate::app::settings::Settings;
use crate::app::settings::appearance::ThemeEditor;
use crate::app::update::{LauncherUpdateInfo, UpdateDownloadState, UpdateState};
use crate::ui::ds::input::{InputEvent, InputState, TextareaState};
use crate::ui::ds::slider::{SliderEvent, SliderState};
use elytra_domain::game::updates::{ModUpdate, UpgradeReport};
use elytra_domain::game::version::upgrade::InstanceUpgradeInfo;
use elytra_domain::jdk::model::JdkInfo;
use elytra_domain::launcher::auto_tasks::model::AutoTasks;
use elytra_domain::launcher::model::InstanceLaunchOptions;
use gpui_kit::*;
use rust_i18n::t;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

mod account;
pub(crate) mod community;
mod install;
mod instance;
pub(crate) mod launch;
pub(crate) mod maps;
pub(crate) mod model;
mod nav;
pub(crate) mod online;
pub(crate) mod settings;
pub(crate) mod shell;
pub(crate) mod skin;
pub(crate) mod toast;
mod tools;
pub(crate) mod update;

pub(crate) use account::AuthMode;
pub(crate) use install::state::{InstallTaskState, WaitingTask};
pub(crate) use install::task_target::{TaskTarget, version_in_scope};
pub(crate) use install::version::InstallStep;
pub(crate) use launch::memory::{auto_memory_range, memory_info};
pub(crate) use nav::Nav;
pub(crate) use shell::Shell;
pub(crate) use shell::popups::PopupId;
pub(crate) use skin::{PaintPickerPart, SkinEditMode, SkinTool};
pub(crate) use tools::AuxColorTarget;

use crate::ui::pages::settings::SettingsTab;

actions!(elytra, [NavigateBack, Escape]);
use crate::ui::pages::download::DownloadTab;
use crate::ui::pages::instance::{DetailTab, LaunchTab};
use crate::ui::theme::*;
