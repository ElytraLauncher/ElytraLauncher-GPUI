//! JDK 选择与安装的 UI 状态。

use elytra_domain::jdk::model::JdkInfo;

pub(crate) struct JdkState {
    pub list: Vec<JdkInfo>,
    pub loading: bool,
    pub error: Option<String>,
    pub notice: Option<String>,
    pub auto: bool,
    pub selected: Option<String>,
    pub download_major: u32,
}
