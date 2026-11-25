//! 整合包模型桩（任务模型依赖，完整迁移随后接线）。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PackSource {
    Local {
        path: String,
    },
    Online {
        url: String,
        #[serde(default)]
        sha1: String,
        #[serde(default)]
        size: u64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModpackRequest {
    pub name: String,
    pub source: PackSource,
    #[serde(default)]
    pub icon_url: Option<String>,
}
