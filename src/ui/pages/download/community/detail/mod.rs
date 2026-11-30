//! 社区资源详情页：项目信息 + 版本文件 + Mod 前置依赖。

mod dependencies;
mod download_dialog;
mod header;
mod versions;

use gpui_kit::*;

use crate::app::Shell;
use crate::app::model::community::{CommunityDetailState, required_project_ids, sorted_versions};
use crate::ui::ds::surface::page_container;
use crate::ui::theme::*;

pub(crate) use download_dialog::community_download_dialog;

pub(crate) fn page(shell: &Shell, _window: &mut Window, cx: &mut Context<Shell>) -> AnyElement {
    let Some(detail) = shell.community_detail.as_ref() else {
        return div().into_any_element();
    };
    let release_only = shell.settings.download.show_release_only;
    let filtered = sorted_versions(
        &detail.versions,
        detail.tab,
        &detail.loader_filter,
        &detail.game_filter,
        release_only,
    );
    let dependencies_visible = dependencies_visible(detail);
    let required = shell.community_required_items();

    let mut row = div()
        .flex()
        .items_stretch()
        .gap(px(spacing::N12))
        .flex_1()
        .min_h(px(0.))
        .child(versions::card(shell, detail, &filtered, cx));
    if dependencies_visible {
        row = row.child(dependencies::card(shell, detail, &required, cx));
    }

    page_container("community-detail-page", cx)
        .flex()
        .flex_col()
        .size_full()
        .min_h(px(0.))
        .gap(px(spacing::N12))
        .p(px(spacing::N20))
        .rounded_b(px(radius::LG))
        .child(header::card(shell, detail, cx))
        .child(row)
        .into_any_element()
}

fn dependencies_visible(detail: &CommunityDetailState) -> bool {
    let Some(file) = detail.selected_file() else {
        return false;
    };
    if !required_project_ids(file).is_empty()
        || detail.deps_loading
        || detail.deps_error.is_some()
        || detail.conflicts_loading
        || detail.conflict_error.is_some()
    {
        return true;
    }
    detail.conflicts.as_ref().is_some_and(|report| {
        !report.conflicts.is_empty() || !report.errors.is_empty() || !report.notices.is_empty()
    })
}
