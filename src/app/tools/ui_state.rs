//! 工具箱页签的 UI 状态。

pub(crate) struct ToolsUiState {
    pub tab: usize,
    pub prev: Option<usize>,
    pub transition_gen: u64,
}
