//! 社区资源详情：版本文件、Mod 依赖/冲突与下载编排。

use std::collections::{HashMap, HashSet};

use elytra_domain::game::community::{
    CommunityDependencyItem, CommunitySearchResult, CommunityVersion, get_community_details,
    get_community_versions, resolve_mod_conflicts, resolve_mod_dependencies,
};
use elytra_domain::game::modpack::{ModpackRequest, PackSource};
use elytra_domain::task::{DownloadFileItem, DownloadFileKind};
use gpui_kit::*;
use rust_i18n::t;

use crate::app::Shell;
use crate::app::community::{
    CommunityDetailState, CommunityDownloadState, dependency_applies_to_target,
    has_declared_incompat, is_mod_loader, loader_accepts, major_version, required_project_ids,
    version_applies_to_target, version_matches_tab,
};
use crate::ui::format::format_error_text;
use crate::ui::pages::download::DownloadTab;

mod download;
mod load;
mod nav;

pub(crate) fn format_community_error(raw: &str) -> String {
    format_error_text(raw)
}
