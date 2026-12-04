//! 社区资源分类页：统一的搜索表单 + 结果列表。

pub(crate) mod category;
mod detail;
pub(crate) mod tags;

use super::*;

pub(crate) fn page(
    shell: &Shell,
    tab: DownloadTab,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> AnyElement {
    if shell.community.detail.is_some() {
        detail::page(shell, window, cx)
    } else {
        category::page(shell, tab, window, cx)
    }
}

pub(crate) fn detail_page(
    shell: &Shell,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> AnyElement {
    detail::page(shell, window, cx)
}

impl Shell {
    pub(crate) fn community_download_dialog(&self, cx: &mut Context<Shell>) -> AnyElement {
        detail::community_download_dialog(self, cx)
    }
}
