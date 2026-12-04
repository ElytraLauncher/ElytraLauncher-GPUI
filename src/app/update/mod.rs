//! 启动器更新检查与下载：优先读取新仓库 Release 的静态 `release.json`，缺失或损坏时回退 GitHub API。
//! 下载复用领域 `tooldl` 任务；对话框关闭不中断下载。

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use elytra_domain::config::launcher_update::LauncherUpdateConfig;
use elytra_domain::downloader::fetcher;
use elytra_domain::error::CoreError;
use elytra_domain::persist;
use elytra_domain::task::EventSink;
use elytra_domain::tooldl::{self, ToolDlSnapshot, ToolDlStatus};
use elytra_domain::util;
use gpui_kit::*;
use rust_i18n::t;
use serde_json::Value;

use crate::app::Shell;
use crate::ui::format::{format_error_full, format_error_text};

const REPO: &str = "ElytraLauncher/ElytraLauncher-GPUI";
const RELEASE_MANIFEST_URL: &str =
    "https://github.com/ElytraLauncher/ElytraLauncher-GPUI/releases/latest/download/release.json";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(8);
const API_TIMEOUT: Duration = Duration::from_secs(4);
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const DOWNLOAD_SEGMENTS: u32 = 8;

mod check;
mod download;
mod manifest;
mod state;
mod ui_state;

pub(crate) use state::*;
pub(crate) use ui_state::UpdateUiState;
