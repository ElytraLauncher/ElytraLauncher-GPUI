//! 社区资源分类页：统一的搜索表单 + 结果列表。

pub(crate) mod category;
pub(crate) mod tags;

use super::*;

pub(crate) fn page(
    shell: &Shell,
    tab: DownloadTab,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> AnyElement {
    category::page(shell, tab, window, cx)
}
